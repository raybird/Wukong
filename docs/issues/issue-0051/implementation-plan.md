# Issue 51 實作計畫

建立日期：2026-12-09。驗收、涉及檔案與風險見 [README](./README.md)。

## 現況（2026-12-09，main 5402047）

- `Dockerfile` 與 `Dockerfile.release` 都以 apt 安裝 `nodejs npm`，bookworm 給的是 Node 18。發版映像的 apt 來源改寫成 `snapshot.debian.org/…/${DEBIAN_SNAPSHOT}`，基底映像以 digest 釘選（`release/runtime-inputs.env`）。
- `Dockerfile.release` 以 `npm ci` 安裝 `release/package.json` 釘選的 `@opencode/cli` 2.3.2；`Dockerfile` 以 `npm install -g` 安裝。
- `docker-compose.memoria.yml`：runtime 映像 tag 是 `wukong-memoria-runtime:${WUKONG_MEMORIA_VERSION:-1.28.1}`，建置參數 `NODE_MAJOR: ${WUKONG_MEMORIA_NODE_MAJOR:-18}`。agent 容器以唯讀方式掛 `memoria-runtime:/opt/memoria`，以可寫方式掛 `memoria-data:/memoria`，向量庫在 `/memoria/.memory/vectors.db`。
- `docker/memoria-runtime/publish.sh` 只比對 VERSION 檔的 Memoria 版本，相同就跳過發佈。tag 已存在時 compose 不會重建，所以 Node 換版後會沿用舊 runtime。
- `scripts/test-memoria-runtime.sh` 從 overlay 讀出預設版本組成 runtime tag，Wukong 映像預設取最近的 release tag，可用第二個參數指定。它不在 `scripts/release.sh` 的必要檢查裡。
- Rust 程式不解析 Memoria 的輸出；`docker/memoria-runtime/memoria-vector-sync.sh` 從 `vector-ingest.mjs` 的輸出以 sed 取出 `"embedded"`，並直接執行套件目錄裡的 `build-mcp-bridge-payload.mjs`，沒有把它複製到別處。
- Memoria 2.0.0 的 `engines.node` 是 `>=22.16`，dependencies 只剩 zod 與 commander；1.28.1 依賴 better-sqlite3 ^11.8.1。

## 設計

- **Node 來源**：`release/runtime-inputs.env` 新增 `NODE_IMAGE=node:24-bookworm-slim@sha256:{digest}`。`Dockerfile.release` 加一個 `FROM ${NODE_IMAGE} AS node` 階段，以 COPY --from 複製 `/usr/local/bin/node`、`/usr/local/lib/node_modules/npm`、`/usr/local/include/node`，再建立 `npm`、`npx` 連結；apt 清單拿掉 `nodejs npm`。release.yml 多傳一個 `--build-arg NODE_IMAGE`。`Dockerfile` 做相同改動，`NODE_IMAGE` 的預設值與 runtime-inputs.env 相同。
- **runtime 識別**：overlay 的 tag 改成 `${WUKONG_MEMORIA_VERSION:-2.0.0}-node${WUKONG_MEMORIA_NODE_MAJOR:-24}`；runtime Dockerfile 寫入的 VERSION 改成同樣格式，publish.sh 照原本的方式比對整個字串。Node 一換，tag 就不同，compose 會重建；標記不同，publish.sh 會重新發佈。
- **預設值**：overlay 與 `.env.example` 改成 Memoria 2.0.0、`NODE_MAJOR` 24；runtime Dockerfile 的 `ARG` 預設值也一起改。註解改寫：2.0.0 之後 better-sqlite3 已移除，但 helper 的 `@libsql/client` 與 `onnxruntime-node` 仍是原生模組，Node 大版本仍要一致。

使用方式不變：沒有新的 `WUKONG_*` 變數。

## 實作步驟

依序執行；風險與首要驗證見 README `## 風險與首要驗證`。

### 步驟 1 — 相容性探測與紅燈基線

