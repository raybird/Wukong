# Docker 容器化部署

> ← 回到 [主 README](../README.md)｜相關文件:[安裝指南](installation.md)、[各進入點](entrypoints.md)

提供完整的 Docker / Docker Compose 配置，隔離 host 環境，同時滿足 opencode 工作空間掛載與設定隔離需求。

**特點：**
- **Host 工作目錄掛載**：opencode 工作空間透過 volume 掛載 host 路徑
- **opencode 設定與 session 隔離**：`~/.config/opencode` 與 `~/.local/share/opencode` 都存放在 Docker volume 中，不污染 host，且可跨容器升級保留 session
- **UID/GID 對齊**：runtime user 與 host 一致，避免檔案權限問題
- **預設 Web + Telegram + Scheduler**：`docker compose up -d` 會啟動 Web Console、Telegram Bot 與排程 daemon；CLI / REPL 透過被動 `run` 使用
- **按需執行與互動（2026-10-04）**：預設每次執行在入口容器內啟動 OpenCode 控制程序，監聽 loopback 可用埠，完成、錯誤、逾時或取消後回收。CLI／REPL、Web、Telegram 都支援問答，排程依 Reject／AllowOnce 處理權限，一般問題一律拒絕。
- **權限設定**：entrypoint 的 baseline 保留 destructive-rm denylist 與 `/tmp` 放行；自訂 allow／ask／deny 寫入 `user.json`。它是防呆護欄，隔離邊界仍是容器及 host 掛載目錄。
- **Node 版本**：2026-12-09 起（#51）映像的 Node 是 24，從 `release/runtime-inputs.env` 以 digest 釘選的官方 `node:24-bookworm-slim` 複製，不再用 bookworm 套件的 Node 18。agent 在 shell 裡用 npm、npx 自己安裝的工具也跑在 Node 24 上。
- **OpenCode 版本**：2026-11-25 起映像內建 OpenCode V2（npm 套件 `@opencode/cli`，版本由 `release/runtime-inputs.env` 釘選，目前是 2.3.2，issue-0044）。V2 第一次啟動時會就地遷移 `opencode-state` 裡的 `opencode.db`，原本的對話照常接續；installer 升級前會先備份這個 volume（見「升級既有 installer Docker 部署」）。

### opencode 設定分層（baseline / user）

`opencode-config` volume 內有兩份設定，opencode 會**深度合併**它們，後者的鍵勝出：

| 檔案 | 誰維護 | 行為 |
|------|--------|------|
| `opencode.json` | Wukong | **每次容器啟動都覆寫**成映像檔內的 baseline。不要手改 |
| `user.json` | 你 | 由 `OPENCODE_CONFIG` 指向；只在缺檔時建立，之後 Wukong 永不覆寫 |

這個分層是為了讓**新版預設能隨映像檔升級自動生效**。舊版邏輯只在缺檔時 seed，導致既有部署永遠拿不到新預設——v0.18.7 的 CPU guardrail 與 `external_directory` 規則都因此沒進到執行中的主機。

- **自訂設定**：寫進 `user.json`，例如把某個操作改成 `ask`、加自己的 deny 規則、換 model。
- **升級行為**：新版 baseline 新增的鍵自動生效；你在 `user.json` 設過的鍵維持不變。
- **首次升級遷移**：若既有 `opencode.json` 是舊版 seed 出來的（沒有 `.wukong-baseline` 標記），entrypoint 會備份成 `opencode.json.pre-baseline.bak`，並把內容複製到 `user.json`，避免手改過的規則消失。想回到純預設，刪掉 `user.json` 再重啟即可。
- **注意合併順序**：opencode 以「最後符合的規則勝出」解析權限，而兩個 rule 物件合併後，你的鍵落在順序中的哪個位置沒有保證。自訂規則請寫得具體、自足，不要依賴它與 baseline 規則的相對順序。

### 工作區裡由 Wukong 管理的檔案（2026-11-26，#45）

Web、Telegram、schedulerd 每次啟動都會整理掛載進來的 `/workspace`，CLI 在要跑回合或進 REPL 時整理（`schedule`、`memory` 等子命令不整理）：

| 路徑 | 內容 | 行為 |
|------|------|------|
| `.opencode/agents/` | primary agent `wukong.md` 與五個 subagent（explorer、oracle、librarian、fixer、designer） | 內容與這個版本不同時覆寫，所以**升級後定義自動更新**。同目錄裡你自己加的定義不動 |
| `.opencode/skills/` | 八個 Superpowers 技能，每個一個 `{name}/SKILL.md` | 同上。模型依技能的 description 自己載入 |
| `AGENTS.md` | 專案規則（新版範本不再有人格與「技能動態加載機制」段落） | 與某一版舊範本完全相同時，備份成 `AGENTS.md.bak-{版本}` 再換新；改過的不動，log 會提醒過時的段落 |
| `SOUL.md` | 人格 | 只在缺檔時建立；內容寫進 `wukong.md` |

- **人格與能力在 agent 定義裡**：`wukong.md` 含 SOUL.md 的人格、派工規則、輸出要求、排程能力，`WUKONG_MEMORIA_HINT` 開啟時另含長期記憶能力。改了 SOUL.md、`WUKONG_MEMORIA_HINT` 或 `WUKONG_BIN`，要重啟入口才會寫進定義。不要手改這六個定義檔，下次啟動會被覆寫。
- **primary agent 的權限**：`wukong.md` 的 frontmatter 拒絕 `edit` 與 `execute`，shell 只允許 `wukong schedule *`（長期記憶開啟時另外允許 `memoria` 指令）。改檔、跑測試都由 subagent 執行。這是讓悟空改用派工的防呆，不是隔離邊界：允許的指令後面加轉向（例如 `wukong schedule list > 檔案`）仍寫得出檔案，隔離邊界仍是容器與掛載目錄。
- **舊路徑**：`.wukong/skills/superpowers` 不再寫入（V2 讀不到那裡），既有部署留著的目錄可以刪掉。
- **移除的變數**：`WUKONG_SESSION_COMPACT_EVERY_TURNS` 不再讀取，見下方環境變數表。

