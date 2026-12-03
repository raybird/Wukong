# CLI 參考

> ← 回到 [主 README](../README.md)｜相關文件:[記憶模型與服務](memory.md)、[各進入點](entrypoints.md)

## CLI 參數

| 參數 | 說明 | 預設 |
| :--- | :--- | :--- |
| `[PROMPT]...` | 要問的內容（位置參數，以空白接回）；**留空則進入互動 REPL** | 選填 |
| `--scope <SCOPE>` | 記憶 scope（`global` / `project:X` / `agent:X` / `user:X`） | `project:<cwd 資料夾名>` |
| `--db <URL>` | 記憶資料庫位置 | `$HOME/.wukong/memory.db` |
| `--agent-cmd <CMD>` | agent 指令（空白分隔） | `opencode run` |
| `--no-stream` | 關閉活動渲染，純文字一次輸出 | off（預設串流） |
| `--no-thinking` | 不帶入、不顯示模型的思考過程 | off（預設顯示） |
| `--new` | 這個回合之前先清掉該 scope 的 session，開新對話 | off |

環境變數：`WUKONG_MEMORY_DB`、`WUKONG_AGENT_CMD`、`WUKONG_STREAM`（設 `0` 等同 `--no-stream`）、`WUKONG_THINKING`（設 `0` 等同 `--no-thinking`）、`WUKONG_MD_DIR`（設定後每次 remember 同步把記憶鏡像成 per-scope markdown）、`WUKONG_BIN`（「排程能力」說明裡使用的 `wukong` 指令路徑，預設 `wukong`）。

## 使用範例

```bash
# 互動 REPL（無參數）：多輪對話、session 接續、記憶持續累積
wukong
#   悟空 › 你好
#   🐵 悟空·oracle   （悟空派工時才出現）
#   ...（/exit、/quit 或 Ctrl-D 離開；/scope <x> 切換 scope）

# 基本：問一句（預設驅動 `opencode run`）
wukong "幫我重構這個函式"

# 指定底層 agent 指令
wukong --agent-cmd "opencode run" "這段程式為什麼會 panic？"

# 覆寫記憶 scope（預設依工作目錄為 project:<資料夾名>）
wukong --scope "global" "記住：我偏好 4 空格縮排"

# 關閉活動渲染（純文字一次輸出，適合管線）
wukong --no-stream "這段程式做什麼？" > out.txt

# 記憶維護（手動子命令；刪資料的操作都支援 --dry-run 預覽）
wukong memory snapshot                       # 健康快照（總數/類型/年齡/覆蓋率/候選數）
wukong memory consolidate --scope project:X  # 用 opencode 把零碎 event 聚合成 Summary
wukong memory prune --dry-run                # 預覽將刪的低價值/已摘要記憶
wukong memory export --dir ./mem-md          # 依 DB 全量重建 markdown 鏡像

# opencode 狀態維護（prune 需要 opencode server backend）
wukong opencode prune --dry-run              # 預覽將刪的過期 opencode session 與受保護清單
wukong opencode vacuum                       # 可回收空間夠多時 VACUUM opencode.db

# 排程（Docker 模式會預設啟動 wukong-schedulerd，自動按 cron 執行）
wukong schedule add-turn \
  --name "daily project check" \
  --cron "0 9 * * 1-5" \
  --scope project:Wukong \
  --prompt "Review recent memories and suggest today's highest-impact task." \
  --model nvidia/deepseek-ai/deepseek-v4.1-flash   # 選用；省略時用預設模型

wukong schedule set-model --id <id> --model opencode/big-pickle   # 改這個排程的模型
wukong schedule set-model --id <id>                               # 改回使用預設模型

wukong schedule add-maintenance \
  --name "nightly consolidate" \
  --cron "0 2 * * *" \
  --scope project:Wukong \
  --task consolidate

wukong schedule list
wukong-schedulerd
```

> **活動渲染**：預設開啟，execute 以 `opencode run --format json` 即時呈現——文字到 stdout、工具活動（`▸ 使用工具 …`）到 stderr。`--no-stream` / `WUKONG_STREAM=0` 退回純文字。（opencode 目前不吐逐 token，故顆粒度為片段／步驟級而非逐字。）

悟空把工作派給 subagent 時，stderr 會印出被派出的角色，例如：

```
🐵 悟空·fixer
<agent 的回答…>
```

悟空自己回答時不印角色行（2026-11-26 起，#45）。

## 記憶維護子命令