- 狀態：✅ 已完成（2026-12-09）
- 驗收：SCN-001、SCN-003、SCN-004 的基線；TBD-1
- 相依：無
- 產出：本目錄的 `probe.md`，記錄命令、映像 digest 與輸出。探測用的 Dockerfile 放在 scratchpad，不提交。
- 內容：
  1. 以 Node 24（官方映像 COPY --from）建置探測用的 Wukong 映像，對它跑 `scripts/test-opencode-baseline.sh`。
  2. 以 `NODE_MAJOR=24` 建置 Memoria 2.0.0 runtime，對探測映像跑 `scripts/test-memoria-runtime.sh {runtime} {探測映像}`；同一個 runtime 對現行 Node 18 映像再跑一次，作為對照組。
  3. 以 `NODE_MAJOR=24` 建置 Memoria 1.28.1 runtime，確認裝得起來、在探測映像裡 `memoria --version` 成功（TBD-1）。
  4. 以現行 tag 規則重現 SCN-004：把 Node 18 的 1.28.1 runtime 發佈到 volume，換成探測映像後執行 memoria，記錄 NODE_MODULE_VERSION 失敗。
- 完成判準：opencode baseline 檢查全數通過；2.0.0 runtime 在探測映像全綠、在 Node 18 映像失敗；1.28.1 在 Node 24 的結果已記錄並寫回 TBD-1；舊規則下的失敗可以重現。任何一項不如預期就停下回報，不往下實作。
- 證據：[probe.md](./probe.md)。opencode baseline 11 passed、0 failed；2.0.0 runtime 在探測映像 14 項全綠，對照組 v0.26.1（Node 18）exit 1（init、remember、brief 失敗）；舊 tag 規則下 Node 18 runtime 掛到 Node 24 時 `memoria init` 以 NODE_MODULE_VERSION 108／137 失敗。不如預期兩項，已停下回報：1.28.1 以 Node 24 建置失敗（better-sqlite3 沒有 Node 24 prebuild，所有 1.x 都依賴 ^11.8.1），SCN-004 需要改寫；WAL 的 -wal、-shm 是暫時檔，SCN-003 最後一條需要改寫。

### 步驟 2 — 發版映像改用 Node 24

- 狀態：✅ 已完成（2026-12-09）
- 驗收：SCN-001、SCN-002
- 相依：步驟 1
- 產出：`Dockerfile.release`、`release/runtime-inputs.env`、`.github/workflows/release.yml`、`scripts/generate-release-manifest.sh`、`scripts/test-release-image.sh`、`scripts/test-release-manifest.sh`。`generate-release-manifest.sh` 是實作時補上的：它要求 runtime inputs 的鍵完全相符，只加 `NODE_IMAGE` 會讓 CI 產生 manifest 時失敗。
- 完成判準：先讓 `scripts/test-release-image.sh` 因缺少 `NODE_IMAGE` 而失敗，加上之後通過，並且拒絕非 sha256 的寫法；以 release.yml 的同一組建置參數在本機建置的映像，`node --version` 是 v24，`dpkg -l nodejs npm` 查不到，`scripts/test-opencode-baseline.sh` 通過；`bash scripts/test-release-workflow.sh` 與 `bash scripts/test-release-manifest.sh` 通過。
- 證據：
  - 紅燈（只改測試時）：`test-release-image.sh pins`、`static` 回 `NODE_IMAGE must be node:{major}-bookworm-slim with a sha256 digest`，`registry` 回缺少 `--build-arg NODE_IMAGE="$NODE_IMAGE"`，`test-release-manifest.sh` 回 `manifest: incomplete runtime inputs`。manifest 測試另加負向案例：沒有 digest 的 `NODE_IMAGE` 必須被拒絕。
  - 綠燈：`bash scripts/test-release-image.sh`（all）、`test-release-manifest.sh`、`test-release-workflow.sh` 都 exit 0。`check_context` 改為略過 `COPY --from`（它讀的是建置階段，不是 context），否則會把 `/usr/local/bin/node` 當成 repo 檔案檢查而失敗。
  - 本機依 release.yml 的 context 與同一組 `--build-arg` 建置 `wukong-issue51-release:local`（binary 取自 v0.26.1 映像，只用來填 context）：`node --version` v24.23.0、npm 與 npx 11.21.3、`opencode v2.3.2`，`dpkg -l nodejs npm` 沒有已安裝的套件；`bash scripts/test-opencode-baseline.sh wukong-issue51-release:local` 11 passed、0 failed。
  - `test-release-image.sh smoke` 目前回 `node major drift: release image has 24, docker-compose.memoria.yml defaults WUKONG_MEMORIA_NODE_MAJOR to 18`，是既有防呆在正常運作；步驟 4 改 overlay 預設後重跑。

### 步驟 3 — 本機建置的映像改用 Node 24