## 選用的 Memoria 記憶層（2026-12-09，#51）

讓容器內的 agent 也能用 `memoria` CLI（含語意召回）。在 `.env` 設 `COMPOSE_FILE=docker-compose.yml:docker-compose.memoria.yml` 啟用，可調的變數與說明見 `.env.example` 的 Memoria 段落。記憶存在獨立的 `memoria-data` volume，與主機的 `~/.memoria` 無關。

- **版本**：預設 Memoria 2.0.0。Wukong 映像是 Node 24，只能用 2.0.0 以上：1.x 依賴的 better-sqlite3 沒有 Node 24 的 prebuild。`.env` 的 `WUKONG_MEMORIA_VERSION` 設成 1.x 時，不論 `WUKONG_MEMORIA_NODE_MAJOR` 設多少，runtime 建置第一步就失敗，訊息指出要改成 2.0.0 以上或拿掉。
- **Node 要一致**：`WUKONG_MEMORIA_NODE_MAJOR`（預設 24）請等於 Wukong 映像的 Node 大版本；舊設定留著 18 時刪掉那一行。2.x 的語意召回 helper 用 N-API 原生模組，實測以 Node 18 建置的 2.0.0 runtime 在 Node 24 映像上也能用，但只有相同版本經過完整驗證。runtime 映像的 tag 與發佈到 volume 的 VERSION 標記都帶這個大版本（例如 `2.0.0-node24`），Node 一換就重建、重新發佈，不會沿用舊 Node 的 runtime。改動後跑 `scripts/test-memoria-runtime.sh`；驗證 Node 配對要看 `memoria init` 這類會開資料庫的命令，1.x 的原生模組不相容時 `memoria --version` 仍會成功。
- **升級前備份**：從 1.x 升到 2.0.0 不需要資料遷移，`sessions.db` 照原樣讀寫，但 installer 不管這個 volume，要自己備份。2.0.0 的向量庫改用 WAL，服務執行中時 `vectors.db` 旁邊可能有 `-wal`、`-shm`，三個檔要一起複製；先停服務再備份最單純：

```bash
docker compose stop
docker run --rm -v {compose 專案名稱}_memoria-data:/data -v "$PWD":/backup debian:bookworm-slim \
  tar -C /data -cf /backup/memoria-data.tar .
docker compose start
```

## 按需執行與選用共用 server（2026-10-04）

預設 `WUKONG_AGENT_CMD=opencode run`、`WUKONG_AGENT_SERVER_URL` 留空。Wukong 在需要執行時啟動本機 `opencode serve`，回合結束就停止；閒置時沒有 OpenCode 控制程序。session 與設定仍在既有 volumes 中，跨程序、容器升級都能續接。這個方案使用本機 HTTP 控制 API，並非純 `opencode run` 的 stdin 問答。

`docker compose run --rm wukong` 可使用 REPL；問題輸入選項編號或文字，多選以逗號分隔，`/cancel` 或 EOF 取消。Web／Telegram 維持原問答介面。各入口現在自行執行 agent，預設上限為 1.5 CPU、2 GiB、256 PIDs；同時執行多個入口會累加資源需求，每次啟動也會增加延遲。

需要較低啟動延遲時，可在 `.env` 明確開啟共用 server：

```dotenv
COMPOSE_PROFILES=server
WUKONG_AGENT_SERVER_URL=http://opencode-server:4096
WUKONG_AGENT_SERVER_PASSWORD=<openssl rand -hex 24 的輸出>
```

再執行 `docker compose up -d`。啟用 profile 與 URL 是兩個必要設定；2026-11-25 起（OpenCode V2，issue-0044）密碼也是必要的：

- V2 server 一定有密碼，沒設時會自己產生隨機的一組，入口無從得知。
- compose 把同一組 `WUKONG_AGENT_SERVER_PASSWORD` 交給 opencode-server（`OPENCODE_SERVER_PASSWORD`）與三個入口。basic auth 的使用者名稱固定是 `opencode`，`WUKONG_AGENT_SERVER_USERNAME` 不再有作用。
- 設了 URL 卻沒設密碼時，入口啟動就報錯並指出這個變數，不會等到 agent timeout。
- installer 升級時若偵測到 server 模式沒有密碼，會先把 `.env` 備份到 `.wukong-backups/`，再產生一組 48 字元的密碼寫進 `.env`；輸出只說明有產生，不印出密碼。
- 密碼錯誤時，入口的就緒檢查回報「認證被拒」。
- opencode-server 的 healthcheck 帶 basic auth 查 `/api/info`，密碼不對或 server 沒有回應就判為 unhealthy。V2 的網頁不帶認證也回 200，所以不能拿它判斷健康。
- opencode-server 也掛 `wukong-data:/data`、設 `WUKONG_MEMORY_DB`：server 模式下 agent 的 shell 在這個容器裡執行，模型以 `wukong schedule add-turn` 建的排程要寫進入口與 schedulerd 讀的同一份記憶庫（2026-11-27，#45；之前的版本會寫進容器自己的資料庫，排程永遠不執行）。

連接自行管理的遠端 server 則只設定 URL。共用 `/workspace` 時附件用 `shared`，沒有共享檔案系統的遠端可改用 `inline`（單檔 10 MiB）。本機程序固定使用入口的工作目錄與共享檔案，不套用遠端路徑映射。