| 子命令 | 說明 |
| :--- | :--- |
| `memory snapshot [--scope X]` | 印出健康快照：總數、依 scope/類型、年齡分佈、embedding 覆蓋率、consolidation/prune 候選數 |
| `memory consolidate [--scope X] [--dry-run]` | 把該 scope 的零碎 event/note 聚合成 `Summary`（經 opencode 摘要），來源標記為已摘要；`--dry-run` 只列批次 |
| `memory prune [--scope X] [--dry-run]` | 刪除「已被摘要」或「老舊+未取用+低重要度」的記憶；`Decision`/`Skill`/`Summary` 永不刪；`--dry-run` 只列清單 |
| `memory export [--dir D]` | 依 DB 全量重建 markdown 鏡像（DB 為唯一真相來源，markdown 單向衍生） |

## opencode 維護子命令

子命令之前不能帶 `--db`、`--scope` 這類全域旗標：帶了之後，後面的字會被當成 prompt 送去跑一個回合。要指定資料庫請用環境變數 `WUKONG_MEMORY_DB`。

| 子命令 | 說明 |
| :--- | :--- |
| `opencode prune [--dry-run]` | 刪除超過 `WUKONG_OPENCODE_SESSION_RETENTION_DAYS`（預設 30）天、且沒有任何 scope 指向的 opencode session；`--dry-run` 只列出將刪除與受保護的清單。支援 opencode server backend 與按需本機 backend；本機 backend 沒有明確設定 `WUKONG_OPENCODE_SESSION_RETENTION_DAYS` 時只允許 `--dry-run`，實際刪除會被拒絕（結束碼 1），因為主機上的 `opencode.db` 可能與你自己的 opencode 共用（2026-11-03 起）。純 CLI backend 不支援。輸出第一行是所用的記憶庫；記憶庫指向的 session 沒有任何一個在 server 上時拒絕清理（記憶庫與 server 都是空的不算）。拒絕清理或有刪除失敗時結束碼為 1 |
| `opencode vacuum` | `opencode.db` 的可回收空間達 25% 且磁碟放得下時執行 `VACUUM`。資料庫位置取 `WUKONG_OPENCODE_DB`，否則用 opencode 的預設位置。容器啟動 `opencode serve` 前會自動呼叫 |

## 排程子命令

`wukong schedule` 會把排程定義存在同一個 SQLite 記憶資料庫。Cron job 由 `wukong-schedulerd` daemon 自動觸發；Docker 模式預設會啟動 daemon，`trigger` 可在沒有 daemon 的情況下立即執行單一 job。

| 子命令 | 說明 |
| :--- | :--- |
| `schedule list` | 列出所有排程 job；Turn job 的 `kind` 會顯示模型，例如 `turn(scope=project:Wukong,model=使用預設)` |
| `schedule add-turn --name N --cron C --scope S --prompt P [--model M]` | 新增定時 Wukong turn，執行時由悟空自己回答或派工（2026-11-26 起不再有 planner，#45）；`--scope` 是擁有者，`--model` 是這個排程專用的模型（見下方排程語意） |
| `schedule set-model --id ID [--model M]` | 指定 Turn job 的模型，省略 `--model` 就改回使用預設模型；不存在的 id 印「找不到排程」，維護 job 印「維護排程不使用模型，無法設定」 |
| `schedule add-maintenance --name N --cron C --task snapshot\|consolidate\|prune [--scope S]` | 新增定時記憶維護 job |
| `schedule rm --id ID` | 刪除排程 job，並清掉 Turn 排程的 scope（`agent:schedule-<id>`）的記憶與 session 指向；排程正在執行時先刪 job，回合結束後才清，結果照常回送 |
| `schedule enable --id ID` / `schedule disable --id ID` | 啟用或停用排程 job |
| `schedule trigger --id ID` | 立即執行單一 job，並記錄 run history；job 正在執行時印「排程正在執行中」、已停用時印「排程已停用」，都不執行 |
| `schedule runs [--id ID] [--limit N]` | 查看最近執行紀錄；執行中的 run 顯示目前階段與已執行秒數 |

排程語意：

