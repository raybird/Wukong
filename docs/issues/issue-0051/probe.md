# Issue 51 步驟 1：相容性探測紀錄

日期：2026-12-09。分支 `issue-0051-node24-memoria`，核准基線 `c1e033f`。主機 Docker 28.1.1。

## 使用的映像

| 名稱 | 來源 | Image ID |
|---|---|---|
| 官方 Node 24 | `node:24-bookworm-slim`，digest `sha256:f3690d9da7fcdea20facb2f14f08cbd0f6e442164d8b4bae44f11e850597b48f`，Node v24.23.0 | — |
| 現行 Wukong（Node 18） | `ghcr.io/raybird/wukong:v0.26.1`，Node v18.20.4 | `sha256:2501afc7…` |
| 探測映像（Node 24） | 下方 Dockerfile，`wukong-issue51-probe:node24` | `sha256:81098320…` |
| Memoria 2.0.0 runtime | `docker build --build-arg NODE_MAJOR=24 --build-arg MEMORIA_VERSION=2.0.0 docker/memoria-runtime`，`wukong-memoria-runtime:2.0.0-node24` | `sha256:24f81bd5…` |
| Memoria 1.28.1 runtime（Node 18） | 本機既有的 `wukong-memoria-runtime:1.28.1`，Node v18.20.8 | `sha256:54865605…` |

探測映像的 Dockerfile（放在 scratchpad，不提交）：在 v0.26.1 上 `apt-get purge nodejs npm`，從上面的官方映像以 COPY --from 複製 `/usr/local/bin/node`、`/usr/local/lib/node_modules/npm`、`/usr/local/include/node`，建立 `npm`、`npx` 連結，再在 `/opt/wukong-release` 以 `npm ci --omit=dev` 重新安裝釘選的 `@opencode/cli`。

```dockerfile
FROM node@sha256:f3690d9da7fcdea20facb2f14f08cbd0f6e442164d8b4bae44f11e850597b48f AS node
FROM ghcr.io/raybird/wukong:v0.26.1
RUN apt-get purge -y nodejs npm && apt-get autoremove -y --purge && \
    ! command -v node && ! dpkg -l nodejs npm 2>/dev/null | grep -q '^ii'
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules/npm /usr/local/lib/node_modules/npm
COPY --from=node /usr/local/include/node /usr/local/include/node
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm && \
    ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx && \
    node --version && npm --version && \
    cd /opt/wukong-release && rm -rf node_modules && npm ci --omit=dev && \
    opencode --version && rm -rf /root/.npm
```

## 結果

### 1. 探測映像的 Node 與 opencode

`docker run --rm --entrypoint bash wukong-issue51-probe:node24 -c 'node --version; npm --version; opencode --version; …'`：

- Node v24.23.0、npm 11.21.3、opencode v2.3.2
- `dpkg -l nodejs npm` 沒有已安裝的套件；`ldd /usr/local/bin/node` 沒有缺少的函式庫
- gh、git、python3、rg、fzf、agent-reach 都還在

`bash scripts/test-opencode-baseline.sh wukong-issue51-probe:node24`：**11 passed, 0 failed**（baseline 原樣讀入、絕對路徑 rm -rf 被拒、`/workspace` 內刪除放行、`/tmp` 讀取不詢問、user.json 覆寫生效，各含反向對照）。

### 2. Memoria 2.0.0 runtime

`bash scripts/test-memoria-runtime.sh wukong-memoria-runtime:2.0.0-node24 wukong-issue51-probe:node24`：exit 0，**14 項全部通過**，包括 `memoria CLI runs under the Wukong image's Node (v2.0.0)`、init／remember／brief、`vector-sync embedded memories into libSQL`、`semantic recall engaged (route_mode=hybrid_vector)`、並行閘門兩項、非 root 經 entrypoint 的三項。