升級到按需模式時，移除 `.env` 的 `COMPOSE_PROFILES=server` 與非空 URL，將舊的 `WUKONG_AGENT_CMD=opencode run --dangerously-skip-permissions` 改為 `opencode run`。額外 run 旗標會保留純 CLI 路徑，沒有問答回覆通道。2026-10-06 起 installer 安裝或升級時會自動處理兩件事：把舊範本原封未動的這行改成 `opencode run`；`WUKONG_AGENT_SERVER_URL` 指向內建 `opencode-server` 而沒有 `COMPOSE_PROFILES` 時補上 `COMPOSE_PROFILES=server`。改動前先備份到 `.wukong-backups/`，其他自訂值不動；`COMPOSE_PROFILES` 已設定但不含 `server` 時只印警告。installer 會停止同一 project 已停用的 `opencode-server`；手動更新 Compose 時先執行以下命令，因為 profile 停用與 `--remove-orphans` 不會停止舊的 profile 容器：

```bash
docker compose --profile server stop opencode-server
docker compose up -d
```

本機模式不啟用週期性 server 重啟與啟動前 vacuum，這兩項只適用於明確啟用的共用 server。session 保留期清理在本機模式下，只有明確設定 `WUKONG_OPENCODE_SESSION_RETENTION_DAYS` 時才執行（2026-11-03 起；compose 會替每個服務設定這個變數，見下方「保留期清理」）。輔助回合與 `/new` 的 session 清理照常執行。

**快速開始：**

若你不是從 Git repository 使用，而是在空目錄部署，建議直接使用 installer：

```bash
mkdir wukong-docker && cd wukong-docker
curl -fsSL https://raw.githubusercontent.com/raybird/Wukong/main/scripts/install.sh | bash -s -- --mode docker
```

installer 會從 GitHub Release 下載並驗證 `SHA256SUMS`、`release-manifest.json` 與 Docker bundle，再從 GHCR pull manifest 指定的 immutable image digest，因此不需要 Rust、原始碼或本機 Docker build。

**升級既有 installer Docker 部署：**

若你當初是用 `install.sh --mode docker` 在空目錄產生部署檔案，請在同一個部署目錄重新下載新版 Docker bundle。`.env`、workspace、Compose override 與其他自訂檔會保留；`--upgrade` 只會覆蓋 bundle 擁有的 `docker-compose.yml`、`.env.example`、`LICENSE`、`scripts/install.sh`，然後 pull 並重建服務。

```bash
# 請在既有 Wukong Docker 部署目錄執行
curl -fsSL https://raw.githubusercontent.com/raybird/Wukong/main/scripts/install.sh | bash -s -- --mode docker --upgrade
```

> [!IMPORTANT]
> 目前版本（`.wukong-release` 的 `productTag`）是 v0.25.x 或更早時，不要直接升到最新版：先指定升到 v0.26.0，確認 `opencode-state` 已備份，再執行上面的指令升到最新版。installer 依目標版本的 compatibility metadata 決定要不要備份，只有 v0.26.0 會在 OpenCode V2 就地遷移 `opencode.db` 前備份 `opencode-state`；直接跳到 v0.26.1 以後的版本會略過這份備份，之後升級失敗或要退回舊版時，沒有遷移前的資料可還原（2026-12-01 補充）。
>
> ```bash
> curl -fsSL https://raw.githubusercontent.com/raybird/Wukong/main/scripts/install.sh | bash -s -- --mode docker --upgrade --version v0.26.0
> ls -l .wukong-backups/*/volumes/opencode-state.tar   # 應看到這次升級建立的備份
> ```

`--upgrade` 會先比對目標 release、`.wukong-release` 與目前的 Compose image 設定；已是相同版本時會直接結束，不呼叫 Docker。需要重新部署相同版本時可加上 `--force`。

目標 release 的 compatibility metadata（`data-compatibility.json` 的 `backupRequired`）要求備份時，installer 會在換上新版檔案之前先停止所有服務，把 `affectedState` 列出的 volume 打包到 `.wukong-backups/<前一版>-<時間>/volumes/<名稱>.tar`，位置記在 `.wukong-release` 的 `stateBackups`。2026-11-25 起換用 OpenCode V2 的版本會這樣備份 `opencode-state`（V2 第一次啟動時會就地遷移裡面的 `opencode.db`，issue-0044）。備份裡有 provider 憑證（`auth.json`）與完整對話，所以 `.wukong-backups/` 設為 0700、tar 設為 0600，舊版建立的目錄也會收緊；installer 建立或改寫 `.env` 時同樣設為 0600。備份失敗時 installer 會重新啟動原本的服務並中止，部署維持原版。

installer 以 `docker compose up --wait --wait-timeout 180` 啟用：有 healthcheck 的服務（wukong-web、server 模式的 opencode-server）要在 180 秒內變成 healthy，其他服務要在執行中，才算啟用成功（2026-11-26 起，PR #46）。所以 Docker Compose 必須支援 `up --wait-timeout`，不支援時 installer 在改動任何東西之前就中止。刻意回報 unhealthy 的服務也算失敗：例如沒設 `WUKONG_WEB_TOKEN`、又把 `WUKONG_WEB_ALLOW_INSECURE` 改成 1 以外的值時，Web 進入降級模式，升級與 rollback 都會被判為失敗；失敗訊息會提示用 `docker compose -p <project> ps` 查是哪個服務。升級失敗時部署已還原成前一版，修好設定後重新執行升級。rollback 則是檔案與 volume 換回前一版之後才等健康，等不到時 `.wukong-release` 已經記成前一版，修好設定後用 `docker compose -p <project> up -d` 啟動即可，不要再跑一次 `--rollback`。沒有 healthcheck 的服務一啟動就退出、由重啟政策拉起時，等待結果不一定抓得到。