- Cron 使用 5 欄格式：`minute hour day-of-month month day-of-week`。
- 以 UTC 評估 cron，避免容器與 host timezone 不一致。
- 多個 daemon 同時執行時會用 DB lease claim job，避免同一輪 due job 被重複執行。回合執行中會持續續租，執行時間超過 `--lease-secs` 也不會被另一個 daemon 或 `trigger` 重複執行；同一次掃描取得、還在排隊的 job，輪到時會先確認 lease 還在自己手上，等待期間已被別人取得執行，或被停用、重新啟用、刪除的就跳過。執行的行程中止後就不再續租，lease 照原本的時間到期。
- 執行中的 run 訊息是進度，例如 `進行中：悟空·fixer，已執行 312 秒`，換階段時更新，之後至少每 30 秒更新一次；結束時改成最終結果。回合一開始是「悟空」（primary agent 在處理），派工給 subagent 後顯示最近派出、還沒回報的那一個，subagent 都回報後回到「悟空」（2026-11-26，#45；回報後回到悟空自 2026-11-27 起）。Turn 回合失敗時，訊息開頭標出失敗的階段，例如 `悟空·fixer 失敗，已執行 1203 秒：<原錯誤>`。
- Turn job 的 `--scope` 是擁有者：Telegram 回送與聊天紀錄依它決定。回合本身的記憶、召回與 opencode session 在 `agent:schedule-<job id>`，同一個排程的多次觸發共用、不同排程互不相通，也不讀寫擁有者的記憶。要看排程回報過什麼，用 `schedule runs --id ID`。
- Turn job 的模型：有指定時，該排程每次執行都用它，不受預設模型（`agent.default_model`，Web Settings 或 `/set_models` 設定）變更影響；沒指定時用執行當下的預設模型。套用範圍跟預設模型相同：回合本身、派出的 subagent，以及空輸出的補救重送。升級前建立的排程都視為沒指定。
- Scheduled turn 需要底層 OpenCode provider/auth 已設定；Docker 模式會使用共用的 `opencode-config` volume。

Docker 模式下 schedulerd 預設會隨 `docker compose up -d` 啟動，讓排程功能安裝後即可運作。若你不想執行排程 daemon，可手動停止該 service：`docker compose stop wukong-schedulerd`。

## 用自然語言建立排程（Telegram / 對話）

除了手動下 `schedule add-turn`，**助手本身也知道自己具備排程能力**：助手的 agent 定義裡有一段「排程能力」說明（實際指令），當前 scope 放在 session 的指令層（CLI backend 沒有指令層，兩者都附在每回合的 prompt），所以你可以在 REPL / Telegram / Web 直接用自然語言交辦：

> 「每天早上九點幫我做一次專案回顧」

助手會透過底層 opencode 的 shell 能力，自行執行對應的 `wukong schedule add-turn --scope <當前 scope> --cron "0 9 * * *" --prompt "…"`（cron 由它換算）。

- **前提**：底層 agent（opencode）需具備 shell 執行權限，且 `wukong` 在其 PATH 上。若 `wukong` 不在 PATH，設定 `WUKONG_BIN=/絕對/路徑/wukong`，說明裡的指令會改用該路徑。
- **結果回送 Telegram**：當排程是從 Telegram 建立的（scope 形如 `user:tg-<chat_id>`），`wukong-schedulerd` 觸發後會把該回合結果**主動推回原聊天室**——成功送渲染後的 HTML、失敗送一行簡短錯誤。daemon 需設定 `WUKONG_TG_TOKEN` 才能投遞；設 `WUKONG_SCHED_NOTIFY=0` 可全域關閉。
- **權限詢問處置**：排程回合是無人值守的，opencode 送出的權限詢問**預設一律拒絕**，並把處置結果附在該 run 的訊息（`[無人值守權限]` 區塊）與 log。沒有這層策略時，詢問不會有人回答，opencode 會一直等到 `WUKONG_AGENT_TIMEOUT_SECS` 才失敗。若部署明確信任 container 隔離，可設 `WUKONG_SCHED_PERMISSION=allow` 讓權限請求自動允許一次；一般 question（非權限）在任何設定下都仍會被拒絕。
- 投遞為 best-effort：推送失敗只記 log，不影響 job 本身的成功狀態（仍記於 `schedule runs`）。
- 共用的 Telegram 傳輸層（client + scope 解析）抽於 `wukong-tg-client` crate，由 bot 與排程 daemon 共用。

## 歸檔與剪枝安全機制

- **歸檔分群規則 (Consolidation)**：執行 `consolidate` 時，系統會將擁有相同 `session_id` 的 Event/Note 記憶強制分在同一個 Batch 以維持對話脈絡；無 Session 的零碎筆記則依 `batch_size` 順序切塊。
- **安全剪枝防護 (Prune Guard)**：`prune` 操作只會安全刪除「已被歸檔 (consolidated) 的記憶」，或者是「老舊、未被召回且重要性低於閥值（預設 $< 0.5$）的 Event/Note」。**`Decision`（決策）、`Skill`（技能）與 `Summary`（摘要）這三種類型的記憶在任何情況下皆受到保護，永不被 prune 刪除。**