- 狀態：✅ 已完成（2026-12-09）
- 驗收：SCN-001
- 相依：步驟 2
- 產出：`Dockerfile`、`scripts/test-docker-runtime.sh`（`Dockerfile` 的 `NODE_IMAGE` 預設值要等於 runtime-inputs.env，兩個 Dockerfile 都不能從 apt 裝 nodejs、npm）。
- 完成判準：`docker build` 出來的映像 `node --version` 是 v24，`opencode --version` 是 2.3.2。
- 證據：紅燈（只改測試時）`bash scripts/test-docker-runtime.sh` exit 1：`Dockerfile must default NODE_IMAGE to the digest pinned in release/runtime-inputs.env`；實作後 exit 0。`docker build --build-arg VERSION=v0.26.1 -t wukong-issue51-dev:local .` 成功，映像內 Node v24.23.0、npm 11.21.3、`opencode v2.3.2`，apt 沒有 nodejs、npm。

### 步驟 4 — overlay 預設與 runtime 識別

- 狀態：✅ 已完成（2026-12-09）
- 驗收：SCN-003、SCN-004、SCN-005
- 相依：步驟 2
- 產出：`docker-compose.memoria.yml`、`docker/memoria-runtime/Dockerfile`、`scripts/test-memoria-runtime.sh`、`.env.example`。`publish.sh` 不用改：它比對整個 VERSION 字串，標記帶上 Node 大版本就夠了。
- 完成判準：
  - `scripts/test-memoria-runtime.sh` 新增檢查，修改前先紅：（a）同一個 Memoria 版本、不同 Node 大版本的 runtime 發佈到同一個 volume 時，會重新發佈而不是回報 already published（SCN-005）；（b）ingest 之後向量庫檔頭是 WAL，語意召回 route_mode 仍是 vector 或 hybrid_vector（SCN-003）；（c）Node 配對以 `memoria init` 判定，不只看 `--version`（probe.md 第 5 節：不相容時 `--version` 仍回傳 0）。
  - 修改後，以預設值建置的 runtime 對步驟 2 的映像跑這支腳本全綠（SCN-003）。
  - runtime Dockerfile 在 `npm install` 之前檢查 Memoria 大版本：`MEMORIA_VERSION=1.28.1` 時建置失敗，訊息含要改的變數與 2.0.0；修改前同一個建置是在 node-gyp 才失敗、訊息沒有提到版本（SCN-004）。
  - SCN-004 的 installer 部分：activation 失敗時還原舊版並重新啟動是既有行為，以 `bash scripts/test-installer-upgrade.sh` 確認仍通過；用新的 overlay 與探測映像在臨時 compose 專案做一次 `docker compose up -d`，確認 runtime 建置失敗時 agent 容器沒有啟動。
  - SCN-005：以 Node 18 建置 2.0.0 runtime（Memoria 2.0.0 在 Node 18 本來就不能用，所以只用來產生一個舊 Node 的發佈）發佈到 volume，改成預設的 Node 24 後 `docker compose up -d`，確認重新發佈、`memoria init` 成功。
  - `bash scripts/test-docker-runtime.sh` 通過（project.md：動到 compose 與 `.env.example` 時必跑）。
- 證據：
  - 紅燈（只改測試時）`bash scripts/test-memoria-runtime.sh wukong-memoria-runtime:1.28.1 ghcr.io/raybird/wukong:v0.26.1` exit 1，三項目標檢查失敗：`published marker '1.28.1' does not name the runtime's Node major (18)`、`vector store is not WAL … header=11`、`Memoria 1.x on Node 24 did not fail with a message naming WUKONG_MEMORIA_VERSION`（建置停在 node-gyp）。改用 `memoria init` 的配對檢查：Node 18 的 1.28.1 runtime 配探測映像時第一項就以 NODE_MODULE_VERSION 108／137 失敗（舊的 `--version` 檢查在這個組合會通過）。
  - 綠燈：`docker compose -f docker-compose.yml -f docker-compose.memoria.yml config --images` 的 runtime 是 `wukong-memoria-runtime:2.0.0-node24`；以 overlay 預設建置後 `bash scripts/test-memoria-runtime.sh "" wukong-issue51-release:local` exit 0，17 項全部通過（標記 `2.0.0-node24`、`memoria opens its database … (v2.0.0)`、WAL 加語意召回 `hybrid_vector`、非 root 三項、1.x 在 Node 24 建置時被拒）。
  - SCN-005：臨時 compose 專案（容器名稱與正式部署錯開），`WUKONG_MEMORIA_NODE_MAJOR=18` 時 up 發佈 `2.0.0-node18`；拿掉變數後再 up，log `publishing 2.0.0-node24`，web 容器內 VERSION 是 `2.0.0-node24`，`memoria init`、`remember` rc=0。對照：Node 18 建的 2.0.0 runtime 配 Node 24 映像時 init 也是 rc=0（2.0.0 核心沒有原生模組），所以 SCN-005 以重新發佈的紀錄與標記判定，不靠對照組失敗。
  - SCN-004：同一套臨時專案，`WUKONG_MEMORIA_VERSION=1.28.1 docker compose up -d wukong-web` exit 1，建置第 2 步印出 `Memoria 1.28.1 cannot run on Node 24 …` 與 `Set WUKONG_MEMORIA_VERSION in .env to 2.0.0 or later, or remove it to use the default.`，專案裡沒有建立任何容器。installer 在 `compose up` 失敗時還原舊版並重新啟動是既有行為，`bash scripts/test-installer-upgrade.sh` exit 0（unhealthy upgrade 案例走同一條失敗路徑）。
  - `bash scripts/test-release-image.sh smoke wukong-issue51-release:local` 現在通過（步驟 2 的 node major drift 已解除）；`test-docker-runtime.sh`、`test-release-image.sh`、`test-release-workflow.sh`、`test-release-manifest.sh` 都 exit 0。