新版啟用或健康檢查失敗時，installer 先停掉所有服務，把這些 volume 還原成備份（清空後整包解回，新版寫入的內容不保留），再換回前一版的檔案並啟動前一版；還原本身失敗時不啟動任何版本，服務維持停止，錯誤訊息會列出備份檔位置供手動還原。

installer 會把 Docker Compose project 記錄在 `.wukong-release`。既有部署若尚未記錄，會從現有 Wukong container 的 `com.docker.compose.project` label 判斷並沿用，避免升級時切換到另一組 volumes。只有全新安裝可用 `COMPOSE_PROJECT_NAME=<name>` 選擇 project；既有 metadata、container labels 與手動指定值不一致，或現有 containers 的 ownership 不明確時，installer 會在覆寫檔案或重建服務前中止。這個選項不會遷移或複製 volumes。

installer 不會呼叫 `docker compose build`、`down` 或 `down -v`；升級時也請不要手動使用 `docker compose down -v`，避免刪除 `wukong-data`、`opencode-config`、`opencode-state` 等持久化 volume。若你是從舊版升級且容器還在，想盡量保留尚未持久化的 opencode session，可先備份：

在同一部署目錄執行 `install.sh --mode docker --rollback` 可回復最近一個已驗證 release；`.env`、Compose override、workspace 保持使用者擁有，volumes 也不動，只有升級時依上述規則備份過的 volume 例外。compatibility metadata 缺少或拒絕目標版本時，installer 不會變更部署。

升級時備份過 volume（`.wukong-release` 有 `stateBackups`）的 rollback 會把這些 volume 一起還原成升級前的備份：例如從 OpenCode V2 版回到 V1 版時，`opencode-state` 回到升級前的內容，V1 時期的對話可以接續，**升級之後產生的對話不保留**（installer 會印出這一點與所用的備份）。還原前，installer 把目前的內容另存到 `.wukong-backups/<前一版>-rollback-<時間>/volumes/`，需要時可以手動取回。開始前會先確認每份備份都在而且可讀、拉下的前一版映像與升級前記錄的 digest 相同；任一項不成立就拒絕並說明原因，部署不變。

```bash
docker cp wukong-telegram:/home/wukong/.local/share/opencode ./opencode-session-backup
```

從 v0.14.1 起，Docker bundle 會額外持久化 `/home/wukong/.local/share/opencode`，讓 Wukong 的 `/data/memory.db` 中 `agent_sessions` 與 opencode 本身的 session 檔案一起跨容器保留；entrypoint 也會在降權前建立並修正 `/home/wukong/.local`、`/home/wukong/.local/share/opencode`、`/home/wukong/.local/state` 權限。

若你已經在 Git repository 中，也可以直接使用隨附的 compose 檔案：

```bash
# 1. 複製環境範例（Telegram token 可稍後透過 Web 設定）
cp .env.example .env
# 可選：編輯 .env 調整 USER_ID/GROUP_ID、Web port 等

# 2. 建置並啟動 Web Console + Telegram Bot + Scheduler
docker compose up -d

# 3. 開啟 Web Console，必要時在設定區填入 Telegram bot token / allowed IDs
open http://localhost:8787/

# CLI / opencode 只在需要時被動執行
docker compose run --rm wukong opencode
docker compose run --rm wukong wukong
```

Web Console 預設**只綁定本機 `127.0.0.1`**，開箱即用、不需任何設定，且不會對區網或公網開放。若要讓同網段其他裝置存取，請在 `.env` 設 `WUKONG_WEB_BIND=0.0.0.0` **並**設定 `WUKONG_WEB_TOKEN=<secret>`（對外開放卻無 token 時，`wukong-web` 會進入「設定錯誤」降級模式以防未認證外洩；詳見下方環境變數說明）。

> **設定錯誤降級模式**：當偵測到不安全綁定（對外開放但無 token）時，`wukong-web`
> 不會直接崩潰重啟，而是照常綁定並對**所有請求（含 `/healthz`）回應 `503`** 與一頁
> 修正說明。因此你會在瀏覽器直接看到原因與解法，`docker compose ps` 也會顯示
> `unhealthy`（而非不斷 `Restarting`）。設好 token 或 `WUKONG_WEB_ALLOW_INSECURE=1`
> 後重啟即恢復正常。
>
> 若 `localhost:8787` 連不上或顯示 503，查看服務狀態與日誌：
> ```bash
> docker compose ps wukong-web
> docker compose logs wukong-web
> ```

**啟用網路資訊檢索（Agent Reach + GitHub CLI）：**

Docker image 會預裝 `agent-reach` CLI 與 `gh`，但不會在 build 或 daemon 啟動時自動執行登入、Cookie 或 MCP 設定。若要讓 opencode/Wukong 具備更強的網路資訊檢索能力，請先用互動式 CLI runtime 完成一次性初始化：

```bash
docker compose run --rm wukong agent-reach install --env=auto
docker compose run --rm wukong agent-reach doctor
docker compose run --rm wukong gh auth login
docker compose up -d --force-recreate
```

請從 `wukong` CLI service 執行初始化，不要從 `wukong-web`、`wukong-telegram` 或 `wukong-schedulerd` 這類常駐服務執行互動式設定。初始化後，Agent Reach 狀態會保存在 `agent-reach-state` volume，GitHub CLI 認證會保存在 `gh-config` volume，Web、Telegram 與 Scheduler 會共用這些狀態。

部分 Agent Reach channel 需要 Cookie、Token 或平台登入態。請只在你信任的部署環境中提供這些憑證；不要把 Cookie 或 Token 寫進 `.env`，除非你明確接受該風險。若 Agent Reach 安裝流程改動了 opencode MCP 設定，請重啟相關 Docker 服務，因為 opencode 啟動後不會熱載入設定。

