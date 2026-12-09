# Changelog

本專案的所有重要變更都會記錄在此檔。

格式依循 [Keep a Changelog](https://keepachangelog.com/zh-TW/1.1.0/)，
版本號採用 [Semantic Versioning](https://semver.org/lang/zh-TW/)（實際發佈 tag 為 `v0.16.x`）。

> 本 CHANGELOG 自 `v0.16.35` 起維護；更早的版本紀錄請見
> [GitHub Releases](https://github.com/raybird/Wukong/releases) 與 `git log`。
> 維護方式：每次發佈前，把 `Unreleased` 區塊的條目整理為新版本區塊並標上發佈日期。

## [Unreleased]

## [0.27.0] - 2026-12-09

### ⚠️ 升級注意

- **啟用 Memoria 記憶層、而且 `.env` 把 `WUKONG_MEMORIA_VERSION` 鎖在 1.x 的 Docker 部署，升級前先改成 2.0.0 以上或刪掉那一行；
  `WUKONG_MEMORIA_NODE_MAJOR=18` 也一起刪掉。**
  映像換成 Node 24 之後，Memoria 1.x 裝不起來；沒改的話 runtime 建置失敗，installer 會還原升級前的版本。
  升級前也請備份 `memoria-data` volume（步驟見 `docs/docker.md`「選用的 Memoria 記憶層」）。

### Changed

- **Docker 映像的 Node 從 18 換成 24。** Node 改從以 digest 釘選的官方 `node:24-bookworm-slim` 複製，
  不再用 Debian bookworm 套件的 18。agent 在 shell 裡用 npm、npx 自己安裝的工具也會在 Node 24 上執行。
- **Memoria 記憶層的預設版本從 1.28.1 升到 2.0.0。** 2.0.0 改用 Node 內建的 SQLite，需要 Node 22.16 以上；
  資料不需要遷移。runtime 映像與 volume 的版本標記改帶 Node 大版本（例如 `2.0.0-node24`），
  Node 換版時會自動重建並重新發佈，不會沿用舊 Node 建置的 runtime。

## [0.26.1] - 2026-11-30

### ⚠️ 升級注意

- **從 v0.25.x 或更早版本升級的 Docker 部署，請先升到 v0.26.0 再升到本版。** OpenCode V2 的資料遷移是單向的，
  只有 v0.26.0 的升級流程會先備份 `opencode-state`；本版不遷移資料，升級時不再停服務備份，
  `--rollback` 只能回到 v0.26.0。

### Fixed

- **記憶整併改用設定的預設模型。** 自動整理、排程的整併工作與 `wukong memory consolidate` 原本不指定模型，
  摘要請求落到 OpenCode 自己的預設模型（沒另外設定時是免費方案），不受你選的預設模型影響。現在三條路徑都用
  預設模型，schedulerd 每次整理前重讀設定，改模型不用重啟。設定檔無法解析時，schedulerd 會跳過那一輪自動整理
  並記一行警告；沒設定預設模型時行為不變。（#48）

## [0.26.0] - 2026-11-28

### ⚠️ 升級注意（Breaking）

- **共用 server 模式（設了 `WUKONG_AGENT_SERVER_URL`）必須設定密碼。** 沒設時三個入口啟動就報錯。用
  `install.sh --upgrade` 升級時，installer 會先備份 `.env` 再自動產生一組；自己用 compose 部署的，在 `.env`
  加上：

  ```dotenv
  WUKONG_AGENT_SERVER_PASSWORD=<openssl rand -hex 24 的輸出>
  ```

- **只支援 OpenCode V2。** Docker 映像已內建 V2（2.3.2），不用另外處理。binary 模式要自己把 PATH 上的
  `opencode` 換成 V2，步驟與備份方式見 `docs/installation.md`「Binary 模式換用 OpenCode V2」；還是 1.x 時，
  第一個回合就會報錯。
- **Docker 升級會先停服務、備份 `opencode-state`。** V2 第一次啟動會就地遷移 `opencode.db`，而且是單向的，
  所以這次升級會花比較久；備份放在 `.wukong-backups/`，`--rollback` 時一起還原。
- **悟空不再自己改檔。** 建檔、改程式、跑測試一律派給 subagent，這類任務比以前多幾步、慢一些；
  規劃偏好與 Web 的技能偏好頁已移除。

### Changed

- **每個回合只呼叫一次悟空，規劃、技能與壓縮交給 OpenCode V2。** 以前每回合先跑一次 planner 選角色與技能，
  再依序接力執行最多三棒；現在悟空直接回答，需要時自己用 V2 的 subagent 派給 explorer、oracle、librarian、
  fixer、designer（#45）：
  - 不用工具的簡單問題，每回合的模型呼叫從 3 次降到 1 次，本機模式每回合只啟動一次 opencode。
  - 悟空不能自己改檔，終端機只能跑排程與長期記憶指令；建檔、改程式、跑測試一律派給 subagent，所以這類任務
    比以前多幾步、慢一些。
  - 排程或 Web 指定了模型時，派出的 subagent 也用同一個模型。
  - 最終回覆是空的時，改成在同一個 session 補送一次修復提示，不再取前一棒的輸出。
  - 派出的 subagent 都回報之後回合才結束；取消或失敗的回合會一併中斷派出去的 subagent。
- **人格、派工規則與各種能力說明寫進 Wukong 管理的 agent 定義，不再附在每則訊息裡。** 入口啟動時寫到工作區的
  `.opencode/agents/`（`wukong.md` 與五個 subagent），升級後自動換成新版；改了 `SOUL.md`、`WUKONG_MEMORIA_HINT`
  或 `WUKONG_BIN` 要重啟入口才生效。這六個檔案不要手改，下次啟動會被覆寫（#45）。
- **技能改由 V2 的 skill 機制提供。** 八個 Superpowers 技能寫到工作區的 `.opencode/skills/`，模型依技能的說明
  自己載入；prompt 不再附技能規範。舊的 `.wukong/skills/superpowers` 不再寫入，可以刪掉（#45）。
- **工作區的 `AGENTS.md` 與舊範本相同時自動換成新版。** 先備份成 `AGENTS.md.bak-{版本}`；改過的不動，log 會
  提醒其中過時的段落（人格那一句、「技能動態加載機制」）（#45）。
- **正在處理的角色改顯示成「悟空」或「悟空·fixer」。** Telegram 的狀態泡泡、Web 的進度、排程執行中的訊息
  都一樣，subagent 回報後回到「悟空」；排程失敗訊息從「第 2 棒 fixer 失敗」改成「悟空·fixer 失敗」，fixer 回報之後才失敗的記成「悟空失敗」；
  Web 另外顯示 subagent 的產出卡片（#45）。
- **Wukong 不再每 20 回合壓縮一次 session。** 壓縮交給 OpenCode 自己的自動壓縮；`WUKONG_SESSION_COMPACT_EVERY_TURNS`
  不再讀取，留在 `.env` 裡也不會報錯。session 開始超過 7 天時，改成在下一個回合開始時就換新的（以前要等到
  壓縮的時點）（#45）。
- **換用 OpenCode V2。** 映像內建的 opencode 從 V1（`opencode-ai` 1.19.6）換成 V2（`@opencode/cli`，固定
  2.3.2），Wukong 只支援 V2。Telegram、Web、排程與 CLI 的使用方式不變：
  - V1 時期的對話換版後照常接續。V2 第一次啟動時會就地遷移 `opencode.db`。
  - 上游錯誤照樣分類為上游限流、模型已下架、上游連不到。V2 持續重試超過 90 秒就中止回合，
    回報「上游連不到」。
  - 你的 `user.json` 不用改，V2 會轉換 V1 的設定鍵；轉換不了的鍵（例如 `compaction.prune`、
    `tail_turns`）會被忽略（#44）。
- **共用 server 模式必須設定密碼。** V2 的 server 一定有密碼，所以啟用 `opencode-server`（設了
  `WUKONG_AGENT_SERVER_URL`）時要在 `.env` 設 `WUKONG_AGENT_SERVER_PASSWORD`：
  - compose 會把同一組密碼交給 server 與三個入口。沒設時入口啟動就報錯。
  - installer 升級時若發現沒設，會先備份 `.env` 再自動產生一組，輸出不會印出密碼。
  - basic auth 的使用者名稱固定是 `opencode`，`WUKONG_AGENT_SERVER_USERNAME` 不再有作用。
  - opencode-server 的 healthcheck 改為帶認證查詢 `/api/info`（#44）。
- **自訂 `WUKONG_AGENT_CMD` 的 opencode 命令會自動加上 `--standalone`。** V2 的 `opencode run` 預設會
  連到背景 service；在主機上那可能是你自己的 opencode，回合會跑進你的資料裡。命令裡已經有
  `--standalone` 或 `--server` 時照你的設定（#44）。
- **`/providers` 改為列出 `opencode auth list` 的輸出，格式與以前不同。** V2 沒有 `providers list`；新的
  輸出列出已設定的 provider、憑證類型與是否已存，不印密鑰。`/models`、Web 的模型清單與系統診斷照常，
  這些命令都用一次性的私有 server，不會在容器或你的主機上留下 V2 的背景 service（#44）。
- **共用 server 模式的閒置重啟問不到 session 列表時，log 會寫出原因。** 例如沒有密碼、密碼被拒、
  回應格式不符；以前這些情況跟「有 session 剛更新」印成同一句。判斷閒置改查 V2 的 `/api/session` 並帶
  密碼，重啟的條件不變（#44）。
- **Docker 升級與 rollback 改為等服務健康才算成功。** installer 以 `docker compose up --wait --wait-timeout 180`
  啟用：有 healthcheck 的服務（wukong-web、server 模式的 opencode-server）要在 180 秒內變成 healthy，其他服務
  要在執行中。以前只看容器有沒有建立。
  - 新版的這些服務啟動後才變 unhealthy 時，照樣先還原再啟動前一版。
  - rollback 後前一版的服務沒有變健康時，installer 以失敗結束並說明怎麼查、修好後怎麼啟動；部署已經是前一版，
    不要再跑一次 `--rollback`。
  - Docker Compose 必須支援 `up --wait-timeout`，不支援時 installer 在改動任何東西之前中止。
  - 沒設 `WUKONG_WEB_TOKEN`、又把 `WUKONG_WEB_ALLOW_INSECURE` 改成 1 以外的值時，Web 會刻意回報 unhealthy
    （降級模式），升級會被判為失敗，要先修好設定（PR #46）。

### Added

- **Docker 升級前會備份 `opencode-state`，rollback 時一起還原。**
  - 升級：installer 先停止服務，把 volume 打包到 `.wukong-backups/`。
  - 新版啟用失敗：先還原再啟動前一版。
  - `--rollback`：把 `opencode-state` 還原成升級前的備份。V1 時期的對話可以接續，升級之後的對話不保留；
    installer 會印出這一點，並把還原前的內容另存一份。
  - 登入資訊（`auth.json`）也在這個 volume，升級之後才登入的 provider，rollback 後要重新登入。
  - 備份含 provider 憑證與完整對話，所以 `.wukong-backups/` 是 0700、tar 是 0600；installer 建立或改寫
    `.env` 時也設為 0600。
  - 要備份的 volume 清單（release manifest 的 `affectedState`）讀不出來時，installer 在停服務之前中止，
    不會在沒有備份的情況下升級（#44、PR #46）。
- **binary 模式偵測到 V1 時明確報錯。** PATH 上的 `opencode` 是 1.x 時，第一個回合就回報要改裝 V2，不會等到
  agent timeout。換裝步驟與備份方式見 `docs/installation.md`「Binary 模式換用 OpenCode V2」（#44）。

### Removed

- **Web 的技能偏好頁。** `Skills` 分頁、`/skills` 指令與 `/api/skills/catalog`、`/api/skills/preferences` 已移除：
  planner 拿掉之後偏好不再影響回合。設定檔裡留著的 `planner_preferences` 照常載入，不會報錯（#45）。

### Fixed

- **共用 server 模式下，用對話建立的排程現在會執行。** 這個模式的 agent 在 `opencode-server` 容器裡執行指令，
  而它沒有掛 Wukong 的資料 volume：助手回覆「已建立排程」，排程卻寫進容器自己的資料庫，Web 看不到、也永遠
  不會執行（v0.25.1 起就是如此）。compose 現在讓 `opencode-server` 共用 `/data/memory.db`。升級前在這個模式
  建立、列不出來的排程，請重新建立一次（#45）。
- **Docker `--rollback` 不再一律被拒絕。** `release/data-compatibility.json` 的 `rollbackSafeTo` 自 2026-07 起停在
  v0.17.1，之後所有版本的 rollback 都因此被拒絕；現在改成 v0.25.1（#44）。
- **Docker `--rollback` 不帶 `--version` 時回到前一版。** v0.18.0 起，沒指定版本時 installer 會拿 GitHub 上
  最新的 release 去比對前一版，升級到最新版之後執行 `--rollback` 會被拒絕（「metadata is invalid」）。現在
  只有明確指定 `--version` 時才比對，與 binary 模式的 rollback 相同（PR #46）。

## [0.25.1] - 2026-11-20

### Fixed

- **Telegram 的處理進度在思考內容很長時不再停住、消失。** 進度原本會把整個回合的思考全文放進去，超過
  Telegram 的 4096 字上限後，每次更新與 20 秒一次的重送都被拒收，畫面停在最後一次送成功的文字，約 60
  秒後消失。現在放得下就照常顯示全文，超過時只留最後面放得下的部分、前面加「…」。群組的狀態訊息也一樣
  （#39）。

## [0.25.0] - 2026-11-19

### Changed

- **容器的按需本機模式也會清理 opencode session。** 原本只有共用 server 模式會清，v0.22 起預設的
  本機模式完全不清，`opencode.db` 因此沒有上限地成長。現在只要明確設定
  `WUKONG_OPENCODE_SESSION_RETENTION_DAYS`（compose 預設為 30），schedulerd 就照同樣的規則清理；
  在主機上直接執行、沒有設定這個變數時維持不清，以免刪到你自己的 opencode session；手動的
  `wukong opencode prune` 同樣只允許 `--dry-run`。設成 `0` 可停用（#28）。
- **長期續接的 session 超過 7 天會換新。** Telegram 對話與排程各綁著一個一直續接的 session，
  compaction 只縮短 context，資料不會減少。現在到 compaction 時點（預設每 20 回合）時，若 session
  建立已超過 7 天，就改成換新的 session，並把上一回合帶給新 session，舊的隨後刪除（#28）。

### Fixed

- **Web 即時事件不再無限累積。** Telegram 回合寫入的 `chat_live_events` 原本只寫不刪；schedulerd
  的維護迴圈現在會刪掉超過 24 小時的事件（#28）。
- **Telegram 回覆的清單、標題與引言排版修正。** 子清單原本直接黏在父項同一行、編號清單的號碼全變成
  •；現在每項各占一行，子清單每層縮 2 空白、符號依層級為 •、◦、▪，編號保留原號碼，項目裡的第二段與
  換行對齊該項文字。H1 標題改為粗體加底線，與其他層級區分；`<think>` 區塊連同內容不再顯示（表格裡、
  巢狀、沒有結尾的也一樣，程式碼裡的照常顯示）；巢狀引言攤平成一層。排程結果回送也一樣（#31）。
- **Telegram 拒收 HTML 時，該段回覆改以純文字送達。** 回覆的某一段 HTML 被 Telegram 判定格式錯誤
  （400 `can't parse entities`）時，原本那段直接遺失，排程結果回送連後面的段落也一起不送；現在同一段
  會拿掉標籤、連結寫成「文字 (網址)」後以純文字重送，其他段落照常送出，stderr 另記一行警告（#32）。
- **HTML 屬性或註解裡的 `<think>` 字串不再截掉後面的回答。** 回覆裡像 `<span title="<think>">`、
  `<!-- <think> -->` 這樣的寫法，原本被當成沒有結尾的 think，從那裡到訊息結尾整段不顯示；think 區塊裡
  屬性或註解帶 `</think>` 時，think 則會提早結束、推理內容外露。現在屬性值、註解、處理指令、CDATA 與
  宣告裡的字串都不算 think 標籤，照原本跳脫後顯示（#34）。
- **Telegram 回覆裡的連結與長訊息切段修正。** 網址含 `"` 的連結原本整段被 Telegram 拒收、退回純文字，
  網址含 `<`、`>` 的連結則被 Telegram 無聲丟掉；現在這三個字元改成 `%22`、`%3C`、`%3E`，連結照常可點。
  長回覆切段時不再把 `&amp;` 這類實體切成兩半而顯示錯字。網址超過 2048 bytes 的連結原本會讓一則回答
  拆成十幾到數百則、每則只有一個字；現在改寫成「文字 (網址)」的純文字，照一般文字切段，每段都不超過
  4096 bytes。排程結果回送也一樣（#36）。
- **Telegram 回答 agent 的提問後看得到處理進度。** 原本按下回答後只剩「已送出回答。」，要等最終回覆才
  知道回合還在跑；現在送出成功後馬上在問題下方顯示「已收到回答，繼續處理…」，取消或逾時後顯示「繼續
  處理…」，之後照常隨角色、思考與工具更新。私人聊天的進度草稿不刷新約 60 秒會被 Telegram 收掉，現在
  超過 20 秒沒有更新就重送一次；等你回答問題時進度不重送也不更新，問題訊息留在最下方（#39）。

## [0.24.0] - 2026-10-28

### Added

- **每個排程可以指定自己的模型。** CLI `schedule add-turn` 新增選用的 `--model`，另有
  `schedule set-model --id <id> [--model <m>]`（省略 `--model` 就改回預設模型）；Web 排程頁的
  每張對話排程卡片也能指定或清除。有指定的排程不受預設模型變更影響，沒指定的（包括升級前建立的）
  照舊使用執行當下的預設模型。助手在對話中也知道這兩個指令（#26）。
- **Web 以 Provider → Model 兩級選單設定模型。** Settings 的預設模型與排程卡片改用兩級選單，
  清單來自新的 `GET /api/models`（執行 `opencode models`，依 Provider 分組，快取 5 分鐘）；
  清單取不到時退回手動輸入，已存的模型不在清單中時照原值顯示並標示（#26）。

### Fixed

- **模型額度不足或上游串流錯誤立即回報，不再苦等逾時。** OpenCode 1.19.3 在本機執行遇到上游
  模型額度耗盡（如 `AI_APICallError: Free usage limit reached`）或串流錯誤時，SSE 串流
  不會發送 error 或 idle 事件，導致回合等待滿 1200 秒後才被逾時中斷，真實錯誤被掩蓋。
  現在按需啟動本機程序時加上 `--print-logs` 並監聽 stderr 串流錯誤，一旦偵測到主要請求的上游失敗
  立即結束回合並回傳原始錯誤原因；排程 run 結果會標記為 failure 與
  `[上游失敗: 達到請求頻率或額度上限]`，方便直接診斷。標題生成與子代理的背景錯誤不會
  中止仍可成功的主要回合（#24、#25）。原定以 v0.23.1 發佈，該版本沒有打 tag，改隨本版一起發佈。
- **Web 呼叫 opencode 逾時後不再留下背景行程。** System 診斷與模型清單（`/api/models`）執行
  `opencode models` 等指令超過 5 秒放棄等待時，一併終止 opencode 子行程（#26）。


## [0.23.0] - 2026-10-21

### Changed

- **daemon 重啟後，中斷的那一次排程不再重跑。** 過去 `wukong-schedulerd` 在回合執行到一半時
  結束，lease 一到期就會重新取得同一次排程、從頭再跑，中斷前已經做過的事可能重複；在 lease
  到期前就重啟時，舊的 run 還會一直停在 running。現在：
  - Turn 排程開始執行時就推進下次執行時間，中斷的那次等下一個 cron 時間點；取得了但還沒開始的
    排程，以及維護排程，照常補跑。一次性提醒如果在執行中被中斷，要等下一個符合 cron 的時間才會
    再觸發。
  - 每輪掃描（包括 `--once`）都把 lease 已到期的 running run 標成 interrupted。
  - daemon 以常駐模式啟動時，清掉排程已不存在的排程 scope，例如排程在執行中被刪除、行程又剛好
    結束時留下的，或 #17 之前刪除排程時留下的。

- **刪除排程會一併清掉它的記憶與 session。** 排程回合在自己的 `agent:schedule-<job id>`
  執行之後，刪除排程只刪掉排程本身，它的記憶與 session 指向會一直留著，opencode 的
  session 也因此永遠不會被保留期清理刪掉。現在 `schedule rm` 與 Web 的刪除會一併清掉這個
  scope。排程如果正在執行（例如一次性提醒在回合中刪掉自己），就先刪排程、等回合跑完再清，
  回合照常成功，結果也照常送到 Telegram。過去這種情況會被誤報為 lease 被其他 worker
  接手，結果也不會送出。

- **長時間排程看得到進度，執行中不會被重複執行。** 過去排程 run 從開始到結束訊息都是空的，
  逾時只留下一句「本機 OpenCode 回合逾時」，看不出卡在哪一棒；job lease（300 秒）與
  session lease（900 秒）在執行中也不續租，回合跑得比 lease 久時，手動 trigger 會再跑一次、
  兩個回合共用同一個 opencode session，原回合做完卻被記為失敗。現在：
  - `wukong schedule runs` 會顯示執行中的階段與已執行秒數。
  - 失敗訊息開頭會標出失敗的階段。
  - 回合執行中會持續續租兩種 lease，行程中止後 lease 照原本的時間到期。
  - 手動 trigger 碰到執行中的排程時印「排程正在執行中」，已停用的排程印「排程已停用」。
  - daemon 同一次取得的多個排程，排在後面的若在等待期間已被手動 trigger 執行，輪到時會跳過，不再重跑。

  聊天、Web、CLI 的長回合也一樣會續租 session lease。
- **同時執行的回合會互相告知。** 聊天與排程在同一個工作目錄執行，可能同時改到同一批
  檔案。現在回合開始執行時，如果另有回合正在執行，agent 會在每一棒的提示中看到
  `[其他回合正在執行]`，列出對方是哪個排程或對話，並被要求不要修改或提交不是自己造成的
  變更。只是告知，不會排隊或阻擋；先開始的回合不會得知後來者。
- **排程回合不再寫進使用者的記憶。** 過去 Turn 排程在建立者的 scope 執行，每次觸發都把
  提示詞與報告寫進使用者記憶、與真人對話混在一起召回，也接續使用者的對話 session。
  現在排程回合在自己的 `agent:schedule-<job id>` 執行：記憶、召回與 session 都在那裡，
  同一個排程的多次觸發彼此延續；排程的 `--scope` 只代表擁有者，Telegram 回送與聊天紀錄
  照舊。既有排程下次觸發即切換，已寫進使用者記憶的舊紀錄不會清除。對話中要查排程回報過
  什麼，助手會改用 `wukong schedule runs --id <id>`。
- **簡單追問不再啟動完整調查。** 規劃角色與技能的 planner 過去只看到本次訊息，
  像「所以沒辦法跑成功嗎」這種追問會被當成除錯任務，每次都掛上
  `systematic-debugging`，有時還排兩棒，重新調查上一回合已經回答過的事。
  現在 planner 會一併收到上一回合（每筆上限 800 字）：上一回合已能回答、
  且不要求新查證的追問只排一棒、不掛技能；要求重新查核、需要新資訊或要實際操作的
  任務照常規劃。沒有上一回合時，planner 收到的內容與先前相同。

## [0.22.1] - 2026-10-07

### Changed

- **Docker 安裝與升級會自動遷移 `.env`。** 舊範本原封未動的
  `WUKONG_AGENT_CMD=opencode run --dangerously-skip-permissions` 改寫成 `opencode run`；
  `WUKONG_AGENT_SERVER_URL` 指向內建 `opencode-server` 而沒有設定 `COMPOSE_PROFILES` 時，
  補上 `COMPOSE_PROFILES=server`，維持原本的共用 server。改動前先備份到
  `.wukong-backups/`，啟動失敗時連同 `.env` 一起還原；其他自訂值不動。
  `COMPOSE_PROFILES` 已設定但不含 `server` 時只印警告。已經升到 v0.22.0 的部署，
  加上 `--upgrade --force` 重跑一次 installer 就會遷移。
- **最後一棒只注入與輸入相關的記憶。** 過去每一棒都固定注入前 5 筆記憶全文，其中「最近」
  來源讓最近的回合不論是否相關都擠進去，而最後一棒本來就靠 session 接續近期對話。現在
  最後一棒只取關鍵字或語意相符的記憶（開啟 embedding 時 cosine 須 ≥ 0.4），不相關就不
  注入；沒有 session 的輔助棒另外帶上一回合，看得懂「剛剛那個」。每筆注入的記憶上限
  800 字，超過截斷並標示。相關度查詢會排除停用詞與回合記憶固定帶的 `User`／`Assistant`
  標籤。Web 與 memoryd 的 `hybrid` 查詢行為不變；memoryd 另可指定 `"mode":"relevant"`。

### Fixed

- **同一個 session 只有第一個回合寫入長期記憶。** 回合記憶的防重複 key 綁在 session 上，
  而 session 會跨回合沿用，第二回合起全部被當成重複略過、沒有任何錯誤（自 2026-07-05
  起）。現在每個回合都寫入。修正前的回合不補寫：完整內容仍在聊天歷史中。
- **自動記憶維護遇到一個 scope 失敗不再中止整輪。** 摘要模型無法使用時，排在後面的 scope
  每一輪都會被擋住；現在只跳過失敗的 scope 並記錄 `memory_consolidate_failed`。
- **摘要回傳空白時保留原始記憶。** 過去會寫入一筆空摘要，原始記憶隨後被刪除。
- **Telegram 的檔案互動規則不再寫進記憶或用於召回。** 啟用檔案回傳時，每則輸入附加的
  `[Wukong 檔案互動規則]` 過去會一併存成使用者記憶並拿去召回，讓任何新輸入都「關聯」到
  所有過去的 Telegram 記憶。現在規則只送給 agent，新寫入的記憶也不再帶規則文字。修正前
  已存的舊記憶不清理，本身仍帶著規則文字，遇到與檔案相關的查詢（例如「把這個檔案轉成
  PDF」）仍可能被召回；每個 scope 約一兩筆。

### 已知限制

- 修正後長期聊天的 scope 會開始累積回合記憶，達 40 筆時由 schedulerd 合併成摘要。摘要
  不會再被清理，也不會再合併；沒有執行 schedulerd 的部署不會合併。
- 中文常見二字詞（如「我們」「什麼」）仍算關鍵字關聯，可能讓不相關的中文記憶進入最後一棒。
  停用詞清單待以真實記憶資料決定。
- 沒有 session 可接續時，最後一棒拿不到近期對話：任意自訂命令或帶額外旗標的
  `opencode run`（純 CLI 路徑），以及 session 因壓縮不支援而輪替的那一回合。
- 自動合併會把 scope 內的回合記憶（含最新一回合）摺成摘要，合併後的下一回合輔助棒拿不到
  上一回合。
- 向量相似度門檻 0.4 未經真實語料校準；預設部署未啟用 embedding，不受影響。

## [0.22.0] - 2026-10-06

### ⚠️ 升級注意（Breaking）

- **Docker 部署預設不再常駐 `opencode-server`。** Web、Telegram、schedulerd 改為每回合在
  自己的容器內啟動 OpenCode 控制程序，回合結束就回收，閒置時不佔資源。
  `opencode-server` 移到 `server` profile，`WUKONG_AGENT_SERVER_URL` 預設改為空值。
  `install.sh --upgrade` 會保留你的 `.env`，所以升級後請檢查兩件事：
  - 舊版 `.env.example` 的 `WUKONG_AGENT_CMD=opencode run --dangerously-skip-permissions`
    在新版會走純 CLI 路徑：可以執行，但**沒有互動問答**。要使用按需模式請改成：

    ```dotenv
    WUKONG_AGENT_CMD=opencode run
    ```

  - 想維持常駐共用 server（啟動延遲較低），在 `.env` **同時**設定這兩行，缺一不可：

    ```dotenv
    COMPOSE_PROFILES=server
    WUKONG_AGENT_SERVER_URL=http://opencode-server:4096
    ```

  installer 會停止同一 project 已停用的 `opencode-server`。手動更新 Compose 的話，
  profile 停用與 `--remove-orphans` 都不會停止舊容器，要自己執行：

  ```bash
  docker compose --profile server stop opencode-server
  docker compose up -d
  ```

- **入口服務的資源上限調高。** agent 現在在各入口容器內執行，`WUKONG_SVC_CPUS` /
  `_MEM` / `_PIDS` 的預設從 `0.5` / `768m` / `128` 改為 `1.5` / `2g` / `256`。多個入口
  同時執行回合時，資源需求會疊加；主機吃緊時請在 `.env` 調低。
- **session 保留期清理、server 週期性重啟、啟動前 vacuum 只在共用 server 模式運作。**
  按需模式下的 `opencode.db` 可能和你自己的 opencode 共用，所以不會自動清掃；輔助棒
  與 `/new` 的 session 刪除照常執行。詳見 `docs/docker.md`。

### Added

- **按需啟停 OpenCode。** `WUKONG_AGENT_CMD=opencode run` 且未設定
  `WUKONG_AGENT_SERVER_URL` 時，每次執行都在 loopback 的可用埠啟動 OpenCode 控制程序，
  完成、錯誤、逾時或取消後回收。session 存在 OpenCode 資料庫，跨程序與容器升級都能
  續接。自訂命令或帶額外旗標的 `opencode run` 維持原本的純 CLI 路徑。
- **CLI／REPL 支援工具問答。** 顯示選項編號，可輸入編號或選項文字，多選用逗號分隔；
  `/cancel` 或 stdin EOF 取消，`--no-stream` 也能問答。Web 與 Telegram 沿用原本的問答
  介面，排程依 `WUKONG_SCHED_PERMISSION` 處置。

- **opencode session 保留期清理。** `opencode.db` 過去只增不減：Wukong 只在輔助棒跑完、
  session 輪替與 `/new` 時刪除 session，回合失敗留下的與人工探測建立的 session 會永久
  留存。`wukong-schedulerd` 現在每 6 小時刪除超過
  `WUKONG_OPENCODE_SESSION_RETENTION_DAYS`（預設 30；`0`、留空或無法解析的值都是停用）
  天、且沒有任何 scope 指向的 session；第一輪在啟動 6 小時後。仍被 scope 指向的不論多舊都保留；讀不到
  scope 對應、列不出 session、或記憶庫指向的 session 沒有任何一個在 server 上時，
  整輪不刪。只在明確啟用的共用 server 生效。
- `wukong opencode prune [--dry-run]`：手動清理，或先預覽會刪哪些、哪些受保護。
- `wukong opencode vacuum`：共用 server 模式下，`opencode-server` 容器在啟動 server 前自動呼叫，於可回收
  空間達 25% 且磁碟放得下時回收檔案空間。失敗只記警告，不影響啟動。

### Changed

- `docker-compose.memoria.yml` 改把 Memoria CLI 掛到 Web、Telegram、schedulerd 與 CLI
  入口，因為 agent 的 shell 現在在這些容器內執行；`WUKONG_OPENCODE_MEM_MEMORIA` 也套用
  到這些入口。

### Fixed

- **Web 與 Telegram 容器的 `wukong opencode prune` 會讀取保留期設定。** 過去兩份
  Compose 只把 `WUKONG_OPENCODE_SESSION_RETENTION_DAYS` 傳給 schedulerd，在這兩個容器
  手動 prune 時一律用預設 30 天，`.env` 裡的停用或自訂天數都被忽略。
  `scripts/test-docker-runtime.sh` 改為逐服務檢查。
- **`wukong --new` 不再留下舊 session（共用 server 與按需模式）。** 它過去只清除 scope 的對應、不刪 opencode
  那邊的 session；現在會先刪除。刪除失敗時仍清除對應，這一回合照樣從新 context 開始。

### 已知限制

- 清理假設 opencode server 上的 session 都屬於這一套 Wukong，而且只有一份記憶庫在
  用它。把 Wukong 接到你自己也在用的 `opencode serve`，或讓兩份記憶庫（例如主機上的
  `wukong` 與容器內的服務）共用同一個 server 時，請把
  `WUKONG_OPENCODE_SESSION_RETENTION_DAYS` 設為 `0`，否則對方超過保留期的 session
  會被刪除。內建的防護只擋得住「記憶庫與 server 完全對不上」。compose 部署不受影響。
- `wukong --new` 與 `/new` 的刪除在純 CLI 路徑（自訂命令或帶額外旗標的
  `opencode run`）沒有作用，舊 session 仍留在你的 `opencode.db`。
- schedulerd 不保存上次清理的時間：若它每次都在 6 小時內重啟，清理不會執行。
- session 超過 10,000 個時列表會被截斷（日誌標示 `truncated=true`）。此時若某個 scope
  指向的是被截掉的子 session，它的根 session 可能被當成無主而刪除；只有 CLI backend
  留下的對應會指向子 session。
- 這項清理刪不到長壽的 scope session。一個長期使用的聊天 scope 會持續累積歷史，而它
  正是被保護的對象；`opencode.db` 若仍然很大，用 `wukong opencode prune --dry-run`
  看可刪的佔多少。見 `docs/issues/issue-0003/`。
- 按需模式每次執行都要啟動 OpenCode，回合開始前會多一段啟動延遲；在意延遲時改用
  共用 server。
- 共用 server 的一般問題路由沒有改動，本版的問答驗證只涵蓋按需模式；程序回收只在
  Linux 與 Docker 驗證過。見 `docs/issues/issue-0007/verification.md`。

## [0.21.11] - 2026-09-08

### Fixed

- **排程會在每輪掃描前重新讀取預設模型設定。** 過去 scheduler 只在啟動時讀取
  `settings.json`，在介面切換模型後仍持續使用舊模型，可能反覆出現 `Model not found`。
  現在下一輪掃描即套用新模型，不需重啟；清除指定模型也會同步生效。
- 模型設定讀取或解析失敗時，記錄警告並跳過該輪掃描，避免以過期模型領取任務；
  設定修復後會在下一輪自動重試。新增模型切換、清除與損壞設定的迴歸測試。

## [0.21.10] - 2026-09-08

### Fixed

- **上游錯誤不再以成功收場。** opencode 的 `session.error` 事件過去落在
  `map_server_event` 的 fall-through 裡被忽略，隨後的 `session.idle` 讓回合以 `Ok`
  結束——**一個被中止或被上游拒絕的回合，在排程紀錄裡長得跟成功一模一樣**。CLI 的
  `--format json` 事件流同樣把錯誤事件丟掉，非串流路徑則在 exit 0 時丟棄整個 stderr。
  - 缺口的正確描述不是「exit code 判定太寬」，是**錯誤事件根本沒被讀**。這點由實測
    復現：對執行中的 server 開 SSE、送訊息、中途 abort，觀察到 `session.error`
    （`MessageAbortedError`）之後仍會送 `session.idle`。修復前那個回合回報成功。
  - 判定順序改為**先結構化訊號、後文字**。新增 `wukong-gateway::upstream_error` 作為
    唯一的分類真相來源，吃 opencode 具名錯誤的 `name` 與 `data.statusCode`。
    `statusCode` 是 integer 欄位，比對它是型別安全的整數比較，**結構上不可能被模型
    輸出裡的數字誤觸**——上游同型事故的修法因為只有 stderr 純文字可用而被迫用寬鬆
    regex，這裡不必繼承那個妥協。
  - 兩條 backend 都補上：Server 的 SSE `session.error`、CLI 的 `{"type":"error"}`。
    **兩者事件詞彙不同**（CLI 是扁平的 snake_case，不是 SSE 的點號命名），實測確認後
    才實作，沒有從其中一條推定另一條；`error` 物件形狀相同，故共用同一份解析，形狀
    走鐘時兩條會一起紅。
  - 非串流的兩條 `run()` 也補了防護：CLI 檢查 stderr、Server 檢查 assistant message
    的 `info.error`。這兩條目前無生產呼叫端，屬防未來。

### Changed

- **排程與各進入點會開始看到過去看不到的失敗。** 這是上一條的直接後果，也是它的目的：
  模型下架、上游限流、回合被中止，現在都會讓回合回 `Err` 並在排程紀錄記為
  `success: false`，訊息帶分類（`模型已下架` / `上游限流` / `回合被中止` / `上游錯誤`），
  不再與一般 agent 失敗混為一談。**過去這些情況是靜默成功的**，所以升級後失敗數上升
  不代表變得更不穩，而是原本就存在的失敗終於現形。
- **`opencode run` 的 argv 會帶上 `--print-logs --log-level ERROR`。** 沒有這兩個旗標，
  opencode 只把上游錯誤寫進自己的 log，stderr 一個字都沒有。`ERROR` 不可省：預設
  `INFO` 會把每次 bus publish 灌進 stderr（實測健康回合的 stderr 只有 32 bytes）。
  僅在指令確實是 opencode 時才加，以免弄壞 `--agent-cmd "printf fixer"` / `echo`
  的假 agent 測試法。

### Notes

- 純文字退路刻意保持嚴格：**不採裸的 `410` / `429` 數字比對、不認 `404`、不認裸的
  `Gone`**。跑市場分析的排程出現「成交量 429 億美元」完全正常，一句「the opportunity
  is gone」也是——**誤殺一個本來會成功的任務比漏判更糟**。`404` 則是非對話類模型打錯
  端點的正常回應，混進來會讓告警說錯原因。三者都有迴歸測試。
- 背景與跨專案事故紀錄見 `docs/2026-09-08-model-eol-silent-failure-handover.md`，
  設計與驗證紀錄見
  `docs/superpowers/specs/2026-09-08-model-eol-silent-failure-remediation-design.md`。

## [0.21.9] - 2026-08-17

### Added

- **在末棒的 prompt 告訴 agent 有長期記憶 CLI 可用。** Memoria overlay 一直只接在環境層
  ——CLI 在 PATH 上、`MEMORIA_HOME` 與 vector helper 都設好了——但從來沒接到 prompt 層，
  所以 agent 不知道它存在。實測結果是容器的 Memoria store **四天零筆 agent 寫入的記憶**，
  只有 overlay 設起來那天的初始化那一筆。**可用性不等於可發現性。**
  - 對照組就在隔壁：排程能力有一個常駐注入的 `[排程能力]` 區塊，明確告訴 agent 指令怎麼下、
    而且「不要只用文字描述而不執行」。Memoria 少的就是這個。
  - 閘門是 `WUKONG_MEMORIA_HINT`（啟用 overlay 時預設開啟，設 `0` 關閉），刻意用明確開關而
    不是自動偵測：prompt 是在 `wukong-web`／`telegram`／`schedulerd` 裡組的，但 agent 的
    shell 跑在 `opencode-server`，那是唯一被 overlay 接線的容器。探測自己的環境會回答錯的
    問題，而告訴 agent 一個不在它 PATH 上的 CLI 比不說更糟——它會去試、失敗，然後把失敗
    回報給使用者。
  - prompt 內容明講兩套記憶的分工：對話已由 `wukong-memory` 自動保存，**不要再寫一次**。
    `remember` 限於決策與理由、學到的限制、非顯而易見的結論。少了這句 agent 會把對話鏡射
    進去，把真正的決策埋在閒聊底下——另一個以 Memoria 為記憶層的部署實測過同型稀釋，5:1。
  - 只注入末棒，理由同排程：輔助棒是 stateless 的，它寫下的記憶會比產生它的推理活得更久
    而且無法追溯回去。

### Changed

- **Memoria runtime 預設版本 1.28.0 → 1.28.1。** 修的是 1.28.0 的殘留：中文片語（如
  `記憶召回`）即使每個組成都在語料裡仍回 0 筆，而結構相同的英文查詢可以。這是我們回報給
  上游的觀察，1.28.1 讓中文片語與英文同構查詢語意一致。
  - 上一版接好 prompt 層之後這個修正才真的有意義——先前沒有查詢會走到那條路徑。

### Fixed

- Compose 的 `environment` 以 list 形式覆寫是**合併**不是取代，已用 `docker compose config`
  對 `docker-compose.yml` 與 `docker-compose.release.yml` 兩種組合實測確認：新增旗標的那三個
  服務基礎變數全數保留。（沒有這個確認，overlay 會清掉它們的 `WUKONG_MEMORY_DB` 等設定。）
- **`scripts/test-memoria-runtime.sh` 驗的是四個版本前的 Wukong image。** `WUKONG_IMAGE`
  寫死 `v0.21.2`，而這個腳本存在的核心目的就是驗 Memoria runtime 與 Wukong image 之間的
  Node ABI 配對——拿舊 image 去驗，驗到的是沒人會部署的組合，而且**不會有任何症狀**：
  只要 Node 大版本剛好沒動就一直全綠。改成取最近的 release tag。
  - 諷刺的是它上一行的註解正好寫著「不寫死，寫死會過期、測到沒人部署的 image」——那條原則
    只套用到兩個 image 的其中一個。
- `test-memoria-runtime.sh` 在 image 不存在時報 `runtime failed to publish`，讀起來像發佈
  邏輯壞了，實際是「還沒 build」。升級版本號後第一次跑必然遇到。改成先分辨並印出建置指令。
- 同上腳本：Wukong image 改成隨 tag 走之後，第一次執行會在檢查途中 pull，進度訊息混進被
  擷取的輸出，讓版本字串變成 `(vUnable to find image ... 1.28.1)`。改成先拉乾淨再測——
  被污染的擷取同樣可能掩蓋錯誤的版本。

## [0.21.8] - 2026-08-17

### Changed

- **Memoria runtime 預設版本 1.27.0 → 1.28.0。** 1.28.0 修掉了 Memoria 自己的中文查詢
  失效：它的 `TOKEN_SPLIT_PATTERN` 把每個 CJK 字元都當 token 字元，而中文沒有空白，
  所以整句中文會塌成單一 token 再被要求逐字出現。改法是把連續 CJK 切成重疊 n-gram，
  n 由呼叫端的 `minLength` 決定（FTS 要 3，正好對上它的 trigram 索引）。
  - 這是 Memoria 的召回路徑，**與 Wukong 自己的 `wukong-memory` 無關**——那條在
    `[0.21.5]` 已另行修過，兩者是各自獨立的引擎。受益的是容器內 agent 呼叫
    `memoria recall` 時的中文命中率。
  - 只需 `docker compose up -d memoria-runtime`，不必重建 Wukong image。
  - 升級前已先確認會斷的地方：`MEMORIA_VECTOR_RECALL_CMD` 在 compose 裡是寫死的完整
    路徑，1.28.0 若搬動 helper 就會靜默失效（實測仍在原處）；Node 大版本仍是 18，
    `better-sqlite3` 的 ABI 專屬 prebuild 配對成立。
  - `scripts/test-memoria-runtime.sh` 14 項全過，含 `route_mode=hybrid_vector` 的語意
    召回、並行閘門、以及非特權使用者路徑。

### Fixed

- `.env.example` 宣稱 runtime image 約 2.2 GB，實測 1.26 GB。那個數字停留在 1.25.0，
  `[0.21.3]` 的 Dockerfile 修正之後就沒跟上。

## [0.21.7] - 2026-08-17

### Fixed

- **多個服務同時開記憶庫時，schema 遷移會互相踩死。** 容器部署裡 `wukong-web`、
  `wukong-telegram`、`wukong-schedulerd` 由 compose 同時拉起，三者都指向
  `/data/memory.db`。遷移是 check-then-act（`PRAGMA table_info` 看欄位在不在，不在就
  `ALTER`），三者可以同時讀到「不在」然後同時 `ALTER`，後到的拿到
  `duplicate column name`，整個 `Store::open` 失敗。
  - 升級 v0.21.6 到既有部署時實際發生：`wukong-schedulerd` 崩了一次，靠
    `restart: unless-stopped` 才活過來。**沒有重啟政策的進入點會直接停在那裡。**
  - SQLite 沒有 `ADD COLUMN IF NOT EXISTS`，檢查與 `ALTER` 之間也無法在單一語句內
    原子化，所以改成容忍 `duplicate column name`——對手已經把我們要的欄位加好了，
    結果狀態正是我們要的。
  - **不是 `search_text` 專有的問題。** 五個 `ALTER` 全部走同一個 helper：
    `embedding`、`embedding_model`、`consolidated_into`、`dedupe_key` 一直都有這個
    競態（回歸測試三者都重現得出來），只是 `search_text` 剛好是第一個需要在既有
    多服務部署上執行的遷移。
  - FTS 重建那段另外用 `BEGIN IMMEDIATE` 序列化並在取得鎖後重新確認：它是
    `DROP` + `CREATE` 的多語句序列，而 SQLite 只逐語句上寫鎖。回填刻意留在鎖外分批
    做，它以 `search_text IS NULL` 為條件、本身可重入。
  - 回歸測試用三條 OS 執行緒各跑獨立 runtime，斷言「每一個都成功」而不是「至少一個
    成功」——壞掉的行為下也會有贏家。拿掉修正 15 次全紅，修好後 25 次全綠。

## [0.21.6] - 2026-08-17

### Security

- **Telegram bot token 會被寫進日誌。** Telegram 把 token 放在 request path
  （`/bot<token>/sendMessage`），而 `reqwest::Error` 的 Display 與 Debug 都會印出完整
  URL。`TgError::Http` 直接包著 `reqwest::Error`，所以 `wukong-telegram` 的
  `log_send`（12 處）與 `wukong-schedulerd` 的 delivery 警告，**每一次網路層失敗都把
  token 寫進 stderr → `docker logs`**。改成在型別內就地遮蔽：`TgError::Http` 現在存
  已遮蔽的字串，`From<reqwest::Error>` 負責轉換。在型別修而不是在呼叫點修，是因為
  呼叫點會再長出第 13 個。
  - 附帶修好一件事：舊訊息只說「error sending request for url (...)」，真正的原因躺在
    source 鏈裡從來沒被印出來。新的渲染會攤平 source 鏈，所以現在看得到
    `Connection refused (os error 111)` 這類實際原因。
  - **已經寫進日誌的 token 收不回來，必須輪替。**
  - 回歸測試用真的 reqwest 失敗來驗，不是字串 fixture——會不會洩漏取決於 reqwest 當下
    版本怎麼渲染 URL。測試同時斷言「reqwest 仍會在 Display 帶出 URL」這個前提，前提若
    消失就紅燈，而不是靜靜地變成一個什麼都沒驗到的測試。

### Fixed

- **排程結果永遠送不到 Telegram。** `docker-compose.yml` 與 `docker-compose.release.yml`
  只把 `WUKONG_TG_TOKEN` 傳給 `wukong-telegram`，沒傳給 `wukong-schedulerd`。少了它，
  `build_notifier()` 會靜靜停用通知——job 照跑、結果照產生，但永遠送不出去，唯一的訊號
  是一行啟動日誌。CLAUDE.md 記載的「排程結果回送」在容器部署裡因此從未生效。
  - 新增的檢查**解析 YAML** 而不是 grep 字串：整份檔案裡有沒有這個變數，跟它掛在哪個
    service 底下是兩回事，字串比對對這個缺陷完全是盲的。
- **閒置的 keep-alive 讓 opencode 永遠不重啟。** `opencode-idle-restart.sh` 把任何一條
  ESTABLISHED 連線都當成「有工作進行中」，而 `wukong-schedulerd` 對 server 保有長生命
  週期的 HTTP 連線、閒置時也不斷開。實測連續 87 次 `connection_skips`，重啟從未發生，
  記憶體一路累積到貼著 cgroup 上限。
  - 連線訊號不能直接丟掉：一個安靜超過 `QUIET_SECS` 的長工具呼叫期間，session 與
    `opencode.db` 都可能毫無寫入，那時連線是唯一還在說「有人接著」的東西。所以改成
    **有上限的等待**——其餘條件都判定閒置、而連線持續存在達
    `WUKONG_OPENCODE_CONN_GRACE_SECS`（預設 1800s）之後才放行。這個預設刻意大於
    `WUKONG_AGENT_TIMEOUT_SECS`（1200s）：撐過那個時間的回合，gateway 自己也已經放棄了。
  - 連線數改在呼叫 `/session` **之前**取樣。原本靠「把 `sessions_idle` 排到最後」迴避
    探測自己建立連線的干擾，代價是粗訊號擋在精確訊號前面，精確訊號永遠問不到。
  - 新增 `scripts/test-idle-restart-decision.sh`：這個腳本先前只有「字串出現在檔案裡」
    的檢查，而那對本缺陷是盲的。新測試實際把腳本跑起來，用真的 TCP 連線與真的 HTTP
    端點驗證它有沒有送出訊號，並涵蓋「回合進行中不得重啟」這個必須保住的安全閘門。
- **`WUKONG_OPENCODE_CONN_GRACE_SECS` 沒接進 compose，設了不會有任何作用。** compose 沒有
  用 `env_file`，變數必須被 `environment` 明列才會進到容器。同時補上 `.env.example` 與
  `docs/docker.md`，並修正兩處已經過期的描述——閒置判準不再是「三項條件同時成立」。
  - 新增的檢查涵蓋整個類別：`.env.example` 提供的每一個 `WUKONG_*` 變數都必須被某份
    compose 接線（`${VAR}` 代入或 `- VAR` 直通）。目前 34 個全數通過。
- CHANGELOG 有九個版本標題（`0.18.5`–`0.21.2`）沒有對應的連結參照，在 GitHub 上渲染成
  字面方括號文字而不是連結。補齊，並在 `release.sh` 的 preflight 加上比對——標題與參照
  是同一份事實的兩份副本，先前沒有任何東西檢查它們一致。

### Documentation

- 新增 `docs/2026-08-16-runtime-resource-handover.md`（runtime 資源與 provider 事故調查），
  並附上落地驗證追補：更正三處事實（執行映像實為 v0.21.2 而非 v0.21.5、cgroup 上限實為
  3 GiB、「沒有可用升級」的結論不成立），記錄 429 的證據不在該文引用的持久化 log 裡
  （該檔僅有 128 行 `Failed to fetch models.dev`，`429`／`rate limit`／`quota` 皆 0 次）。

## [0.21.5] - 2026-08-14

### Fixed

- **中文查詢從來沒有走到關鍵字索引。** FTS5 的 unicode61 tokenizer 把一整串連續 CJK
  當成**單一 token**，所以只有在查詢字串與文件裡那串中文一字不差相同時才會命中。其餘
  全部落到 `LIKE '%查詢%'` 子字串 fallback。
  - 實測（修正前）：`排程 設定` **0 筆**（FTS 對不上，fallback 又去找含空格的字面字串）；
    `排程設定` 命中但來源是 `cjk_fallback`、`lexical=0`。
  - 更要命的是 fallback 產生的候選 `bm25: None` → `lexical_norm = 0` → **中文查詢的相關性
    排序完全失效**，排的是時間不是相關度。而 `confidence` 由 relevance 算出，所以
    **中文召回一律回報 0.000**——同一語料同樣命中一筆，英文是 1.000。
  - 連帶讓診斷數字失真：記憶健康快照的 `avg_top_relevance` 對純中文使用者恆讀 0.000，
    與「從來沒找到東西」在數字上無法區分，儘管 fallback 每次都撈得到。
  - 修法是在**寫入與查詢兩側**把連續 CJK 展開成重疊 2-gram（`排程設定` → `排程 程設 設定`），
    讓 tokenizer 有邊界可切。只做單側無效——FTS5 比對的是 token 等值，文件那顆大 token
    對不上任何東西。新增 `memories.search_text` 欄位存放展開後的形式，FTS 索引建在它上面，
    以維持 external-content 表與 delete trigger 的一致性。
  - 修正後：`排程 設定` 5 筆、來源 `keyword`、confidence **1.000**，與英文對等。
  - 既有資料庫會自動遷移（回填 `search_text` + 重建 FTS + 換 trigger），5,000 列實測
    **232 ms**。有測試確認遷移不會弄丟資料，且原本存在的中文記憶在升級後變得搜得到。
  - 這類失效**無法用分數偵測**：`confidence` 源自 `relevance`，而 `relevance` 正是壞掉的
    東西。所以新增的測試斷言的是 `source_signals`（誰回答的）與 `lexical > 0`（有沒有被
    排序），而不是命中數——只斷言「有命中」的話，壞掉的行為也會通過。

### Documentation

- 新增 `docs/2026-08-14-memory-recall-verification-handover.md`：CJK 召回缺陷的完整調查、
  尚未拍板的「排程產出寫進使用者 scope」、以及未來若加記憶健康檢查時「連線不可 pool」
  的地雷與判別法。
- `CLAUDE.md` 新增「驗證紀律」兩條：要驗證一句宣稱就去問產物而不是問描述它的檔案
  （註解與 fixture 沒有執行語意，沒有測試會為它們紅燈）；診斷訊號不可與被診斷的機制
  同源（`confidence` 由 `relevance` 算出，而壞的正是 `relevance`）。

## [0.21.4] - 2026-08-14

### Fixed

- **修正 installer 透過 `curl ... | bash` 執行時的 `BASH_SOURCE[0]: unbound variable`。**
  `set -u` 下，stdin 執行沒有可供 self-copy 的來源檔案；installer 現在只在有實際
  腳本路徑時建立私有副本，並以回歸測試覆蓋 pipe 執行方式。

### Changed

- 安裝與 Docker 文件新增可直接複製的既有部署升級指令：
  `curl ... | bash -s -- --mode docker --upgrade`。

## [0.21.3] - 2026-08-13

### Changed

- Memoria runtime image 從 **2.15 GB 降到 1.26 GB**（-41%），並跟進 Memoria **1.27.0**。
  - 兩個缺陷都出在 layer 的語意：layer 記錄的是它結束當下的檔案狀態，所以**後面的
    `rm` 不會讓 image 變小**（被刪的位元組留在前面的 layer），而**後面的 `chmod -R`
    更糟**——改動每個檔案的 metadata 會把整棵樹複製進新 layer。`docker history` 實測：
    刪除層 6.78 kB（一個位元組都沒回收，而它的註解宣稱省了 ~200 MB），chmod 層 899 MB，
    是它上面那個 889 MB 安裝層的完整複本。
  - 那句「~200 MB off the image」是隨 v0.21.0 出貨的假註解——**它宣稱了一件從未發生
    的事，而且沒有任何測試會為此紅燈，因為斷言的對象是一段散文**。要驗證這類敘述只能
    去問產物（`docker history`），不能問文件。
  - 所有寫入 `/opt/memoria` 的步驟折進單一 `RUN`，刪除與 chmod 因此真正生效。代價是
    build cache 粒度變粗，但這個 image 只在 `MEMORIA_VERSION` 變動時重建。
  - `scripts/test-memoria-runtime.sh` 的預設 image tag 改為從 overlay 推導，不再寫死。
    寫死的 tag 會在版本一變就過期，而測試會轉去驗證一個沒有人部署的 image。
  - 順帶記錄實測的體積分佈，供未來壓縮參考：`onnxruntime-node` 513 MB、
    `onnxruntime-web` 130 MB（瀏覽器 WASM build，Node 下永不載入，但是
    `@huggingface/transformers` 的 `dependencies` 硬相依）、transformers 146 MB
    （含模型快取 130 MB）、`better-sqlite3` 僅 12 MB。

### Fixed

- **installer 會在執行中被自己的新版覆寫，導致 bash 解析錯位。** `scripts/install.sh`
  一直都在 `DOCKER_RELEASE_OWNED` 裡，而 bash 是按位元組偏移量惰性讀取腳本的——檔案在
  執行途中被換掉後，之後每次讀取都落在新檔案的舊偏移量上，bash 就會執行到那裡的任意片段。
  - v0.20.0 到 v0.21.0 的 `install.sh` 三版位元組完全相同（30068 bytes），偏移量不變，
    所以這個問題藏了三個版本沒有發作。v0.21.1（30965）與 v0.21.2（33159）改變了長度，
    升級 v0.21.1 → v0.21.2 時實際冒出 `line 603: gv[2]: command not found`——那是
    heredoc 裡 `sys.argv[2]` 的碎片。
  - 那一次的損害只是最後一行完成訊息被吃掉，但**落點完全取決於兩版之間的長度差**。
    新增的回歸測試就示範了更糟的情形：在測試條件下同樣的機制造成
    `syntax error near unexpected token ')'`，installer 直接失敗退出。
  - 修法是從私有副本重新執行（`exec bash "$copy"`），磁碟上的檔案之後怎麼變都不影響
    正在跑的行程。腳本本身沒有使用 `$0` 或 `BASH_SOURCE`，所以副本完全等價。
    把整個腳本包進 `main()` 不足以解決——`main "$@"` 回來之後 bash 仍會嘗試讀下一個
    指令，一樣落在錯位的偏移量上。
  - 回歸測試（`test-installer-upgrade.sh docker-self-replace`）有兩個容易做錯的地方，
    做錯就什麼也測不到：padding 必須插在檔案**開頭**（只有讀取位置**之前**的變動才會
    讓後面整體位移，附加在檔尾沒有效果），而且必須執行**部署目錄自己那份** installer
    （測試原本跑的是 repo 的副本，兩個路徑不同，永遠不會相撞）。

## [0.21.2] - 2026-08-13

### Fixed

- **既有部署無法升級到 v0.21.1。** installer 對 release bundle 的內容驗證是**完全相等**
  比對，所以任何在 bundle 增減檔案的版本，都會讓所有更早的部署在驗證階段中止——而能夠
  接受新 bundle 的 installer，只能從那個被拒絕的 bundle 裡送達。v0.21.0 加了五個檔案，
  第一次觸發了這個死結。
  - Docker bundle 的驗證改為「必要檔案至少存在」而非「完全相等」。保護解壓的檢查完全
    未變：絕對路徑、`..`、symlink／hardlink、非一般檔案一律拒絕；owned 清單裡的每個
    檔案仍必須存在，缺一就在拉映像檔前中止。
  - 放寬對完整性沒有損失：`verify_sha256sums_entry` 在此之前已把整個歸檔逐位元組比對過
    release 的 `SHA256SUMS`，所以「非預期」的成員只可能是我們自己發布的檔案。
  - 單一 binary 的 tarball 仍維持完全相等比對——那裡「一個歸檔、一個預期檔案」是對的語意。
  - 新增兩項測試：帶有未知額外檔案的 bundle **必須**能安裝（模擬未來版本），缺少 owned
    檔案的 bundle **必須**中止。前者在改動前會紅燈，已驗證。

> ⚠️ **v0.21.1 之前的部署需要一次性手動步驟。** 修正本身也只能透過 bundle 送達，所以
> 舊 installer 仍會拒絕它。請先從 bundle 取出新的 installer 再升級：
>
> ```bash
> curl -fsSL -o /tmp/b.tar.gz \
>   https://github.com/raybird/Wukong/releases/download/v0.21.2/wukong-docker-v0.21.2.tar.gz
> tar -xzf /tmp/b.tar.gz -C /tmp wukong-docker/scripts/install.sh
> cp /tmp/wukong-docker/scripts/install.sh scripts/install.sh
> bash scripts/install.sh --upgrade --version v0.21.2
> ```
>
> 這是最後一次需要這麼做；之後往 bundle 加檔案不會再破壞升級路徑。

## [0.21.1] - 2026-08-13

### Fixed

- **v0.21.0 無法透過 `install.sh` 安裝或升級。** 該版把 Memoria overlay 的五個檔案加進
  了 release bundle，卻沒有同步 `install.sh` 的清單。
  - `safe_list_archive` 是**完全相等**比對，不是「至少包含」。v0.21.0 的允許清單有六項、
    bundle 內有十一個檔案，所以 `install.sh` 會拒絕它自己的 bundle，以
    `unsafe or unexpected archive contents` 中止——發生在拉映像檔之前，**與有沒有啟用
    overlay 無關，所有使用者都受影響**。
  - 就算通過驗證也還有第二層問題：複製迴圈只走 `DOCKER_RELEASE_OWNED`，overlay 檔案不會
    落到磁碟上；而一起安裝的 `.env.example` 會叫使用者設
    `COMPOSE_FILE=docker-compose.yml:docker-compose.memoria.yml`，那會讓**每一個**
    compose 指令都失敗。
  - overlay 的五個檔案已納入 `DOCKER_RELEASE_OWNED`（因此也一併受既有的備份／回滾保護），
    `validate_archive_entries` 改為由該清單推導，兩層問題一次解決。
  - `test-installer-upgrade.sh` 的 fixture 補上這些檔案。先前的 fixture 只造六個檔案，
    形狀與真實 bundle 不同，所以測試全綠卻放行了一個裝不起來的版本——這正是 v0.21.0
    逃掉的原因。
  - `test-docker-runtime.sh` 原本用字面字串比對 `DOCKER_RELEASE_OWNED` 的單行寫法，
    改為逐項檢查成員。字面比對讓排版變更看起來像契約破壞，更糟的是清單一長它就不再
    斷言任何事——v0.21.0 加了五個檔案，這道檢查既沒察覺、也不需要跟著改。
  - `test-release-workflow.sh` 新增守門：release.yml 放進 bundle 的每個檔案，都必須
    要嘛被 `install.sh` 安裝、要嘛在測試中明列為「刻意不安裝」。這與 v0.20.0 是同一類
    錯誤——檔案從一份策展清單中安靜消失——只是發生在流程的下一段。原本的
    `test-release-image.sh context` 只驗 `Dockerfile.release` 的 COPY 來源，涵蓋不到
    installer 這份清單。

## [0.21.0] - 2026-08-13

### Added

- 發布流程新增兩道能真正擋下 v0.20.0 那類問題的檢查。原本的斷言都只是靜態文字比對，
  而且比對的是開發用 `Dockerfile`，所以測試全綠卻放行了一個功能完全失效的版本。
  - `test-release-image.sh context`（已納入預設 `all`，發版 preflight 會跑）：解析
    `Dockerfile.release` 的每一個 `COPY` 來源，逐一確認該路徑在 repo 內存在、且
    `release.yml` 確實把它複製進 `release-context/`。發布用的 build context 是逐檔
    組出來的，漏列的檔案不會讓 build 失敗，只會安靜地從映像檔消失。
  - `test-release-image.sh smoke` 改為檢查映像檔的實際內容：entrypoint 與 idle-restart
    supervisor 以絕對路徑確認存在且可執行，四支 binary 加 `opencode`、`agent-reach` 以
    `command -v` 確認可在 PATH 上解析（涵蓋符號連結與 pipx 安裝位置），並確認 tzdata
    已安裝。全部收斂成單一容器啟動，耗時約 0.2 秒。原本逐支跑 `--help` 要數分鐘，卻
    證明不了比「能被解析」更多的事——v0.20.0 壞的是檔案不存在，不是 binary 有問題。
    `release.yml` 會在**貼上任何公開 tag 之前**對剛建好的映像執行它，因此壞掉的映像
    不會取得公開 tag；另有斷言鎖住這個先後順序。

- 選用的 Memoria 記憶層：容器內的 agent 可以擁有跟 host 一樣的 `memoria` CLI（含語意召回）。
  預設不啟用，在 `.env` 設 `COMPOSE_FILE=docker-compose.yml:docker-compose.memoria.yml` 開啟。
  - 走 runtime volume 而非併進 Wukong image，兩者的發版節奏因此解耦——升級只要改
    `.env` 的 `WUKONG_MEMORIA_VERSION`，不必重建 Wukong image。
  - 純加法：資料 volume 的權限交接由 publisher 容器（本來就是 root）處理，而不是改
    Wukong 的 entrypoint，所以現有已發布的 image 直接就能用，不需要重建或升級。
  - 必須是 CLI 而不是 sidecar：Memoria 的 HTTP API 沒有 `brief` 的端點，而那是
    host workflow 每次開場要讀的東西。（`feedback` 有——`POST /v1/recall/:id/outcome`，
    只是 CLI 與 HTTP 命名不同。）
  - 容器記憶存在獨立的 `memoria-data` volume，與 host 的 `~/.memoria` 無關。
  - `memoria-vector-sync` 把 Memoria `OPERATIONS.md` 的三步 ingest 包成一個指令。少了它
    向量表是空的，而 `--mode vector` 仍會回傳字面召回的結果、看起來像正常運作。
  - `memoria` 包了一層 flock 並行閘門（`WUKONG_MEMORIA_VECTOR_MAX_CONCURRENCY`，預設 1）。
    Memoria 上游沒有並行上限（issue-8），每個 helper 峰值 450–624 MB，兩三個同時進來就
    足以打爆 agent 容器。被擋下的那次會退回字面召回並在 stderr 明講，不靜默降級。
  - `scripts/test-memoria-runtime.sh`：把 runtime 倒進真的 volume、掛進真的 Wukong image，
    跑 agent 真正會下的指令。守的是 ABI 配對——`better-sqlite3` 用 ABI 專屬 prebuild，
    build 期不會察覺不合，只在 agent shell 裡炸 `NODE_MODULE_VERSION`。
  - 上面那支要 build 2.2 GB 的 image，太重、不適合每次發版跑，所以
    `test-release-image.sh smoke` 另外加了一條零成本的斷言：發布映像檔的 node 主版號
    必須等於 `docker-compose.memoria.yml` 的 `WUKONG_MEMORIA_NODE_MAJOR` 預設值。
    base image 換 Debian 版本（node 18 → 20）就是靠這條擋下來，否則所有啟用 overlay
    的部署會靜默壞掉。

### Changed

- 修掉記憶層與 Web 層的效能瓶頸。以 20,000 筆記憶（含 embedding）實測：寫入
  26.6 秒 → 8.8 秒，帶 scope 的 hybrid recall 單次 554 ms → 96 ms。
  - `memories` 表除了 `dedupe_key` 之外沒有任何索引，`recent_candidates`、
    `embedded_candidates`、`list_records`、`rows_missing_embedding` 全都在做全表掃描
    加 temp B-tree 排序。補上 `created_at`、`(scope, created_at, id)` 兩個索引，以及
    `embedding IS NOT NULL` / `IS NULL` 兩個 partial index。後者尤其重要：backfill
    每批 32 筆，之前每次都要重新掃過愈來愈長的已嵌入前綴。
  - scope 過濾從「撈完再濾」改成下推到 SQL。之前 fetch limit 會被其他 scope 的資料
    吃掉——共用 DB 上每個 Telegram 對話各佔一個 scope，這個浪費會隨使用者數放大。
  - 向量召回不再把每一列的 embedding BLOB 解成 `Vec<f32>`。新增
    `cosine_similarity_blob` 直接在 bytes 上算，省下每列一次配置。
  - `list_records` 之前為了判斷 `has_embedding` 把整個 BLOB 撈回來；`snapshot` 為了
    算 prune 數量把所有 id 撈回來再取 `len()`。改為 SQL 層的 `IS NOT NULL` 與 `COUNT(*)`。
  - 兩個 SQLite store 在 WAL 下改用 `synchronous=NORMAL`，不再每次 commit 都 fsync；
    `wukong-chat-history` 先前完全沒設定 WAL 與 busy_timeout。
  - Web 每個 chat API 請求（含 SSE 迴圈與 turn 執行緒）都會 `ChatHistoryStore::open`
    一次，等於重建連線池並重跑整份 schema DDL。改為在 `AppState` 持有共用 store。

## [0.20.1] - 2026-08-08

修正 v0.20.0 的封裝疏漏：**該版的 opencode 閒置自動重啟完全不會運作。**

### Fixed

- **`opencode-idle-restart.sh` 沒有被打包進 v0.20.0 的映像檔。** 發布用的映像是以
  `Dockerfile.release` 搭配 `release.yml` 裡逐檔複製的 build context 建置的，而
  v0.20.0 只更新了開發用的 `Dockerfile`；`.dockerignore` 的 `scripts/*.sh` 也一併把它
  擋掉了。三處都沒有列到這個檔案，於是它安靜地從映像檔消失——**build 不會失敗、容器
  照常啟動、opencode 照常服務，只有自動重啟從未發生**。已補齊 `Dockerfile.release`
  的 `COPY`、`release.yml` 的 context 複製與 `.dockerignore` 的重新納入。
- entrypoint 在找不到 supervisor 時改為明確警告。先前是以背景工作啟動，缺檔的錯誤
  被 `&` 吞掉，沒有任何可見症狀。
- `Dockerfile.release` 補上 `tzdata`（先前只有開發用 `Dockerfile` 有）。v0.20.0 的
  映像剛好由相依套件間接帶進 tzdata 才沒出事，但那不是能依賴的行為。
- `test-docker-runtime.sh` 改為對 `Dockerfile`、`Dockerfile.release` 與
  `release.yml` 的 context 複製三處同時斷言。原本的斷言只檢查開發用 `Dockerfile`，
  所以測試全綠卻放行了一個功能完全失效的版本。

## [0.20.0] - 2026-08-08

> ⚠️ 本版的 opencode 閒置自動重啟因封裝疏漏而不會運作，請直接使用 v0.20.1。
> 其餘變更（cgroup 上限、healthcheck、`stop_signal`）在本版均正常。

`opencode-server` 長期維持 14-25% idle CPU。本版以同版本 opencode 的對照實驗查出
那不是 Bun 常駐 runtime 的固有成本——同版本、同量級 DB 的全新實例只有約 1%——而是
常駐程序內隨回合累積且從不釋放的狀態。CLI 模式沒有這個現象，不是因為它比較有效率，
而是 `opencode run` 每回合退出，累積在結構上不可能發生；差異在程序生命週期。本版為
server 模式補回那個 CLI 免費獲得的週期性重置，同時保留暖啟動的低延遲優勢，並為所有
容器補上先前完全缺席的 cgroup 硬上限。調查見
`docs/2026-08-08-system-freeze-opencode-resource-handover.md`，規劃見
`docs/superpowers/specs/2026-08-08-opencode-server-residency-remediation-design.md`。

### ⚠️ 升級注意

- **所有容器都加上了 cgroup 硬上限。** 先前四個 service 全是無限制狀態，任一 agent
  回合或工具都能用盡整台主機的 CPU、記憶體與 PID。預設值：`opencode-server` 與
  `cli` profile 為 `cpus 1.5` / `mem_limit 2g` / `pids_limit 256`，其餘 service 為
  `0.5` / `768m` / `128`。要調整請改 `.env` 的 `WUKONG_OPENCODE_*` 與
  `WUKONG_SVC_*`，**不要直接編輯 `docker-compose.yml`**——它由 release bundle 擁有、
  升級時會被覆寫，手改會無聲消失。另外請注意 `mem_limit` 引入了一種原本不存在的
  失敗模式：容器可能被 OOM kill 再由 `restart` 拉起，進行中的回合會遺失。

### Changed

- **`opencode-server` 改用 `SIGINT` 關閉。** opencode 只註冊 SIGINT 處理常式、沒有攔
  SIGTERM，而核心會丟棄送給 PID 1 的預設動作訊號——所以先前每次 `docker stop` 或
  `docker compose restart` 的 SIGTERM 都被忽略，空等 10 秒寬限期後才被 Docker 從外部
  SIGKILL，SQLite WAL 沒有乾淨 checkpoint 的機會。改設 `stop_signal: SIGINT` 後約
  0.1 秒乾淨退出。
- `opencode-server` 的 healthcheck 從每 2 秒改為每 30 秒，啟動期則以
  `start_interval: 2s` 維持快探。2 秒間隔每天在容器 cgroup 內 fork 約 43,200 次
  shell+curl，那些 CPU 會計入 `docker stats` 而被誤讀成 opencode 自身的閒置負載。
  改用 `start_interval` 是因為 web／telegram／schedulerd 都以 `depends_on` 等待
  server 健康，單純放寬 `interval` 會讓每次啟動多等最多 30 秒。需 Docker Engine 25.0+。

### Added

- **`opencode-server` 會在離峰時段閒置時自行重啟。** `opencode serve` 常駐不死，每回合
  的殘留（heap、快取、DB handle）全部留存，idle CPU 隨累積工作量上升；CLI 模式沒有這個
  問題，因為 `opencode run` 每回合退出、等於免費獲得重置。新增的 supervisor 在
  `WUKONG_OPENCODE_RESTART_WINDOW`（預設 `03:00-05:00`）內、且三項條件同時成立時讓
  server 自行退出並由 `restart` 拉起：無近期 session 更新、對外埠無 `ESTABLISHED`
  連線、`opencode.db` 已停止寫入。窗口內始終不閒置就跳過等隔天，**不會強制中斷進行中
  的回合**。設為空字串可完全停用。
  窗口是容器本地時間，compose 預設 `TZ=Asia/Taipei`（映像檔因此加裝 `tzdata`；
  缺它時 `TZ` 會靜默退回 UTC）。不在 +08:00 的部署請在 `.env` 覆寫 `TZ`。
- `scripts/collect-opencode-baseline.sh`：蒐集 `opencode-server` 的常駐基線樣本。
  CPU、RSS、thread 與 cgroup 數值全部由 host 端讀 `/proc` 與 cgroup 檔案取得，
  不需要 `docker exec`；並且先靜置量完 CPU 才做 SQLite 等侵入式查詢，避免診斷
  指令自己的 CPU 被計進容器 cgroup 而誤讀為 opencode 的閒置負載。輸出為可直接
  `diff` 的 `key: value` 純文字，同時涵蓋 `memory.events` 與 CPU throttling 欄位。

### Docs

- 新增整機凍結與 opencode 資源調查交接文件
  `docs/2026-08-08-system-freeze-opencode-resource-handover.md`，並以 2026-08-08
  的對照實驗追記修正其主要假設：`opencode serve` 的 14-25% idle CPU 不是 Bun 常駐
  runtime 的固有成本（同版本全新實例僅約 1%），而是隨回合累積且從不釋放的狀態。
  CLI 模式沒有同樣現象，因為 `opencode run` 每回合退出，累積在結構上不可能發生。
  修復規劃見
  `docs/superpowers/specs/2026-08-08-opencode-server-residency-remediation-design.md`。

## [0.19.0] - 2026-08-06

排程任務會停在沒人回答的權限詢問上，直到 20 分鐘 agent timeout 才失敗。本版修掉
造成這個結果的四個環節，並讓容器內的 opencode 設定能隨映像檔升級更新。事故分析見
`docs/2026-08-06-docker-runtime-handover.md`，修復規劃見
`docs/superpowers/specs/2026-08-06-opencode-permission-hang-remediation-design.md`。

### ⚠️ 升級注意（Breaking）

- **容器內的 `opencode.json` 改由 Wukong 管理，每次啟動覆寫。** 自訂設定請改寫在
  同目錄的 `user.json`（opencode 會深度合併兩者，`user.json` 的鍵勝出）。升級時若
  偵測到舊版 seed 出來的設定檔，會自動備份成 `opencode.json.pre-baseline.bak` 並把
  內容複製到 `user.json`，手改過的規則不會消失；想回到純預設就刪掉 `user.json`
  再重啟。這是為了讓新版預設能真的送達既有部署——舊的 seed-if-missing 邏輯導致
  v0.18.7 的 CPU 護欄從未套用到執行中的主機。
- **無人值守排程預設拒絕權限詢問。** 先前是既不允許也不拒絕（等到逾時）。若你的
  排程工作需要存取 `/tmp` 以外的外部目錄，請在 `user.json` 的
  `permission.external_directory` 逐項放行；或在信任 container 隔離的前提下設
  `WUKONG_SCHED_PERMISSION=allow`。

### Added

- 排程新增權限處置策略（`WUKONG_SCHED_PERMISSION`，預設 `reject`）。無人值守回合
  收到權限詢問時當場處置，結果寫入該次 run 訊息的 `[無人值守權限]` 區塊與 log；
  回覆失敗會重試 3 次後中止回合，而不是繼續等到 agent timeout。
- 容器內 opencode 設定改為 baseline（`opencode.json`，隨映像檔升級）+ 使用者層
  （`user.json`，由 `OPENCODE_CONFIG` 指向）兩層。
- 發版映像檔的 opencode 版本改由 CI 在發版當下解析成 npm 最新版並重新釘版（版本、
  integrity、lockfile 同步改寫）。需要卡版時設 repository variable
  `OPENCODE_VERSION_PIN`。

### Fixed

- Web Console 無法回覆 opencode 的權限詢問：帶 `permission-` 前綴的 request id 被
  當成一般 question id 送到 `/api/session/{id}/question/{id}/reply`，正確端點是
  `/permission/{id}/reply`，因此按下允許或拒絕都不會送達，該回合仍會等到逾時。
  端點分派邏輯上收到 `wukong-gateway`，Web、Telegram、CLI 共用同一條路徑。
- CLI 收到權限詢問時完全不顯示，畫面只會停住；改為顯示詢問內容並提示需改用
  Web Console 或 Telegram 回覆。
- 容器內 seed 的 `opencode.json` 補上 `external_directory` 放行 `/tmp`。該項 opencode
  預設為 `ask`，而 compose 走的是 `opencode serve`——`serve` 沒有
  `--dangerously-skip-permissions`，設定檔是 Web／Telegram／Scheduler 唯一的權限控制。
- 串流逾時與中斷的錯誤訊息附上卡住的原因（事件數、最後事件型別與距今秒數、出現過
  的待決 request id）。先前不論卡在哪裡都只回報 `before session became idle`，
  讀起來像模型逾時。

### Changed

- `wukong-scheduler` 的 `ExecutionContext` 新增 `permission_policy` 欄位，泛型參數
  多了 `QuestionResponder` bound（repo 內的使用端已同步；外部使用者需一併調整）。

## [0.18.7] - 2026-08-05

### Fixed

- session compact 失敗後會消耗本次 compaction 額度，下次重試間隔一個完整的
  `WUKONG_SESSION_COMPACT_EVERY_TURNS`。先前失敗不會重置 turn count，導致
  summarize 一旦持續失敗就會在**每一個**後續回合重試，而每次重試都是一次完整
  session 的 LLM 摘要呼叫，長對話下會讓 agent 端 CPU 居高不下。session 本身仍
  保留，暫時性錯誤不影響對話連續性。

### Changed

- 容器內 seed 的 `opencode.json` 新增長對話 CPU 護欄：關閉 opencode 的 workspace
  git snapshot（`snapshot: false`）、限制工具輸出大小（`tool_output`）、開啟
  opencode 自身的 context 修剪（`compaction`），並讓檔案監看略過建置產物
  （`watcher.ignore`）。opencode 會把每次串流更新以「完整快照」寫入 durable
  event log，回覆越長寫入放大越嚴重；這些設定用來壓低該放大效應的基數。

### 升級注意

- seed 只在 `opencode.json` 不存在時寫入。既有部署的 `opencode-config` volume
  已有該檔，需自行合併設定後重啟 `opencode-server`：

  ```bash
  docker exec wukong-opencode-server python3 - /home/wukong/.config/opencode/opencode.json <<'PY'
  import json,sys,os
  p=sys.argv[1]; c=json.load(open(p))
  c["snapshot"]=False
  c["compaction"]={"auto":True,"prune":True,"tail_turns":8}
  c["tool_output"]={"max_lines":500,"max_bytes":65536}
  c["watcher"]={"ignore":["**/node_modules/**","**/target/**","**/.git/**","**/dist/**","**/build/**"]}
  tmp=p+".tmp"; json.dump(c,open(tmp,"w"),indent=2,ensure_ascii=False); os.replace(tmp,p)
  PY
  docker compose restart opencode-server
  ```

- 關閉 `snapshot` 會同時停用 opencode 自身的 revert/undo；workspace 本身的 git
  歷史不受影響。

## [0.18.6] - 2026-08-04

### Added

- OpenCode server backend 現在使用原生 `POST /session/{id}/summarize` 與
  `DELETE /session/{id}`，並以 bounded message reads 取代無上限的 session history 讀取。
- 每 scope 新增持久 session lifecycle state、turn count、lease 與 memory session provenance；
  server-side planner、summarizer 與 helper session 會在完成後清理。
- schedulerd 新增 all-scope automatic memory maintenance，只會 consolidation event/note
  來源，不會自動刪除未折疊的低價值記憶。

### Changed

- 成功回合達到 `WUKONG_SESSION_COMPACT_EVERY_TURNS` 後，會在下一個 final turn 前嘗試
  compact；summarize 不支援時才建立 replacement session，暫時性錯誤保留原 session。

### 升級注意

- 新版預設會啟用 session compact 與 scheduler memory maintenance。如需保留舊行為，可在
  `.env` 加入：

  ```env
  WUKONG_SESSION_COMPACT_EVERY_TURNS=0
  WUKONG_MEMORY_AUTO_MAINTENANCE=0
  ```

## [0.18.5] - 2026-07-20

### Fixed

- OpenCode server 事件串流不再套用 20 分鐘的 reqwest 全域 timeout；長回合不會
  再於串流中途被切斷並回報難以診斷的「error decoding response body」。回合時限
  改由既有的 stream deadline 把關，逾時會回報明確訊息。
- 事件串流中斷後會主動呼叫 `POST /session/{id}/abort`，停止 server 端仍在執行
  的 prompt；避免殭屍 prompt 佔住 session 造成後續每一回合都逾時、必須重啟
  `opencode-server` 才能恢復。
- OpenCode server 的 HTTP 錯誤訊息現在會附上完整原因鏈（逾時、連線被 reset
  等），方便直接定位失敗原因。
- SSE 事件改以位元組緩衝、整行解碼，修正中文等多位元組字元跨 chunk 邊界時變成
  亂碼的問題。

## [0.18.4] - 2026-07-17

### Added

- Telegram 現在可將 `document` 與 `photo` 作為 OpenCode file part 傳入，並在同一
  session 內繼續追問；回覆先前的檔案訊息可重新帶入附件，上傳新檔並回覆舊檔可
  直接比較兩份內容。
- OpenCode 產出的檔案會從每回合專屬 artifact 目錄透過 Telegram `sendDocument`
  回傳；原始上傳、可操作工作副本與回傳成品分開保存。
- OpenCode server 的 `permission.asked` 事件會在 Telegram 顯示「允許一次」、
  「本次工作階段總是允許」與「拒絕」按鈕。

### Changed

- Docker 共用 workspace 時預設用 `file:///workspace/...` 傳送附件；沒有共享
  filesystem 的遠端 OpenCode server 可設定
  `WUKONG_AGENT_SERVER_FILE_MODE=inline`，以 Base64 data URL 傳送單檔不超過
  10 MiB 的附件。
- Telegram 上傳檔案限制為單檔 25 MiB、每則最多 5 份，並在傳給 OpenCode 前驗證
  canonical path、拒絕 symlink 及工作區外路徑。

### 升級注意

- Compose 部署不需額外操作，預設使用共享 `/workspace`。若
  `WUKONG_AGENT_SERVER_URL` 指向沒有掛載相同 workspace 的遠端服務，請在 `.env`
  設定 `WUKONG_AGENT_SERVER_FILE_MODE=inline`；否則只有附件請求會被拒絕，既有
  純文字對話不受影響。

## [0.18.3] - 2026-07-16

### Changed

- Telegram 私人聊天的 reasoning 與 tool use 改用原生 `sendMessageDraft`，以相同 draft
  漸進更新單一暫時區塊；問題、答案或錯誤送出時結束暫時進度。
- 群組或不支援 message draft 的環境會自動退回單一狀態訊息，並在問題或回合結束時清除。

## [0.18.2] - 2026-07-13

### Fixed

- Docker installer 在升級與 rollback 時會沿用既有 Compose project，從 release metadata 或現有 container labels 判斷 ownership，避免切換到空白 volumes 或因固定 container name 衝突而失敗。
- Docker upgrade 使用 staged release Compose 設定 pull images，並修復舊部署殘留 `build:` 設定時誤走 source build 或 pull failure 的問題。
- 同版本 `--upgrade` 會直接 no-op；release bundle 的 compatibility metadata 納入嚴格 archive allowlist。
- Stable release manifest 直接由 stable tag 產生，不再依賴 RC promotion metadata。
- Stable release 只對版本與 commit image tags 執行 immutable guard；`latest` 會更新到新 stable digest，避免 patch release 因既有 `latest` 而失敗。

### Changed

- Installer Phase 4：release manifest 現在包含 reviewed data-compatibility declaration，Binary rollback 已加入 release contract。
- Installer Phase 3：Docker 升級改為驗證 release manifest、全域 `SHA256SUMS` 與 GHCR digest 的 pull-only transaction，不再本機 build 或移除 volumes；只更新 release 擁有的部署檔。
- Binary 升級改為 staged、可重複執行且保留已選元件、設定與 workspace；`~/.wukong/install.json` 以 `0600` 原子寫入安裝 metadata，Linux 可用 `--with-schedulerd` 明確管理 Scheduler service。

## [0.18.0] - 2026-07-12

### Added

- 新增 `scripts/release.sh` 作為唯一維護者 release gate：驗證候選 commit、建立 annotated tag、監看 workflow，並驗證 GitHub Release channel 與 assets。
- Release workflow 在建置前驗證 annotated RC/stable tag 與 locked Cargo dependency graph。
- 新增 deterministic `release-manifest.json` 與 aggregate `SHA256SUMS` generator，供後續 GHCR 與 installer migration 使用。
- RC 與 stable 發佈會由 CI 建置的 musl binaries 產生 immutable `linux/amd64` GHCR image；product 與 commit tags 若已指向不同 digest 會拒絕覆寫。
- Stable tag 直接建置並發布 image、binaries 與 release assets，同時更新 GHCR `latest` tag。
- Docker release bundle 改為 pull-only Compose、`.env.example`、license、installer 與 release manifest 的最小內容，所有公開 release assets 由全域 `SHA256SUMS` 覆蓋。

## [0.17.1] - 2026-07-08

> 修復版：解決 v0.17.0 的 Web Console fail-closed 守門在 Docker Compose 預設下
> 導致升級後容器不斷重啟、`localhost:8787` 無法連線的問題。

### Fixed

- **docker**：修復 v0.17.0 的 Web Console fail-closed 守門在 Compose 預設下造成
  容器不斷重啟、`localhost:8787` 無法連線的問題。安全邊界改由 host 端 port
  mapping 控制：`docker-compose.yml` 預設只把 `wukong-web` 綁到 `127.0.0.1`
  （本機可達、不對區網開放），容器內固定綁 `0.0.0.0:8787` 並預設
  `WUKONG_WEB_ALLOW_INSECURE=1`。沿用舊 `.env`（無 token）升級後即可直接使用。
- **docker**：修復 `WUKONG_WEB_PORT` 覆寫時 host 埠與容器埠對不上的問題；此值
  現在只改 host 端映射埠，容器內固定聽 `8787`，healthcheck 同步固定為容器 `8787`。

### Changed

- **web**：不安全綁定（對外 + 空 token）由「`exit(1)` 崩潰」改為 fail-visible
  降級模式：照常綁定並對所有請求（含 `/healthz`）回 `503` 與修正說明頁，
  healthcheck 標記 unhealthy。避免 `restart: unless-stopped` 下的隱形重啟迴圈，
  使用者可直接在瀏覽器看到原因與解法。正確設定時行為不變。
- 新增 `WUKONG_WEB_BIND`（host 端綁定位址，預設 `127.0.0.1`）。要對區網開放請設
  `WUKONG_WEB_BIND=0.0.0.0` 並搭配 `WUKONG_WEB_TOKEN=<secret>`。

## [0.17.0] - 2026-07-07

> 本版收束 2026-07-07 的專案健康度改進批次（Phases 1–7 累積於 v0.16.35–38），
> 並含一項使用者可感知的相容性變更（移除 Intel Mac 預建二進位），故進 minor。

### ⚠️ 升級注意（Breaking）

- **Web Console 不安全綁定啟動即拒絕**：`wukong-web` 綁定非 loopback 位址
  （Docker 部署常見的 `0.0.0.0`）且 `WUKONG_WEB_TOKEN` 為空時會拒絕啟動；搭配
  `restart: unless-stopped` 會表現為容器不斷重啟、`localhost:8787` 無法連線。
  - **影響對象**：沿用舊 `.env`（未設 token）升級 Docker 部署者，以及照舊版快速
    開始操作的新安裝。
  - **解法（擇一）**：於 `.env` 設 `WUKONG_WEB_TOKEN=<secret>`（建議），或設
    `WUKONG_WEB_ALLOW_INSECURE=1`（僅限可信內網），再 `docker compose up -d`。
  - **診斷**：`docker compose logs wukong-web` 可見拒絕啟動的原因。
  - 註：下一版起 `docker-compose.yml` 已改為預設僅綁 `127.0.0.1`、開箱即用，
    無需上述設定即可存取（見 Unreleased）。

### Changed

- Release workflow 改為「並行建置 → 單一 `publish` job 統一上傳」，消除多個 matrix
  job 並行寫入同一 GitHub Release 造成的資產上傳競態。
- **（相容性）停止發佈 Intel Mac（`x86_64-apple-darwin`）預建二進位**，改為僅發佈
  Apple Silicon（`aarch64-apple-darwin`）。`scripts/install.sh` 於 Intel Mac 改給
  Docker／原始碼建置指引，而非下載不存在的資產。

## [0.16.38] - 2026-07-07

### Changed

- 純結構重構（無行為變更）：拆分兩個過大檔案，以測試守門。
  - `wukong-gateway/src/opencode_server.rs`（1401 → 640 行）抽出
    `opencode_server/sse.rs` 與 `opencode_server/event_map.rs`。
  - `wukong-web/src/lib.rs`（3772 → 2955 行）抽出 `static_assets.rs` 與 `chat_api.rs`。

## [0.16.37] - 2026-07-07

### Added

- 新增 `CHANGELOG.md`（Keep a Changelog）。
- `wukong-web` 新增免認證 `/healthz` liveness 端點與 docker-compose healthcheck。
- `Dockerfile` 新增 `ARG OPENCODE_VERSION`，可於 build 時 pin opencode-ai 版本。

### Changed

- `Dockerfile` 的 `ARG VERSION` 預設更新為 `v0.16.36`。

### Documentation

- 文件化 `opencode serve` backend 刻意不串流回答文字（收尾以 `list_messages`
  一次取回）之設計，與 CLI backend 的差異。

## [0.16.36] - 2026-07-07

### Changed

- 進入點膠水碼下沉至 `wukong-runtime`：`now_unix`、`upload_root`、`default_db_url`、
  `db_url_from_env`、`agent_command_from_env` 與 memory bootstrap 各只剩一份實作。
- 新增 `wukong-scheduler::run_claimed_job` 統一 CLI 與 daemon 的排程執行編排
  （`start_run → execute → finish_run → complete_claimed_job`），lease 語意不變。
- CLI `run_one` 改用 `render::StreamRenderer`；REPL 逐回合重載 settings，
  讓 `/set_models` 於下一題即生效。

### Removed

- 移除死碼 `wukong-gateway/src/pipeline.rs`（無 production 呼叫者，已被
  `wukong_runtime::run_turn` 取代）。

## [0.16.35] - 2026-07-07

### Added

- CI workflow（`fmt` / `clippy -D warnings` / `test`，push main 與 PR 觸發）；
  `Cargo.lock` 納入版控，release 建置全面 `--locked`。

### Fixed

- **render**：修正 `split_chunks` 的 CJK 分塊 panic 與 `<pre>` 標籤不平衡
  導致 Telegram 400；連結／圖片 URL scheme allowlist，擋掉 `javascript:` XSS。
- **gateway**：CLI backend 實際傳遞 `--agent` 旗標，修正規劃棒被靜默丟棄。
- **telegram**：傳輸層辨識 `ok:false` 錯誤並退避；token 輪替保留 offset 游標。
- **memory**：embedding 改走 `spawn_blocking` 避免阻塞 async runtime；
  修正向量召回被 recency 截斷；`touch`／`consolidate`／`delete` 改原子 `IN(...)` 更新；
  SQLite `busy_timeout` 降低鎖競爭。

### Security

- **web / memoryd**：認證改用 middleware 閘門並支援 `Authorization: Bearer`；
  不安全綁定（`0.0.0.0` + 空 token）啟動即拒絕（fail-closed，可用
  `WUKONG_WEB_ALLOW_INSECURE=1` 覆寫）；Telegram callback 加白名單檢查。

[Unreleased]: https://github.com/raybird/Wukong/compare/v0.27.0...HEAD
[0.27.0]: https://github.com/raybird/Wukong/compare/v0.26.1...v0.27.0
[0.26.1]: https://github.com/raybird/Wukong/compare/v0.26.0...v0.26.1
[0.26.0]: https://github.com/raybird/Wukong/compare/v0.25.1...v0.26.0
[0.25.1]: https://github.com/raybird/Wukong/compare/v0.25.0...v0.25.1
[0.25.0]: https://github.com/raybird/Wukong/compare/v0.24.0...v0.25.0
[0.24.0]: https://github.com/raybird/Wukong/compare/v0.23.0...v0.24.0
[0.23.0]: https://github.com/raybird/Wukong/compare/v0.22.1...v0.23.0
[0.22.1]: https://github.com/raybird/Wukong/compare/v0.22.0...v0.22.1
[0.22.0]: https://github.com/raybird/Wukong/compare/v0.21.11...v0.22.0
[0.21.11]: https://github.com/raybird/Wukong/compare/v0.21.10...v0.21.11
[0.21.10]: https://github.com/raybird/Wukong/compare/v0.21.9...v0.21.10
[0.21.9]: https://github.com/raybird/Wukong/compare/v0.21.8...v0.21.9
[0.21.8]: https://github.com/raybird/Wukong/compare/v0.21.7...v0.21.8
[0.21.7]: https://github.com/raybird/Wukong/compare/v0.21.6...v0.21.7
[0.21.6]: https://github.com/raybird/Wukong/compare/v0.21.5...v0.21.6
[0.21.5]: https://github.com/raybird/Wukong/compare/v0.21.4...v0.21.5
[0.21.4]: https://github.com/raybird/Wukong/compare/v0.21.3...v0.21.4
[0.21.3]: https://github.com/raybird/Wukong/compare/v0.21.2...v0.21.3
[0.21.2]: https://github.com/raybird/Wukong/compare/v0.21.1...v0.21.2
[0.21.1]: https://github.com/raybird/Wukong/compare/v0.21.0...v0.21.1
[0.21.0]: https://github.com/raybird/Wukong/compare/v0.20.1...v0.21.0
[0.20.1]: https://github.com/raybird/Wukong/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/raybird/Wukong/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/raybird/Wukong/compare/v0.18.7...v0.19.0
[0.18.7]: https://github.com/raybird/Wukong/compare/v0.18.6...v0.18.7
[0.18.6]: https://github.com/raybird/Wukong/compare/v0.18.5...v0.18.6
[0.18.5]: https://github.com/raybird/Wukong/compare/v0.18.4...v0.18.5
[0.18.4]: https://github.com/raybird/Wukong/compare/v0.18.3...v0.18.4
[0.18.3]: https://github.com/raybird/Wukong/compare/v0.18.2...v0.18.3
[0.18.2]: https://github.com/raybird/Wukong/compare/v0.18.0...v0.18.2
[0.18.0]: https://github.com/raybird/Wukong/compare/v0.17.1...v0.18.0
[0.17.1]: https://github.com/raybird/Wukong/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/raybird/Wukong/compare/v0.16.38...v0.17.0
[0.16.38]: https://github.com/raybird/Wukong/compare/v0.16.37...v0.16.38
[0.16.37]: https://github.com/raybird/Wukong/compare/v0.16.36...v0.16.37
[0.16.36]: https://github.com/raybird/Wukong/compare/v0.16.35...v0.16.36
[0.16.35]: https://github.com/raybird/Wukong/releases/tag/v0.16.35