### 步驟 5 — 文件

- 狀態：✅ 已完成（2026-12-09）
- 驗收：全部（常青文件）
- 相依：步驟 3、步驟 4
- 產出：`docs/docker.md`（Node 來源、overlay 預設、runtime 識別、升級前手動備份 memoria-data，向量庫的 -wal 與 -shm 要一起複製）、`docs/installation.md`（升級說明）、`CHANGELOG.md` 的 `[Unreleased]`（Node 18 換成 24、Memoria 預設 2.0.0、agent 自行安裝的 npm 工具會在 Node 24 下執行）。
- 完成判準：文件裡不再有「bookworm 為 18」或 Memoria 1.28.1 預設的敘述（`grep -rn "bookworm 為 18\|1\.28\.1" docs .env.example docker-compose.memoria.yml` 只剩歷史紀錄）；TBD-2、TBD-3 寫回結論。
- 證據：docker.md 新增「選用的 Memoria 記憶層」一節（版本限制、Node 配對與 tag、`--version` 不能當配對檢查、停服務後備份 memoria-data），特點清單加 Node 版本；installation.md 升級段落加 Memoria 1.x 的 IMPORTANT；CHANGELOG `[Unreleased]` 加升級注意與兩條 Changed；根目錄 AGENTS.md「關鍵設計細節」加「映像的 Node 與 Memoria overlay」（project.md：新增會踩到的設計事實）。`grep -rn "bookworm 為 18\|bookworm → 18\|1\.28\.1" docs/docker.md docs/installation.md .env.example docker-compose.memoria.yml docker/ scripts/test-memoria-runtime.sh AGENTS.md` 只剩 test-memoria-runtime.sh 的兩處：一處是 2026-08 拉映像問題的歷史註解，一處是 SCN-004 刻意以 1.28.1 建置的檢查。TBD-2、TBD-3 已寫回結論。README.md 的功能總覽沒有提到 Node 或 Memoria overlay，不需要改。不涉及 Rust 程式，CI 的 cargo fmt、clippy、test 不受影響，本次沒有執行。

### 步驟 6 — 處理 review-fdb04bf 的發現