第一次啟動時，`wukong-telegram` 會保持待命而不是因缺少 token 重啟。開啟 Web Console 的設定區，填入 Telegram bot token 與允許的 chat/user ID 後，Telegram 服務會自動套用設定並開始 long-poll。

**自訂建構版本（可選）：**

```bash
# 指定版本（預設 v0.14.1）
docker-compose build --build-arg VERSION=v0.14.1

# 指定 target（預設 musl 靜態編譯，跨 distro 相容）
docker-compose build --build-arg TARGET=x86_64-unknown-linux-gnu  # glibc 動態連結
```

或在 `docker-compose.yml` 永久設定：
```yaml
services:
  wukong:
    build:
      args:
        VERSION: v0.14.1
        TARGET: x86_64-unknown-linux-musl
```

**AI Agent (OpenCode) 授權與多 Provider 設定：**

由於 Wukong 底層是由 `opencode` 驅動，您可以透過以下兩種方式在 Docker 環境中處理 AI 模型的授權與 Provider 設定：

*   **方法 A：互動式認證與 TUI 設定（推薦多 Provider 混合使用或 OAuth 帳號）**
    對於需要帳號驗證的服務（如 `opencode go` 雲端、GitHub Copilot）或想透過互動引導來新增 Provider（如 OpenAI、NVIDIA 等 API Key）：

    *   **方式一：進入 TUI 進行連線設定**
        執行以下指令開啟 `opencode` 互動視窗：
        ```bash
        docker compose run --rm wukong opencode
        ```
        進入介面後，輸入 `/connect` 並按 Enter，即可根據畫面 UI 提示選擇您的 Provider（如 NVIDIA NIM, OpenAI, Anthropic）並貼入 API Key。

    *   **方式二：進行 OAuth 帳號登入**
        如果使用的是官方雲端服務：
        ```bash
        docker compose run --rm wukong opencode auth login
        ```
        畫面上會顯示驗證網址與驗證碼，請在主機瀏覽器中開啟並完成登入。

    > [!NOTE]
    > 登入資訊存在 `opencode-state` volume 的 `auth.json`（`/home/wukong/.local/share/opencode/`）；模型等設定寫在 `opencode-config` volume 的 `user.json`。之後背景啟動 `wukong-web` 或 `wukong-telegram` 時會自動共享此授權狀態，不需重複設定。
    >
    > `opencode-state` 是升級時會備份、rollback 時會還原的 volume。升級之後才登入或換過的 provider，rollback 後會回到升級前的狀態，需要重新登入。

*   **方法 B：直接透過環境變數注入（適用於 OpenAI / Anthropic / NVIDIA 等單一 API Key）**
    如果不希望手動在 UI 輸入，可以直接將 API Key 透過環境變數注入容器：
    1. 在 `.env` 中加入您的金鑰（例如 `OPENAI_API_KEY=sk-...` 或 `NVIDIA_API_KEY=nvapi-...`）。
    2. 編輯 `docker-compose.yml`，在您需要啟動的服務（如 `wukong-web`、`wukong` 等）的 `environment` 區段中加上對應的環境變數名稱（例如 `- OPENAI_API_KEY` 或 `- NVIDIA_API_KEY`），Docker Compose 即會自動載入。

**環境變數說明（.env）：**