建置時 npm 11 警告 `onnxruntime-node`、`protobufjs`、`sharp` 的 install script 沒有在 allowScripts 裡；語意召回照常可用（上面 route_mode=hybrid_vector），所以 helper 用到的原生模組都載入得了。

**對照組**：同一個 runtime 對 `ghcr.io/raybird/wukong:v0.26.1`（Node 18）跑同一支腳本，exit 1：`memoria --version` 仍通過，`memoria init`、`remember`、`brief` 失敗，vector-sync 報 `sessions.db not found`。判準抓得到 Node 不相容。

### 3. 向量庫改用 WAL

在探測映像上 init、remember、`memoria-vector-sync` 之後：

- `vectors.db` 的 SQLite 檔頭第 18、19 位元組是 `2 2`（WAL）；同樣步驟以 1.28.1 在 v0.26.1 上建立的向量庫是 `1 1`（rollback journal）。
- 命令結束後 `/memoria/.memory/` 只剩 `vectors.db`：`-wal`、`-shm` 在最後一個連線正常關閉時就被 SQLite 刪掉，平常看不到。原本 SCN-003 寫的「ingest 之後旁邊有 -wal 與 -shm」不是可以觀察到的結果。
- 之後的 `memoria recall … --mode vector --json` 回 `route_mode":"hybrid_vector"`。runtime 是唯讀掛載，資料 volume 可寫，`-shm` 寫得進去。

### 4. Memoria 1.28.1 以 Node 24 建置（TBD-1）

`docker build --build-arg NODE_MAJOR=24 --build-arg MEMORIA_VERSION=1.28.1 docker/memoria-runtime`：**建置失敗**。

```
prebuild-install warn install No prebuilt binaries found (target=24.23.0 runtime=node arch=x64 libc= platform=linux)
gyp ERR! find Python --python was not set on the command line
ERROR: failed to solve: process "/bin/sh -c npm install -g --prefix …" did not complete successfully: exit code: 1
```

better-sqlite3 11.10.0（`^11.8.1` 解析到的最新版）沒有 Node 24 的 prebuild，退回 node-gyp 編譯，而 `node:24-bookworm-slim` 沒有 Python 與編譯器。`npm view` 查 1.28.1、1.30.0、1.35.0、1.38.0、1.40.0、1.41.1 都是 `better-sqlite3: ^11.8.1`、`engines.node: >=18`，所以 **Memoria 1.x 都裝不進 Node 24 的 runtime**，只有 2.0.0 以上可以。

### 5. 現行 tag 規則下沿用 Node 18 runtime（SCN-004 紅燈）

把既有的 `wukong-memoria-runtime:1.28.1`（Node 18）發佈到 volume，掛到探測映像：

```
memoria --version     → rc=0
memoria init          → rc=1
  was compiled against a different Node.js version using
  NODE_MODULE_VERSION 108. This version of Node.js requires
  NODE_MODULE_VERSION 137.
```

同一個 volume 掛到 v0.26.1（Node 18）時 `memoria init` rc=0。重現了：換 Node 而 runtime 沒有重建時，agent 第一次存取資料庫才失敗，`--version` 看不出來。

## 結論

- opencode 2.3.2 在 Node 24 正常運作；Memoria 2.0.0 runtime 在 Node 24 全綠，在 Node 18 失敗。首要風險的這兩項已排除。
- 不如預期：Memoria 1.x 無法以 Node 24 建置（TBD-1）。換到 Node 24 之後，overlay 只能使用 2.0.0 以上，以 `.env` 鎖住 1.x 的部署照 SCN-004 原本寫的「以 Node 24 重建 runtime 並且可以使用」做不到。
- 不如預期：WAL 的 `-wal`、`-shm` 是暫時檔，SCN-003 最後一條要改用檔頭判定。
- `memoria --version` 在原生模組不相容時仍回傳 0，驗證 Node 配對要看 `memoria init` 或實際讀寫資料庫的命令。