- 狀態：✅ 已完成（2026-12-09）
- 驗收：SCN-002、SCN-003、SCN-004、SCN-005
- 相依：步驟 1～5；審查報告 [review-fdb04bf.md](./review-fdb04bf.md)（RETURN TO execute-task）
- 範圍（2026-12-09 使用者決定，見 README 待確認事項 TBD-4、TBD-5）：M-1 一律拒絕 1.x；M-2、M-3 修正；S-1、S-2 修正；N-1 隨 M-1 一起涵蓋；N-2、N-5 修正；N-3、N-4 不修。
- 產出：`docker/memoria-runtime/Dockerfile`（Memoria 大版本小於 2 一律拒絕，不看 runtime 自己的 Node；去掉 `v` 前綴後判斷；非數字的 dist-tag 交給 npm）、`docker/memoria-runtime/memoria-vector-sync.sh`（`embedded` 為 0 但 `unchanged` 大於 0 時回報 nothing new，不警告）、`scripts/test-memoria-runtime.sh`（1.x 檢查只認程序輸出行、加 Node 18 + 1.28.1 與 Node 24 + v1.28.1；舊格式標記要重新發佈；重跑同步不警告）、`scripts/test-docker-runtime.sh`（apt 檢查先併接續行，只看 `&&` 之前）、`scripts/test-release-image.sh`（拿掉重複的 apt 檢查）、S-1 的敘述（`.env.example`、`docker-compose.memoria.yml`、runtime Dockerfile 註解、`docs/docker.md`、根目錄 `AGENTS.md`），以及 CHANGELOG、installation.md 補「`WUKONG_MEMORIA_NODE_MAJOR=18` 也一起刪掉」。
- 完成判準：每項修正先有紅燈或對照組；修改後 Memoria runtime 測試與 docker、發版、installer 腳本全綠。
- 證據：
  - 紅燈（runtime 與 vector-sync 尚未修改）`bash scripts/test-memoria-runtime.sh "" wukong-issue51-release:local` exit 1：`re-running vector-sync with nothing new printed a warning`（S-2）、`Memoria 1.28.1 on Node 18 was not refused`（M-1）、`Memoria v1.28.1 on Node 24 was not refused`（N-1）。同一輪的舊格式標記檢查也失敗，原因是測試本身：publish 印兩行，`| grep -q` 提早結束造成 SIGPIPE，pipefail 下整條判失敗；改成先存輸出再比對。N-2 的紅燈基線以舊規則映像取得：`wukong-memoria-runtime:1.28.1` 發佈後把 volume 標記寫成 `1.28.1` 再發佈，輸出 `1.28.1 already published`。
  - M-2 對照組：複製 runtime 目錄、把檢查改成永不觸發（`-lt 0`），以新判準跑 `MEMORIA_VERSION=1.28.1`、`NODE_MAJOR=24`：判準失敗（建置停在 `gyp ERR! find`，`Set WUKONG_MEMORIA_VERSION` 只出現在 RUN 原文，沒有出現在程序輸出行）。
  - M-3：把新的 apt 檢查套到 5402047 的兩個 Dockerfile 都抓得到 `nodejs npm`（舊檢查兩個都漏掉）；套到目前的兩個 Dockerfile 都乾淨。第一版併行後的正規式把 `Dockerfile` 裡 `&& npm install -g` 的 npm 也算進去而誤報，改成只看 `&&` 之前。
  - 綠燈：重建預設 runtime 後 `bash scripts/test-memoria-runtime.sh "" wukong-issue51-release:local` exit 0，21 項全部通過（新增：舊格式標記 `2.0.0` 重新發佈、重跑同步不警告、1.28.1 在 Node 24 與 Node 18 都被拒、v1.28.1 被拒）。`test-docker-runtime.sh`、`test-release-image.sh`（all 與 `smoke wukong-issue51-release:local`）、`test-release-workflow.sh`、`test-release-manifest.sh`、`test-installer-upgrade.sh` 都 exit 0。
  - 沒有新增資料時的 vector-sync 仍會在 `embedded` 與 `unchanged` 都是 0（或讀不到）時警告，issue-7 的防護不變。

### 步驟 7 — 處理 review-9daf23a 的建議

- 狀態：✅ 已完成（2026-12-09）
- 驗收：SCN-003、SCN-005（測試判準與敘述）
- 相依：步驟 6；審查報告 [review-9daf23a.md](./review-9daf23a.md)（PASS，附建議）
- 範圍（2026-12-09 使用者決定，見 README TBD-6）：S-1 餘缺、N-6 修正；N-7 不修。
- 產出：`scripts/test-memoria-runtime.sh`（檔頭註解改寫 1.x 與 2.x 的差別；「重跑同步不警告」同時要求輸出含 `nothing new`）、`scripts/test-release-image.sh`（`check_memoria_node_major` 的註解與 fail 訊息不再說 2.x 換 Node 會 NODE_MODULE_VERSION）。
- 完成判準：N-6 的新判準在第二次同步失敗時會紅；修改後 Memoria runtime 測試與發版映像檢查全綠。
- 證據：判準對照（同一段比對邏輯套在兩種輸出上）：第二次同步失敗、輸出只有 `❌ 執行失敗: sessions.db not found` 時，舊判準通過、新判準失敗；正常重跑（`done: nothing new; 5 entities already current`）時新判準通過。`bash scripts/test-memoria-runtime.sh "" wukong-issue51-release:local` exit 0，21 項全部通過；`test-release-image.sh`（all 與 `smoke wukong-issue51-release:local`）exit 0。S-1 的修改只動註解與訊息文字，不改檢查邏輯。