| 變數 | 說明 | 預設 |
| :--- | :--- | :--- |
| `USER_ID` / `GROUP_ID` | 與 host 對齊的 UID/GID，避免 volume 權限問題 | `1000` |
| `WUKONG_HOST_WORKSPACE` | Host 工作目錄路徑（opencode workspace） | `./workspace` |
| `WUKONG_AGENT_CMD` | 預設選按需本機控制程序；額外 run 旗標與任意命令走純 CLI。純 CLI 執行 opencode 時，Wukong 會補上 `--standalone --print-logs --log-level error`（命令裡已有 `--standalone` 或 `--server` 時不補 `--standalone`），以免回合跑進使用者自己的 V2 背景 service | `opencode run` |
| `WUKONG_AGENT_SERVER_URL` | 非空時選既有共用 server adapter；空值使用本機執行 | 空值 |
| `WUKONG_AGENT_SERVER_PASSWORD` | 共用 server 的密碼；設了 URL 就必填。compose 同時交給 opencode-server 與各入口；installer 升級時若缺少會自動產生 | 空值 |
| `WUKONG_AGENT_SERVER_FILE_MODE` | server backend 附件模式：共享工作區 `shared`、Base64 `inline`、停用 `disabled` | `shared` |
| `WUKONG_AGENT_SERVER_WORKSPACE` | `shared` 模式中 OpenCode server 看見的 workspace 絕對路徑 | `/workspace` |
| `WUKONG_TG_TOKEN` | Telegram Bot Token（選用；可由 Web `/settings` 設定，env 優先） | — |
| `WUKONG_TG_ALLOWED` | 允許的 Telegram chat ID（選用；可由 Web `/settings` 設定，env 優先） | — |
| `WUKONG_WEB_BIND` | Web Console 的 **host 端**綁定位址。預設僅本機可達；設 `0.0.0.0` 才對區網／公網開放（對外時請務必搭配 `WUKONG_WEB_TOKEN`） | `127.0.0.1` |
| `WUKONG_WEB_PORT` | Web Console 的 **host 端**對外埠（容器內固定聽 `8787`，此值只改 host 端映射） | `8787` |
| `WUKONG_WEB_TOKEN` | Web Console 存取密鑰。對外開放（`WUKONG_WEB_BIND=0.0.0.0`）卻未設此值時，服務進入「設定錯誤」降級模式（所有請求回 `503` 說明頁、healthcheck 標記 unhealthy）以防未認證外洩。可用 `Authorization: Bearer <token>` 標頭或 `?token=` 查詢字串提供 | — |
| `WUKONG_WEB_ALLOW_INSECURE` | 設為 `1` 時允許在無 token 下對外綁定（僅限可信內網）。**Docker Compose 預設為 `1`**（容器內必綁 `0.0.0.0`，安全邊界改由 host 端 `WUKONG_WEB_BIND` 控制）；對外開放建議改設 token 而非依賴此旗標 | `1`（compose） |
| `WUKONG_MEMORY_HOST` | `wukong-memoryd` 綁定位址（預設僅本機，避免記憶未認證外洩） | `127.0.0.1` |
| `WUKONG_MEMORY_TOKEN` | `wukong-memoryd` 存取密鑰（選用；設定後除 `/v1/health` 外皆需 `Authorization: Bearer <token>`） | — |
| `WUKONG_THINKING` | 啟用思考過程顯示 | `1` |
| `WUKONG_EMBED` | 啟用語意向量召回 | `0` |
| `WUKONG_SESSION_COMPACT_EVERY_TURNS` | 2026-11-26（#45）起不再讀取：Wukong 不依回合數壓縮，壓縮交給 OpenCode 的自動壓縮（`compaction` 設定）。留在 `.env` 裡也照常運作，可以刪掉 | — |
| `WUKONG_SESSION_LEASE_SECS` | session lifecycle lease 秒數，避免同一 scope 的回合互相覆寫 | `900` |
| `WUKONG_MEMORY_AUTO_MAINTENANCE` | schedulerd 是否啟用安全的 all-scope consolidation（只刪除已折疊來源） | `1` |
| `WUKONG_MEMORY_MAINTENANCE_INTERVAL_SECS` | schedulerd 自動 memory maintenance 間隔秒數 | `900` |
| `WUKONG_MEMORY_CONSOLIDATE_THRESHOLD` | 單一 scope 觸發自動 consolidation 的候選數 | `40` |
| `WUKONG_OPENCODE_SESSION_RETENTION_DAYS` | opencode session 保留天數。schedulerd 啟動 6 小時後第一次、之後每 6 小時，刪除超過此天數、且沒有任何 scope 指向的 session；設 `0` 停用；在 `.env` 留空或寫了無法解析的值也視為停用 | `30` |
| `WUKONG_BIN` | 排程能力說明裡使用的 `wukong` 指令路徑（agent 自行建排程時用） | `wukong` |
| `WUKONG_SCHED_NOTIFY` | schedulerd 是否把排程結果回送 Telegram（`0` 關閉） | `1` |
| `WUKONG_SCHED_PERMISSION` | 無人值守排程遇到 opencode 權限詢問時的處置；`allow` 才自動允許一次，其餘一律拒絕 | `reject` |
| `TZ` | 容器時區。**`opencode-server` 的重啟窗口是本地時間**，由此決定實際落點；不在 +08:00 才需要改 | `Asia/Taipei` |
| `WUKONG_OPENCODE_RESTART_WINDOW` | `opencode-server` 的離峰重啟窗口（`HH:MM-HH:MM`，可跨午夜）。**設為空字串完全停用** | `03:00-05:00` |
| `WUKONG_OPENCODE_RESTART_MIN_UPTIME_SECS` | 已執行未滿此秒數就不重啟，避免部署或故障後接連重啟 | `43200`（12h） |
| `WUKONG_OPENCODE_IDLE_QUIET_SECS` | 「閒置」須持續多久才動手（無 session 更新、`opencode.db` 無寫入） | `300` |
| `WUKONG_OPENCODE_CONN_GRACE_SECS` | 對外埠仍有 `ESTABLISHED` 連線時，最多再等多久才視為閒置的 keep-alive 並放行。`0` 表示不等待 | `1800`（30m） |
| `WUKONG_OPENCODE_CPUS` / `_MEM` / `_PIDS` | `opencode-server` 與 `cli` profile 的 cgroup 上限（agent 實際幹活的容器）。溫度壓不下來就調降 CPU；回合明顯變慢且溫度尚可再往上加 | `1.5` / `2g` / `256` |
| `WUKONG_SVC_CPUS` / `_MEM` / `_PIDS` | `wukong-web`／`wukong-telegram`／`wukong-schedulerd` 的 cgroup 上限。2026-10-04：預設也執行本機 agent；開 embedding 時另留模型空間 | `1.5` / `2g` / `256` |

**關於 opencode session 的保留期清理：** opencode 把每個 session 的訊息、片段與事件歷史存在 `opencode.db`，不會自己刪。Wukong 只在暫時的輔助 session（例如摘要）跑完、本回合新建的 session 執行失敗、session 輪替與 `/new` 時刪除 session，其餘（例如人工探測建立的）會一直留著。`wukong-schedulerd` 因此在啟動 6 小時後第一次、之後每 6 小時，刪除超過 `WUKONG_OPENCODE_SESSION_RETENTION_DAYS` 天、且沒有任何 scope 指向的 session，每輪最多 500 個、最長 5 分鐘。**仍被 scope 指向的 session 不論多舊都保留**（scope 指向子 session 時，整棵 session 樹都保留），所以對話延續不受影響；Wukong 自己另存對話，不讀舊的 opencode session。讀不到 scope 對應或列不出 session 時整輪不刪。生效條件依 backend 而定：

- **共用 server**：預設 30 天。
- **按需本機模式**：只有明確設定 `WUKONG_OPENCODE_SESSION_RETENTION_DAYS` 時才清（2026-11-03 起）。compose 會替每個服務設定這個變數，容器專屬的 `opencode-state` 因此會被清；在主機上直接執行、沒有設定這個變數時，`opencode.db` 視為與你自己的 opencode 共用，不清。本機模式每刪一個 session 都要啟動一次 opencode（實測約 0.7 秒），一輪 5 分鐘大約只刪得完 400 個；舊部署第一次清理時，剩下的會留到 6 小時後的下一輪。
- **純 CLI 模式**：一律不清。

schedulerd 啟動時的 `opencode session retention disabled (...)` 那一行會寫出停用的原因。手動的 `wukong opencode prune` 用同一個條件：本機模式沒有設定這個變數時只允許 `--dry-run`，實際刪除會被拒絕。

**這項清理假設 server 上的 session 都屬於這一套 Wukong、而且只有一份記憶庫在用它。** compose 部署成立，因為 `opencode-state` 與 `wukong-data` 兩個 volume 都是專屬的。三種情況不成立：

- **記憶庫與 server 完全對不上**（`WUKONG_MEMORY_DB` 打錯而開出空的記憶庫、或指到另一套部署的記憶庫）。這時 server 上還有人接著的 session 會被看成無主。防護：記憶庫指向的 session 若沒有任何一個出現在 server 的清單裡，整輪不刪，並在輸出與 schedulerd 日誌寫出原因與所用的記憶庫。全新的記憶庫因此要先跑過一個回合才會開始清理。唯一的例外是兩邊都是空的全新部署：那不算對不上，只是沒東西可清。
- **一個 server 被兩份記憶庫共用**（主機上的 `wukong` 與容器內的服務各用各的記憶庫卻指向同一個 server，或兩套部署共用一個 server）。**上面那道防護擋不住這種情況**：只要兩邊都在這個 server 上跑過回合，各自都「對得上」，而每一份記憶庫都會把對方還在續接的舊 session 看成無主——容器的 schedulerd 會自動刪掉主機那份指向的，主機上手動 `prune` 也會刪掉容器那份指向的。**一個 opencode server 只能對應一份記憶庫**；做不到時把 `WUKONG_OPENCODE_SESSION_RETENTION_DAYS` 設為 `0`，主機上也不要對它執行 `wukong opencode prune`。
- **把 Wukong 接到你自己也在用的 `opencode serve`**。只要 Wukong 在上面跑過回合，上述防護就會放行，而你自己超過保留期的 session 在 Wukong 看來就是無主的，會被刪除。**這種用法請把 `WUKONG_OPENCODE_SESSION_RETENTION_DAYS` 設為 `0`。**

套用前可先預覽，`exec` 預設是 root，要指定使用者：

```bash
docker compose exec -u wukong wukong-schedulerd wukong opencode prune --dry-run
```

輸出第一行是所用的記憶庫位置，接著列出將被刪除與受保護的 session。升級後 schedulerd 不會在啟動當下清理，有 6 小時可以先看這份預覽。反過來說，上次清理的時間沒有被保存：schedulerd 若每次都在 6 小時內重啟，清理就永遠不會執行，這時請手動執行 `wukong opencode prune`。受保護清單中「已超過保留期」的數量是被棄置 scope 的規模：它們不會被清理。同樣的數字每輪也會出現在 schedulerd 日誌的 `opencode_session_retention` 那一行。該行的 `anchored=false` 表示記憶庫與 server 對不上、這一輪沒有清理，下一行 `warning:` 會寫出原因與所用的記憶庫；`truncated=true` 表示 session 超過一次取回的上限（10,000 個），最舊的沒被看到。這時有一個已知的邊界：若某個 scope 指向的是一個被截掉的子 session，它的根 session 可能被當成無主而刪除。server backend 自己建立的對應一定指向根 session，所以只有 CLI backend 留下的對應會遇到。

**長期 session 的輪替（2026-11-03 起）：** 保留期清理不會動仍被 scope 指向的 session，而 Telegram 對話與每個排程都綁著一個一直續接的 session。compaction 只縮短送給模型的 context，`opencode.db` 裡的歷史一筆也不會少。因此每個回合開始時，Wukong 會看 session 開始了多久（2026-11-26 起每個回合都看，原本只在每 20 回合的 compaction 時點看）。超過 7 天就在新的 session 執行這個回合，並帶上上一回合的內容；取得新 session 後刪掉舊的。開始時間是 Wukong 第一次記下這個 session 的時間，存在記憶庫，不必每回合問 opencode；升級前就在的 session 由第一個回合查一次 opencode 的建立時間（`time.created`）補上，查不到時從那時起算。換 session 的回合如果失敗，舊 session 保留，下一回合再試。日誌關鍵字是 `session_rotation_due` 與 `session_rotated`。

刪除只把空間還給 SQLite 重用，檔案不會變小。`opencode-server` 容器每次啟動、在 server 開啟資料庫之前，會在可回收空間達 25% 且剩餘磁碟不小於資料庫 2 倍時執行 `VACUUM`；既有的離峰重啟讓這大約每天發生一次。本機模式不做 vacuum：三個服務都可能隨時啟動 opencode 開著這個資料庫，沒有一個保證沒人在用的時間點；空出的頁面會被之後寫入的資料重複使用，檔案不會再長大，只是不會縮小。`VACUUM` 的暫存複本寫在資料庫旁邊（entrypoint 設了 `SQLITE_TMPDIR`），不佔容器的根檔案系統。回收失敗（例如資料庫被鎖）只記一行警告，不影響 server 啟動。日誌關鍵字是 `opencode_db_vacuum`。

這項清理刪不到**長壽的 scope session**——一個用了幾個月的聊天 scope，它的 session 會持續累積歷史，而它正是被保護的對象。如果 `opencode.db` 仍然很大，先用預覽看可刪的佔多少。

**關於選用 opencode server 的週期性重啟（2026-10-04）：** `opencode serve` 常駐不死，每回合的殘留（heap、快取、DB handle）全部留存，idle CPU 會隨累積工作量上升；CLI 模式沒有這個問題，因為 `opencode run` 每回合退出，等於免費獲得重置。容器內因此常駐一個 supervisor，在 `WUKONG_OPENCODE_RESTART_WINDOW` 的窗口內、且判定閒置時讓 server 自行退出，由 `restart: unless-stopped` 拉起。閒置的判準是：無近期 session 更新、`opencode.db` 已停止寫入（後者用來涵蓋 compaction 等背景工作）。

對外埠的 `ESTABLISHED` 連線**不是**否決條件，而是一段有上限的等待（`WUKONG_OPENCODE_CONN_GRACE_SECS`，預設 30 分鐘）。原因是連線數不等於有工作進行中：`wukong-schedulerd` 對 server 保有長生命週期的 HTTP 連線、閒置時也不斷開，早期版本把它當成活躍工作，於是條件永遠湊不齊、重啟從未發生。但這個訊號也不能丟掉——一個安靜超過 `WUKONG_OPENCODE_IDLE_QUIET_SECS` 的長工具呼叫期間，session 與 `opencode.db` 都可能毫無寫入，那時連線是唯一還在說「有人接著」的東西。預設的 30 分鐘刻意大於 `WUKONG_AGENT_TIMEOUT_SECS`（1200 秒）：撐過那個時間的回合，gateway 自己也已經放棄了。

窗口內若始終不閒置就**跳過、等隔天，不會強制中斷進行中的回合**。代價是：若排程任務集中在凌晨，server 可能長期湊不齊條件而從不重啟——那時該換窗口，而不是調短門檻。是否真的重啟過，看 `docker logs wukong-opencode-server | grep wukong-idle-restart`；每次跳過都會寫明是哪一項條件沒過。

**關於資源上限：** 上限一律**改在 `.env`，不要直接編輯 `docker-compose.yml`**——後者由 release bundle 擁有，`install.sh --upgrade` 會覆寫它，手改會無聲消失；`.env` 則會保留。另外要知道設了 `mem_limit` 就多出一種原本不存在的失敗模式：容器可能被 OOM kill 再由 `restart` 拉起，進行中的回合會遺失。調低之前先用 `scripts/collect-opencode-baseline.sh` 確認 cgroup `memory.events` 的 `oom` 仍為 `0`。

**Volume 架構：**

```
┌─────────────────────────────────────────────────────────┐
│  Host                      │  Container                │
├─────────────────────────────────────────────────────────┤
│  ./workspace               →  /workspace                │  (opencode 工作空間)
│  Docker Volume:            →  /home/wukong/.config/   │  (opencode 設定隔離)
│    opencode-config            opencode/                 │
│  Docker Volume:            →  /home/wukong/.local/    │  (opencode session)
│    opencode-state             share/opencode/           │
│  Docker Volume:              →  /data/                  │  (wukong 記憶資料庫與設定)
│    wukong-data                                           │
└─────────────────────────────────────────────────────────┘
```

## 模型額度不足與上游錯誤診斷（2026-10-26）

2026-10-26 起，Wukong 遇到上游錯誤時立即中止回合，不等 1200 秒逾時。當時針對的是 OpenCode 1.19.3：額度用完時只在日誌輸出 `message="stream error"`，串流卻靜默掛起。2026-11-25 換用 OpenCode V2（issue-0044）後，錯誤由 V2 的事件或 `--format json` 的 error 行回報，Wukong 依錯誤類型與 HTTP 狀態碼分類：

| 上游情況 | V2 的錯誤 | Wukong 回報 |
|---|---|---|
| 額度用完或限流 | `provider.free-limit`、`rate-limit`、`quota` 等，或狀態碼 429 | 上游模型錯誤（上游限流） |
| 模型下架或不存在 | 狀態碼 410（例如 NVIDIA 回 `provider.invalid-request`「reached its end of life」），或 `provider.no-route` | 上游模型錯誤（模型已下架） |
| 連不到上游 | V2 持續重試 `transport`、`connect` 等錯誤超過 90 秒 | 上游模型錯誤（上游連不到），訊息附重試次數 |

- 重試在 90 秒內恢復時，回合照常完成。
- 上游接受連線卻遲遲不回應時，由 opencode 自己的逾時處理。2026-11-25 演練時，V1 碰到 NVIDIA 300 秒沒有回應 header，回合以 `ProviderHeaderTimeoutError` 結束；V2 遇到同樣情況會怎麼結束，沒有實測。

處理方式如下：
- **立即失敗**：收到上游錯誤後立即中止回合，保留原始錯誤原因，不再等待 1200 秒逾時。
- **排程診斷**：排程 run 結果標記為 failure，並標記 `[上游失敗: 達到請求頻率或額度上限]` 與詳細錯誤內容，可直接透過 `wukong schedule runs` 檢視。
- **處置方式**：
  1. **調整 Wukong 明確模型設定**：若已在 Wukong 設定了預設模型（例如 `/data/settings.json` 的 `agent.default_model`），每個回合會明確傳入該模型覆寫 OpenCode 預設值，派出的 subagent 也用同一個模型。可透過 Web Console 設定頁面（`/settings`）切換為其他可用模型，亦可進入 Wukong REPL 使用 `/set_models <model>` 指令設定。若欲完全移除覆寫、交由 OpenCode 預設決策，需手動自 `/data/settings.json` 中將 `agent.default_model` 設為 `null` 或刪除該欄位（現有 Web 與 REPL 介面不接受空值輸入）。
  2. **配置 OpenCode 模型與補充額度**：若未在 Wukong 指定明確模型，可在 `opencode-config` Volume 的 `user.json` 中配置替代模型；或至模型供應商處確認 API 金鑰並補充帳戶額度。

