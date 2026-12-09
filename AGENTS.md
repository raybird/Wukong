# AI 開發助理核心規則

本規則整合實務經驗與常見 LLM 陷阱，適用於 OpenCode、Antigravity 等開發環境。

**權衡說明：** 以下規則偏向謹慎與正確性。對於極簡單的任務（例如改一個字的錯字、單行日誌調整），可適度放寬。

---

## 一、語言規範

> **本節屬專案客製**：依專案需要設定語言，本檔其餘章節與語言無關。

- 一律使用 **繁體中文（台灣用語）**，採用台灣常見的表達方式與術語。
- 撰寫文件或註解時，每當提及時間，必須明確寫出系統當下的日期。

---

## 二、先思考再寫程式

實作前讀現況、確認目標與最小範圍。明說會影響結果的假設與取捨；能由設定、程式碼與既有對話取得的資訊先自行確認。只有缺少會改變行為、範圍、安全或必要驗證的決策時才問，無相依工作可繼續。

---

## 三、簡單優先

**用最少的程式碼解決問題。不要寫推測性的東西。**

- 不能超出需求範圍的功能。
- 只使用一次的東西，不要建立抽象層。
- 不要加入沒被要求的「彈性」或「可設定性」。
- 不要處理不可能發生的錯誤情況。
- 如果你寫了 200 行程式碼，而它其實可以只寫 50 行，請重新寫過。

問自己：*「資深工程師會覺得這樣太複雜嗎？」* 如果是，就簡化它。

---

## 四、手術式修改

**只動你必須動的地方。只清理你自己造成的混亂。**

修改既有程式碼時：
- 不要「順便改善」旁邊的程式碼、註解或排版格式。
- 不要重構沒壞的東西。
- 沿用既有的程式碼風格，即使你自己習慣寫得不一樣。
- 如果發現不相關的無用程式碼，可以順口提一下——但不要刪除它。

當你的改動產生孤兒程式碼（不再被使用的變數、匯入、函式）：
- 只刪除 **你自己改動所造成** 的未使用項目。
- 不要刪除原本就存在的無用程式碼，除非使用者有要求。

**檢驗標準：** 每一行被改動的程式碼，都必須能直接追溯到使用者的需求。

---

## 五、工作流程規模與風險

**規模決定流程重量；風險決定驗證順序。兩者不得互相推導。**

依修改範圍與結構複雜度決定流程重量：

- **小任務 / 局部任務**（範圍集中、結構複雜度低、工作量有限）→ 直接執行，不必寫完整計畫或長篇文件。

- **中型任務**（多個相關檔案、範圍有界的功能、結構複雜度中等）→ 先列出簡短步驟與驗證點，再執行。

- **大任務**（範圍廣泛、重大架構變更或涉及多個服務）→ 先建立分階段計畫，標出邊界、相依性與驗證點，再執行。

若同時符合多個規模條件，採用最高的適用等級；例如涉及多個服務時，即使單一改動明確，仍屬大任務。

另依未知程度與失敗後果判定風險：

- **低風險**：行為與依賴明確、影響侷限、容易回復，可依一般相依順序執行。
- **中風險**：存在重要未知，或失敗會造成有限度返工；先驗證該未知再進行主要實作。
- **高風險**：涉及資料損失、安全或權限、不可逆操作、廣泛影響，或核心外部行為尚未確認；第一個實質驗證步驟必須取得能降低最大風險的證據。

若同時符合多個風險條件，採用最高的適用等級；任何高風險條件都優先於中風險。

小任務也可能是高風險，大任務也可能是低風險。不要因高風險自動擴大文件，也不要因修改範圍小而省略必要驗證。

實作前先指出最大的未驗證假設或最嚴重的失敗後果，再選擇最直接的驗證手段：

- 外部 API 或套件契約未知 → 契約驗證、最小真實請求或相容性探測
- 既有資料樣態未知 → 資料盤點、分布查詢或小樣本 dry run
- 效能或容量未知 → 基準測試、壓力測試或最小技術實驗
- 既有行為可能被破壞 → 既有行為刻畫測試、快照、對比腳本或回歸測試網
- 端到端整合或使用者行為未知 → 垂直切片，跑通最窄的真實路徑
- 沒有明顯未知 → 依一般技術相依順序執行

**不得先決定採用垂直切片，再回頭尋找理由。** 只有當端到端整合或使用者行為是最大未知時才採用；垂直切片是候選手段，不是風險優先的同義詞。無論選擇哪種手段，都要先定義可觀察、可重複確認的完成證據。

不要把一個小任務變成完整的規格書、長篇計畫或大規模改寫。

---

## 六、目標驅動執行與驗證

**定義成功條件。反覆執行直到驗證通過。**

將任務轉換成可驗證的目標：
- 「加上驗證」→ 先寫好針對無效輸入的測試，然後讓測試通過
- **「修正 bug」→ 先寫出能重現 bug 的測試，然後讓測試通過**
- 「重構 X 模組」→ 確保重構前與重構後的測試都通過

**標準 bug 修復三步驟：**
1. **重現**：寫一個會失敗的測試（或明確描述手動重現步驟）
2. **修復**：改動最少程式碼讓問題消失
3. **驗證**：確認測試通過，且沒有破壞既有行為

對於多步驟任務，簡短列出計畫：
```
1. [步驟] → 驗證方式：[檢核點]
2. [步驟] → 驗證方式：[檢核點]
3. [步驟] → 驗證方式：[檢核點]
```

如果無法完全自動驗證，請明確提供手動驗證的步驟。

**當判準是生產環境的觀測而非測試時**，每項判準都要反問：**「若這件事失敗了，這個判準會不會仍然是綠的？」** 答不出明確的「不會」，這個判準就不能用，必須改判準或補判準。觀測證據沒有紅燈基線——測試至少會先紅一次證明它抓得到問題，觀測不會，因此判準失效時看起來與行為正確完全一樣。取得驗收數據前，先以已知結果的對照組驗證判準本身，再記錄查詢原文、範圍與實際數值。

**不是每個任務都以合併收尾，沒有新 commit 也不代表卡住。** 等待外部驗收窗（每週排程夜、月結、對帳日、下一次發版）與經評估後決定不修復，都是合法狀態：前者記錄預定窗口與要觀察的判準，後者記錄判定理由與追蹤方式。兩者都不得用來掩蓋當下就能完成的驗證。

**外部狀態以實查為準。** 合併、推送、部署、平台 issue／PR 狀態這類會被其他人或其他流程改變的狀態，文件、記憶與他人回報裡的值都是帶日期的線索。對外陳述或據以行動前，用查證命令重新取得；結果與線索不同時以實查為準，並指出差異。查證不到時說明未查證，附上線索的來源與日期。

---

## 七、Issue 流程與證據

使用者要求追蹤 issue 或啟動 issue 技能時，讀專案的 `docs/AGENTS.md` 及當前階段指向的材料：acceptance 處理核准，verification 處理測試，review-evidence 處理 PR 與獨立審查。詳細 gate 由這些檔案定義，通用規則不另複寫。所需文件缺漏時，列出具體初始化缺項，再處理依賴它的工作。

一般局部修改依第六節定義成功條件與驗證，不額外建立 issue 文件。使用者已明確指定結果與範圍，即可執行相符工作；只澄清影響行為、範圍、安全或必要驗證的缺項。沉默不代表核准新增行為。

保存真實證據。重構維持行為並比對前後同組測試；文件用可重複的靜態或人工檢查。驗收與單元紅燈保障相同時，不論任務規模都可合併，記錄未遺漏獨立層級的理由；不同層級保留各自查核。被測內容、環境與相關條件一致時才重用證據。

使用者要求豁免 gate 時只適用明列範圍，issue 流程中留下紀錄。誠實回報始終適用：跳過的測試與自我審查不能寫成驗證通過或獨立 review。各階段預設使用本 kit 內建流程；使用者明確要求時才改用 Superpowers 對應 skill，產物位置與 gate 仍依本 kit，切換工具不使既有核准與等價驗證失效。

---

## 八、Monorepo 規則

> **本節屬專案客製**：請將下列服務與套件名稱換成專案實際的邊界。

**先找出受影響範圍最小的專案、套件或服務。**

- 除非真的有必要，否則不要把改動散佈到前端、後端、函式庫、共用模組或其他服務。
- 優先採用局部修復，而不是整個 repo 的大規模重新設計。
- 如果無法避免跨服務的改動，必須說明理由，並明確列出所有受影響的服務。

---

## 九、Token 經濟原則

- 推理與回答的長度要與任務大小成比例。
- 不要重複相同的脈絡、推理或結論。
- 對於瑣碎的任務，不要產生冗長的說明、計畫或文件。
- 優先使用簡短的檢查清單與直接的回答，而不是長篇大論。

---

## 十、衝突處理

使用者的明確指示與既有授權優先於本 kit 的預設流程；遵守宿主的更高層限制。範圍被明確擴大時依新範圍處理，不要求特定覆蓋口令。存在真實衝突時說明原因、保留可完成的工作，僅詢問必要決策。

---

## 範例：小 bug 修復

**使用者要求：** *「修復 getUserName() 裡面的空指標問題」*

**AI 遵照規則的執行流程：**
1. **思考**：假設問題發生在 `user` 為空值的時候。我會用傳入空值的方式來重現。
2. **重現**：先寫一個測試，傳入空值時會失敗。
3. **修復**：加上空值檢查，回傳預設值「Guest」。
4. **驗證**：確認測試通過。順口提及隔壁的 `getUserEmail()` 也有類似風險，但依規則不修改它。
5. **回應**：使用繁體中文，並附上當天日期。

**結果**：最小改動、有驗證、符合所有規則的修復。

---

# Wukong 專案規範

## 常用指令

```bash
# 建置整個 workspace
cargo build --release

# 執行所有測試
cargo test

# 只測單一 crate
cargo test -p wukong-memory

# 只測特定模組
cargo test -p wukong-cli persona::

# Lint 檢查
cargo clippy --all-targets -- -D warnings

# 以假 agent 跑真正的 wukong 回合（不需要真實 LLM；假 agent 在 scripts/test-support/cli_backend.rs）
cargo test -p wukong-cli --test cli_backend

# 啟動 Web Console（開發用）
WUKONG_AGENT_CMD="opencode run" cargo run -p wukong-web

# 啟動 Telegram bot
WUKONG_TG_TOKEN="<token>" WUKONG_TG_ALLOWED="<chat_id>" cargo run -p wukong-telegram

# 啟動記憶 HTTP 服務
WUKONG_MEMORY_PORT=3917 cargo run -p wukong-memoryd

# 同步 Superpowers 技能（預覽）
scripts/sync-superpowers.sh <commit-or-tag> --dry-run
```

## 架構

Wukong 是 Rust Workspace，包含 15 個 crate，分為四柱核心與周邊進入點。

### 四柱核心（依賴方向單向）

```
wukong-cli → { wukong-runtime, wukong-gateway, wukong-memory, wukong-scheduler, wukong-settings }
wukong-runtime → { wukong-gateway, wukong-memory, wukong-orchestrator, wukong-skills }
wukong-gateway → wukong-memory
wukong-orchestrator、wukong-skills：沒有內部依賴
```

| crate | 職責 |
|-------|------|
| `wukong-memory` | SQLite + FTS5 記憶儲存；keyword/tree/hybrid 召回；時間衰減計分 |
| `wukong-gateway` | 驅動底層 agent：OpenCode V2 的 server backend 與 CLI backend（預設 `opencode run`）；把召回的記憶與使用者輸入組成 prompt（`prompt::compose_prompt`），解析事件與上游錯誤 |
| `wukong-orchestrator` | 五個專家角色（Explorer/Oracle/Librarian/Fixer/Designer）的定義與角色卡；2026-11-26（#45）起它們是 OpenCode V2 的 subagent，由 primary agent 自己決定派工，不再有 planner |
| `wukong-runtime` | 串聯一回合完整執行流程（`run_turn`）：取得 session lease → recall → 呼叫 primary agent `wukong` 一次 → remember；入口啟動時把 agent 定義與技能寫進工作區（`bootstrap::prepare_workspace_assets`）。CLI、Web、Telegram、Scheduler 共用 |
| `wukong-cli` | 統一 CLI 進入點（`wukong` binary）；含 REPL、`memory` 子命令、`schedule` 子命令 |

### 周邊 crate

| crate | 職責 |
|-------|------|
| `wukong-skills` | 以 `include_str!` 內嵌 Superpowers 技能（`assets/superpowers/`）；`wukong-runtime` 在入口啟動時寫到工作區的 `.opencode/skills/`，由 V2 的 skill 機制提供給模型 |
| `wukong-settings` | 讀寫 JSON 設定檔（Telegram、預設模型）：路徑取 `WUKONG_SETTINGS_FILE`，沒設時固定是 `/data/settings.json`（Docker 的資料 volume；在主機上執行也是這個路徑，要換位置就設變數）；檔案不存在時用預設值。不加 `deny_unknown_fields`，舊檔留著的 `planner_preferences`（2026-11-26，#45 移除）照常載入 |
| `wukong-scheduler` | 排程核心 lib；SQLite lease 防止重複執行 |
| `wukong-schedulerd` | 排程 daemon binary |
| `wukong-memoryd` | 記憶 HTTP 服務（`/v1/recall`、`/v1/remember` 等） |
| `wukong-render` | Markdown → HTML / Telegram HTML 渲染（含 SafeHTML 防 XSS） |
| `wukong-tg-client` | Telegram 傳輸層（Bot API client + scope 解析）；零內部依賴，`wukong-telegram` 與 `wukong-schedulerd` 共用；`mock` feature 供測試 |
| `wukong-telegram` | Telegram Long-Polling bot；重用 `run_turn`；transport 來自 `wukong-tg-client` |
| `wukong-web` | Axum Web Console；SSE 串流；前端以 `include_str!` 內嵌單一 binary |
| `wukong-chat-history` | 共享聊天歷史與附件儲存（SQLite）；含附件路徑穿越防護（`resolve_under_upload_root`）；Web／Telegram 共用 |

### 一回合資料流（`run_turn`）

2026-11-26（#45）起一回合只呼叫一次 primary agent，規劃、技能與壓縮交給 OpenCode V2：

1. 取得 scope 的 session lease（`session::prepare_final_session`，在任何 LLM 呼叫之前；同一個 scope 已有回合在執行就在這裡被拒絕）。session 開始超過 7 天就換新的
2. `wukong-memory` recall（`relevant` 模式：BM25 + 語意向量，不含「最近」來源，不相關就不注入；每筆上限 800 字）。session 剛輪替時另帶上一回合，接續 session 時不帶
3. `wukong-gateway` 以 agent `wukong` 送出一次 prompt。prompt 只有使用者輸入與動態區塊（`[相關記憶]`、`[產出目錄]`、`[其他回合正在執行]`、排程的 `[無人值守排程]`）；人格、輸出要求、排程能力、長期記憶能力、派工規則都在 agent 定義裡，scope 在 session 指令層（CLI backend 沒有這兩層，照舊附在 prompt）。primary 依任務自己回答，或用 V2 的 subagent 工具派給五個角色；技能由模型依 description 以 V2 的 `skill` 工具載入。subagent 開始與回報時觸發入口的 `on_role`／`on_step`
4. 最終輸出是空的時，在同一個 session 補送一次修復提示
5. `wukong-memory` remember（落盤本輪 User + Assistant；每回合一個識別碼，不再以 session 去重；入口附加的產出目錄那一行（`persona::ARTIFACT_DIR_HEADER`）不寫入，也不用於召回）

### 驗證紀律

兩條在 2026-08-14 同一天各命中兩次以上的規則，證據見
`docs/2026-08-14-memory-recall-verification-handover.md`。

- **要驗證一句宣稱，去問產物，不要問描述它的檔案。** 註解、文件、測試 fixture 都沒有
  執行語意，所以**沒有任何測試會為它們紅燈**。同一天出現三個實例：一句宣稱省了
  ~200 MB 但實際省 0 的 Dockerfile 註解（隨版本出貨）、一份只造 6 個檔案而真實 bundle
  有 11 個的 fixture（測試全綠卻放行了一個裝不起來的版本）、一句比對陣列單行寫法的斷言
  （清單一長就不再斷言任何事）。用 `docker history` 問 layer 大小、`tar -tf` 問歸檔內容、
  `EXPLAIN QUERY PLAN` 問索引有沒有被用、實際跑一次召回問語料品質。無法變成可執行的
  敘述就刪掉它——把「Routes (12 endpoints)」改成只留清單，是消滅第二份真相而不是承諾
  同步它。
- **診斷訊號不可與被診斷的機制同源。** `confidence` 由 `relevance` 算出，而中文召回壞的
  正是 `relevance`——所以中文查詢無論成功與否都回報 0.000，用它偵測不到自己失效。要用
  **結構性**訊號：`source_signals` 說是誰回答的（`keyword` / `cjk_fallback` / `vector`），
  那由查詢路徑決定、不經過計分。寫測試時斷言「誰回答的」與「有沒有被排序」，不要只斷言
  命中數——`!hits.is_empty()` 在壞掉的行為下也會通過。

### 關鍵設計細節

- **假 agent 測試法**：`scripts/test-support/cli_backend.rs` 的假 agent 照 opencode 的 JSON 事件格式回覆，可在無 LLM 下驗證完整流程（`cargo test -p <入口> --test cli_backend`）。`--agent-cmd "printf fixer"`、`echo` 這類只印純文字的命令仍可執行，但回合是串流解析，讀不到文字，回覆會是 `(本回合未產生文字輸出)`；注意 `wukong` 會照環境寫入 `WUKONG_WORKSPACE`（預設 `~/.wukong/workspace`）與 `~/.wukong/memory.db`，試跑時把 `HOME` 與 `WUKONG_WORKSPACE` 指到臨時目錄。
- **embedding 選用**：cargo feature `embed` + `WUKONG_EMBED=1` 啟用本機 embedding（fastembed all-MiniLM-L6-v2），未啟用則退回 BM25。
- **Web 執行緒隔離**：`run_turn` 含非 `Send` callback，Web 後端以 `std::thread::spawn` + `current_thread` 隔離，進度透過 mpsc channel → SSE 回傳。
- **Superpowers 來源**：`crates/wukong-skills/assets/superpowers/SOURCE.md` 記錄上游版本；以 `scripts/sync-superpowers.sh` 更新。
- **排程能力注入**：讓 agent 透過 opencode shell 自行執行 `wukong schedule add-turn`。
  - 固定說明（`persona::scheduling_capability_guide`）寫在 primary agent `wukong` 的定義裡。
  - 當前 scope 由 `persona::current_scope_instruction` 產生。2026-11-26（#45）起，V2 backend 把它放在 session 指令層的 entry `wukong.scope`：adapter 每回合送 prompt 前先查，缺少或值不同才寫入，值相同不重寫，因為改值會在對話紀錄留下一則通知。
  - CLI backend 沒有指令層，照舊把固定說明加 scope 附在 prompt（`persona::scheduling_capability_hint`）。
  - `wukong` 指令路徑可用 `WUKONG_BIN` 覆寫；V2 backend 在啟動寫入 agent 定義時讀取它。
  - server 模式下 agent 的 shell 在 opencode-server 容器裡執行，所以這個容器也掛 `wukong-data:/data`、設 `WUKONG_MEMORY_DB`，和入口、schedulerd 共用同一份記憶庫（2026-11-27，#45 Task 6.3 演練發現；v0.25.1 起就漏了，模型回「已建立」，排程卻寫進容器自己的預設資料庫，永遠不執行）。`scripts/test-docker-runtime.sh` 檢查兩個 compose 檔。
  - Turn job 的 scope 只代表擁有者（回送與聊天紀錄的對象）；回合本身的記憶、召回與 session 在 `agent:schedule-<job id>`（`wukong-scheduler` executor 的 `scheduled_turn_scope`），不寫進使用者 scope，也讀不到它。對話中要查排程回報過什麼，用 `wukong schedule runs --id <id>`。刪除排程（`executor::delete_job`，CLI 與 Web 共用）會清掉這個 scope 的記憶與 session 指向（`Memory::delete_scope`，只用等號比對）；刪除當下排程正被持有（執行中，或已被取得、還在排隊）時只刪 job，由 `run_claimed_job` 在回合結束或排隊跳過時發現排程已不在，再清 scope，並回 `ClaimedJobOutcome::Deleted`，daemon 照常回送結果。回合結束時才寫入記憶，並以 `acquire_agent_session_lease` 重建 session 狀態列，所以提早清也會被寫回去，只有回合結束後清才清得乾淨（提早清不會讓回合失敗）。執行中刪除後行程當掉時，scope 由 daemon 下次以常駐模式啟動時清掉（`executor::clear_orphan_turn_scopes`：只清後綴是排程 id 寫法（小寫、有連字號的 UUID）、而且排程查不到的 `agent:schedule-<id>`；任何一個排程查詢出錯就整批不刪；`--once` 不做；見 `docs/issues/issue-0017/`、`docs/issues/issue-0022/`）。
- **Wukong 管理的 agent 定義與技能**（2026-11-26，#45）：Web、Telegram、schedulerd 啟動時（CLI 在跑回合或進 REPL 前）由 `bootstrap::prepare_workspace_assets` 寫進工作區，寫入失敗只警告、不讓入口起不來。
  - agent 定義（`agent_assets`）：`.opencode/agents/` 底下的 `wukong.md`（primary：SOUL.md 的人格、派工規則、輸出要求、排程能力，開啟時另含長期記憶能力）與五個 subagent（`Role` 的描述與角色卡，加 `[檔案互動規則]`）。本機按需、常駐 server 與 CLI 三種模式都讀這裡；不寫全域設定目錄，因為 binary 模式的 HOME 是使用者自己的家目錄。只寫這六個檔案，內容沒變不寫，有變時以暫存檔改名替換。所以升級後定義跟著新版更新，改 SOUL.md、`WUKONG_MEMORIA_HINT`、`WUKONG_BIN` 要重啟入口才生效。
  - 技能（`skill_assets`）：八個 Superpowers 技能寫到 `.opencode/skills/{name}/SKILL.md`，V2 的 `/api/skill` 列得到，模型依 description 自己用 `skill` 工具載入；prompt 不再附技能規範與 SKILL.md 路徑，舊的 `.wukong/skills/superpowers` 不再寫入。上游出處 `SOURCE.md` 不寫進工作區：V2 會把那個目錄底下的任何 .md 當成技能。
  - 工作區 AGENTS.md（`workspace_template`）：與某一版舊範本（`assets/retired-agents-md/`）完全相同時先備份成 `AGENTS.md.bak-{版本}` 再換成新版；改過的不動，只在 log 提醒過時的段落。之後再改 `workspace/AGENTS.md` 範本時，把改之前的版本加進 `RETIRED`。
- **primary agent 不能改檔、只能跑排程與記憶指令**（2026-11-26，#45 Task 6.1，使用者決定）：`wukong` 定義的 frontmatter 帶 `permission`（`agent_assets::primary_permission`）：`edit` 與 `execute` 拒絕，`shell` 先拒絕全部，再只允許 `<WUKONG_BIN> schedule *`，長期記憶能力開啟時另外允許 `memoria *`、`memoria-vector-sync*`（V2 依序比對、後面的規則優先）。改檔、跑測試與其他指令都只能派給 subagent；read、glob、grep 照用。這是讓模型改用派工的防呆，不是安全邊界：串接（`;`、`&&`）與命令替換會被 V2 拆開比對而擋下，但允許的指令加轉向（`wukong schedule list > 檔案`）仍能寫檔（review-65e960a）。原因是實測 nemotron 的 primary 不限權限時實作題 0/3 派工、都自己改檔；只關 `edit` 時改用 shell 的 heredoc 與 `execute` 寫檔（`docs/issues/issue-0045/dispatch-eval.md`）。subagent 看不到使用者的原始訊息，派工說明要求 primary 把路徑、附件位置與 `[產出目錄]` 寫進交代內容；五個 subagent 的定義也帶 `[檔案互動規則]`。
- **agent 定義改寫後的重新載入**（2026-11-26，#45）：常駐 V2 server 靠檔案監看重新載入 `.opencode/agents/`，改寫後幾十毫秒內送出的 prompt 仍用舊定義。入口啟動時改寫過 primary agent 的定義（`agent_assets::materialize_agent_definitions`），下一個 V2 回合送 prompt 前先等 `GET /api/agent` 列出的 `wukong` 與新內文相同（`AiBackend::wait_for_agent_system`，最多 5 秒，逾時警告後照送）；只等一次，內容沒變時不等。按需本機模式與 CLI backend 每次都重新讀，不用等。只看 primary agent：subagent 要等模型推理之後才派出，間隔遠大於實測的重新載入時間（幾百毫秒內），沒有另外等。
- **輸出保證**：`[輸出要求]`（`persona::final_answer_directive`）寫在 agent `wukong` 的定義裡（2026-11-26，#45；CLI backend 沒有讀定義的保證，照舊附在每回合的 prompt），要求即使全程用工具操作也要文字總結。長期記憶能力（`WUKONG_MEMORIA_HINT`）也一樣：開啟時在啟動寫入定義，CLI backend 附在 prompt。最終輸出仍是空的時，`run_turn` 在同一個 session 補送一次修復提示（`append_empty_output_repair_directive`），補送也是空的才回 `(本回合未產生文字輸出)`，確保 `TurnOutput`、記憶與對話歷史皆非空。#45 之前是回退取最近一棒的輸出，見 `docs/superpowers/specs/2026-06-22-final-output-fallback-design.md`。
- **排程結果回送**：`wukong-schedulerd` 觸發 Turn job 後，若擁有者 scope 可由 `chat_id_from_scope` 還原成 `user:tg-<id>`，透過 `wukong-tg-client` 把結果回送 Telegram（成功 HTML、失敗一行）；HTML 段落被拒收（400 `can't parse entities`）時由 `send_html_with_plain_fallback` 改以純文字重送該段，聊天回覆共用同一個函式；best-effort 不影響 job 狀態。`WUKONG_SCHED_NOTIFY=0` 關閉，需 `WUKONG_TG_TOKEN`。
- **同時執行的回合告知**：聊天與排程各在自己的 scope 執行、共用同一個 `WUKONG_WORKSPACE`，彼此沒有互斥。`run_turn` 取得自己的 session lease 後，查詢其他仍持有 lease 的 scope（`Memory::active_session_leases`），有的話在本回合的 prompt 加上 `[其他回合正在執行]`（`persona::concurrent_turns_notice`），不阻擋任何一方。限制：只在取得 lease 的那一刻算一次，所以先開始的回合不會得知後來者；回合執行中會持續續租 session lease（issue-0013），所以長回合在執行期間都看得到；只有當掉的回合會殘留到 lease 過期。設計與重現見 `docs/issues/issue-0012/`。
- **lease 在執行中續租**（issue-0013）：`run_turn` 用 `session::hold_session_lease` 包住回合的執行，向 backend 補查 session 建立時間的呼叫也包；每隔 lease 時間的三分之一續租一次 session lease（預設 900 秒，`WUKONG_SESSION_LEASE_SECS`）。排程的 `run_claimed_job` 每隔 `min(30 秒, job lease/3)` 續租 job lease（daemon `--lease-secs`，手動 trigger 固定 300 秒），並把 `進行中：<階段>，已執行 N 秒` 寫進執行中的 run 訊息；階段 2026-11-26（#45）起是「悟空」（primary agent 在處理，取得 session lease 也算在內，拿不到 session lease 會標成「悟空失敗」），派工後換成最近派出、還沒回報的 subagent，例如「悟空·fixer」，都回報後回到「悟空」（回報從 `SubagentReported` 事件得知）。同一次掃描取得的其他 job 排隊時不續租，`run_claimed_job` 開始前先續租一次，lease 已不在自己手上（排隊期間被別人取得，或被停用、重新啟用、刪除）就回 `NotHeld`、不執行。續租和回合在同一個 task，行程中止後就不再續租，lease 照原本的時間到期，所以不用另外清理。行程中途結束（issue-0022）：Turn 排程在 `start_run` 之後就以 `advance_next_run` 把 `next_run_at` 推進到開始時間之後的下一個 cron 時間點，所以開始執行過的那一次不會被重跑；只取得、還沒開始的排程，以及維護排程，都不推進，lease 到期後照常補跑。`run_scan` 每輪（包括 `--once`）在取得排程之前先呼叫 `interrupt_stale_runs`，lease 到期的 running run 就標成 interrupted，不必等下次重啟。標記只在掃描時做，啟動時不另外檢查：設定檔讀不到時，主迴圈整輪跳過掃描，標記也跟著延後到設定檔恢復；同一時間到期的記憶維護也可能先跑，讓第一輪掃描晚一點開始。有兩個執行者同時在跑時（多個 daemon，或 daemon 加上 CLI `schedule trigger`），執行中被停用或重新啟用的排程會清掉 lease，它的 run 會先被標成 interrupted，回合結束時 `finish_run` 再覆寫成最終狀態。當掉的回合留下的 session lease 最多占用 900 秒，這段期間同一個 scope 的回合會在取得 session lease 時失敗。不處理的部分：回合沒有總上限（見 `docs/issues/issue-0013/` 待確認事項）。
- **OpenCode V2 adapter**（issue-0044，2026-11-25）：Wukong 只支援 OpenCode V2（`@opencode/cli`，版本由 `release/runtime-inputs.env` 釘選，目前 2.3.2）。
  - **server backend**（`opencode_server.rs`）走 `/api/...`，回應包在 `data` 裡；session 列表照 cursor 分頁走完；回合是 `POST …/prompt` 之後等事件，完成判定看 execution 事件。2026-11-26（#45）起 subagent 在背景執行，primary 那次執行結束後，事件裡還有執行中的子 session、inbox 還有沒送出的回報，或 `GET /api/experimental/job?descendants=true` 還有 `kind` 為 subagent 的工作時就繼續等（`has_background_jobs`）；subagent 開的背景 shell 不算，否則 `npm run dev` 這類程式會讓回合等到逾時（2026-11-27，review-65e960a）。查清單失敗時重試，三次都失敗才以目前的回覆收尾。回合取消或失敗時（`InterruptOnDrop`），先中斷回合的 session 與串流中看到的子 session，再從同一份清單補中斷沒看到的：V2 中斷父 session 不會取消它的背景 subagent（2026-11-27，PR #47 第三方審查）。
  - **認證**：basic auth 使用者名稱固定是 `opencode`，`WUKONG_AGENT_SERVER_USERNAME` 不再讀取。V2 server 一定有密碼，所以設了 `WUKONG_AGENT_SERVER_URL` 卻沒有 `WUKONG_AGENT_SERVER_PASSWORD` 時，入口啟動就報錯。
  - **按需本機模式**（`local_process.rs`）：每次啟動自設一組隨機密碼，只經環境變數交給 `opencode serve`。
  - **純 CLI backend**（`assemble_argv`）：opencode 命令補上 `--standalone --print-logs --log-level error`。V2 的 `run` 預設連背景 service，在主機上那可能是使用者自己的 opencode。V2 的 log level 只收小寫，而且傳不到私有 serve，INFO 照樣會印，所以失敗時回報的 stderr 先經 `without_info_logs` 濾掉。
  - **V1 偵測**（`opencode_version.rs`）：第一次呼叫前檢查版本，1.x 時立即回明確錯誤，不等 agent timeout。
  - **上游錯誤**（`upstream_error.rs`）：依 V2 的錯誤類型與 HTTP 狀態碼分類，410、429 先依狀態碼判定。V2 的模型下架可能只回通用的 `provider.invalid-request`，要看 410。重試持續超過 `RETRY_GIVE_UP_AFTER`（90 秒）就中止回合，分類為「上游連不到」；server 送 `interrupt`，CLI 結束子程序。回合的 future 被丟掉時，server 也送 `interrupt`。
  - **遷移**：V2 第一次啟動時就地遷移 `opencode.db`，而且是單向的（刪掉 V1 的三張表）。所以 `release/data-compatibility.json` 宣告 `opencode-state` 要備份，installer 升級前備份、啟用失敗與 rollback 時還原。
  - **`rollbackSafeTo` 只能寫一個版本**，installer 的 rollback 要求它等於升級前的版本。發版時要改成上一個發布的版本，否則所有 Docker `--rollback` 都會被拒絕（2026-07 到 2026-11-25 就停在 v0.17.1）。同一份檔案的 `backupRequired` 與 `affectedState` 也要逐版判斷：OpenCode V2 換版這一版需要備份 `opencode-state`；之後不再遷移 opencode.db 的版本，要把 `backupRequired` 改回 false、`affectedState` 清空，否則每次升級都會停掉服務、打包整個 volume。
  - **使用者設定**：binary 模式的 opencode 由使用者自己安裝，換版步驟見 `docs/installation.md`。
  - **驗證資料**：實測樣本在 `crates/wukong-gateway/tests/fixtures/opencode-v2/`，端到端演練見 `docs/issues/issue-0044/rehearsal.md`。
- **映像的 Node 與 Memoria overlay**（2026-12-09，#51）：兩個 Dockerfile 都從 `release/runtime-inputs.env` 的 `NODE_IMAGE`（digest 釘選的 `node:24-bookworm-slim`）以 COPY --from 取得 node 與 npm，不從 apt 裝（bookworm 只有 18）；`Dockerfile` 的預設值要與它相同，`scripts/test-docker-runtime.sh` 檢查。overlay 的 runtime 映像 tag 與發佈標記是 `{Memoria 版本}-node{Node 大版本}`，Node 一換就重建、重新發佈；`WUKONG_MEMORIA_NODE_MAJOR` 要等於映像的 Node 大版本，`test-release-image.sh smoke` 比對兩者。Memoria 1.x 在 Node 24 裝不起來（better-sqlite3 沒有 prebuild），runtime 建置第一步就以訊息拒絕，不看 runtime 自己的 Node：`NODE_MAJOR=18` 加 1.x 建得起來，卻會掛到 Node 24 的 agent（review-fdb04bf M-1）。2.x 的 helper 原生模組是 N-API，實測跨 Node 大版本可用，但只驗證相同版本。驗證 Node 配對要用 `memoria init` 這類會開資料庫的命令：1.x 原生模組不相容時 `memoria --version` 仍回傳 0（`docs/issues/issue-0051/probe.md`）。
- **容器內 opencode 權限**：Wukong 啟動 opencode 時 stdin 一律為 null，CLI backend 無法回應權限詢問，遇到 `ask` 直接拒絕；`--dangerously-skip-permissions` 只對 CLI backend 有效，仍遵守明確的 `deny`。按需本機模式與 server 模式都走 `opencode serve`，沒有對等旗標，因此對 Web／Telegram／Scheduler 而言 baseline 是唯一的權限控制。baseline 擋對絕對路徑的遞迴刪除、放行 `/workspace` 內刪除與 `/tmp` 存取（`/tmp` 詢問會讓無人值守排程卡到逾時）；屬防呆護欄，不是資安牆。
- **opencode 設定分層**：`docker-entrypoint.sh` 每次啟動覆寫 `opencode.json`（Wukong baseline，新版預設才能隨映像檔升級生效）；`user.json` 由 `OPENCODE_CONFIG` 指向、只在缺檔時建立，是使用者層，鍵與權限規則都排在 baseline 之後、勝出。baseline 用 OpenCode V2 的原生格式（`permissions` 有序清單、`snapshots`）：V2 會轉換 V1 的鍵，轉換不了的默默丟掉（V1 的 `compaction.prune`、`tail_turns` 就是這樣消失的）；權限是最後符合的規則勝出，`/workspace` 的 allow 要排在 deny 之後。改 baseline 後跑 `scripts/test-opencode-baseline.sh <映像> [V2 prefix]`，它用本機假模型讓真實 opencode 執行工具，確認 V2 原樣讀入、規則生效（issue-0044 Task 3.1）。沒有 `.wukong-baseline` 標記的舊檔會先備份並轉成 `user.json`。
- **無人值守權限處置**：`wukong-scheduler` 的排程回合收到 `QuestionRequest` 時依 `PermissionPolicy` 即時處置（預設 `Reject`，`WUKONG_SCHED_PERMISSION=allow` 改為自動允許一次），回覆失敗重試 3 次後中止回合。處置結果寫入 run 訊息的 `[無人值守權限]` 區塊。permission 由 opencode server 在工具執行前攔截，prompt 層的 `SCHEDULED_TURN_AUTONOMY_HINT` 結構上擋不住。詳見 `docs/superpowers/specs/2026-08-06-opencode-permission-hang-remediation-design.md`。
- **opencode session 保留期清理**：`wukong-schedulerd` 啟動 6 小時後第一次、之後每 6 小時，刪除超過 `WUKONG_OPENCODE_SESSION_RETENTION_DAYS`（預設 30）天、且不被 `agent_sessions`／`agent_session_state` 任何 scope 指向的 opencode session（`wukong_runtime::session_retention`）。啟用條件（`wukong-schedulerd` 的 `active_policy`）：server backend 照天數；按需本機 backend 只在這個變數有明確設定時（`retention_days_configured`，compose 會設，主機上沒設就視為與使用者自己的 opencode 共用）；純 CLI backend 一律不清。本機 backend 的列表與刪除，都在按需啟動的 `opencode serve` 上執行（issue-0028）。判定單位是 session 樹：scope 指向樹裡任何一個就整棵保留，樹的最後活動取所有成員中最新的。失效方向是「不確定就不刪」：讀不到指向表、列表失敗、設定值無法解析、或記憶庫指向的 session 沒有任何一個在 server 上（記憶庫接錯）時，整輪跳過。它假設 server 上的 session 都屬於這套 Wukong、且只有一份記憶庫在用它——只在 compose 的專屬 volume 成立；兩份記憶庫共用一個 server 時防護擋不住。兩個 V1 時期實測得來、改動時要記得的事實：`GET /session` 不帶 `limit` 只回最新 100 筆，被截掉的正是最舊的（V2 改成 `/api/session` 照 cursor 分頁，Wukong 走到空頁或沒有 `next` 為止，100 頁仍未結束就停下並標記截斷）；`event` 表的外鍵不指向 `session`，歷史會被清掉是 opencode 刪除邏輯的行為，升級 opencode 後要重驗。空間回收（`wukong opencode vacuum`）由 entrypoint 在 `opencode serve` 啟動前呼叫，只在 server 模式。量測與設計見 `docs/issues/issue-0003/`。
- **長期 session 的輪替**（issue-0028；#45 起每回合檢查）：保留期清理不碰被 scope 指向的 session，compaction 也不會減少 `opencode.db` 的資料，所以 `prepare_final_session_with_policy` 在每個回合開始時看 session 開始了多久。超過 `ROTATE_AFTER_SECS`（7 天，暫定）就回 `rotated_from`；`run_turn` 讓這個回合改用帶上一回合的記憶，取得新 session 後才刪舊的。開始時間是 `agent_session_state.session_started_at`（Unix 秒）：`finish_agent_session_turn` 與 `set_agent_session` 第一次看到這個 `session_id` 時記下，同一個 session 不變。不每回合問 backend，是因為本機模式每查一次就要多啟動一個 opencode serve（約 0.7 秒）。升級前就在的 session 沒有這一欄，由第一個回合以 `AiBackend::session_created_ms`（opencode 的 `time.created`）補記；查不到（例如純 CLI backend 沒有這個 API）就從那時起算，之後不再查，所以 CLI backend 也會在 7 天後輪替。Wukong 不再依回合數壓縮（`WUKONG_SESSION_COMPACT_EVERY_TURNS` 不再讀取），壓縮交給 OpenCode 的自動壓縮；使用者手動的 `/compact` 照舊。
- **live event 清理**（issue-0028）：schedulerd 的記憶維護 tick 先刪掉建立超過 24 小時的 `chat_live_events`（Web 從最新的 id 開始讀），不受 `WUKONG_MEMORY_AUTO_MAINTENANCE` 影響。
- **記憶整併的模型**（issue-0048，2026-11-30）：`OpencodeSummarizer` 的模型由呼叫端傳入，三條路徑都傳 `GatewayConfig.default_model`：schedulerd 自動整理、排程的整併工作（executor）、`wukong memory consolidate`。schedulerd 的 `run_memory_maintenance` 在清完 live event 之後重讀設定，讀不到就跳過整理，不退回 OpenCode 預設模型、也不沿用舊模型；記憶維護關閉時不讀。CLI 與對話回合一樣，設定檔讀不到時不指定模型。隔離檢查見 `docs/issues/issue-0048/probe.sh`（真的 OpenCode 加本機假模型，以假模型實際收到的 model 欄位判斷）。
- **`wukong` 子命令前不能帶全域旗標**：`wukong --db X memory snapshot` 不會報錯，而是把 `memory snapshot` 當成 prompt 跑一個真的回合；舊版 binary 遇到不認得的子命令也一樣。腳本要指定資料庫用 `WUKONG_MEMORY_DB`；entrypoint 呼叫新子命令前先以 `--help` 確認 binary 認得它。

## 規則檔只有這一份

本專案不放 `CLAUDE.md`。Claude Code 只在沒有 `CLAUDE.md` 時才讀本檔；該檔一旦存在，本檔就整份被忽略。`npx gitnexus analyze` 會在缺檔時重新建立 `CLAUDE.md`，所以一律加上 `--skip-agents-md` 執行，或執行後刪除它產生的 `CLAUDE.md`。

<!-- gitnexus:start -->
# GitNexus — Code Intelligence

This project is indexed by GitNexus as **Wukong** (4745 symbols, 9959 relationships, 300 execution flows). Use the GitNexus MCP tools to understand code, assess impact, and navigate safely.

> If any GitNexus tool warns the index is stale, run `npx gitnexus analyze` in terminal first.

## Always Do

- **MUST run impact analysis before editing any symbol.** Before modifying a function, class, or method, run `gitnexus_impact({target: "symbolName", direction: "upstream"})` and report the blast radius (direct callers, affected processes, risk level) to the user.
- **MUST run `gitnexus_detect_changes()` before committing** to verify your changes only affect expected symbols and execution flows.
- **MUST warn the user** if impact analysis returns HIGH or CRITICAL risk before proceeding with edits.
- When exploring unfamiliar code, use `gitnexus_query({query: "concept"})` to find execution flows instead of grepping. It returns process-grouped results ranked by relevance.
- When you need full context on a specific symbol — callers, callees, which execution flows it participates in — use `gitnexus_context({name: "symbolName"})`.

## Never Do

- NEVER edit a function, class, or method without first running `gitnexus_impact` on it.
- NEVER ignore HIGH or CRITICAL risk warnings from impact analysis.
- NEVER rename symbols with find-and-replace — use `gitnexus_rename` which understands the call graph.
- NEVER commit changes without running `gitnexus_detect_changes()` to check affected scope.

## Resources

| Resource | Use for |
|----------|---------|
| `gitnexus://repo/Wukong/context` | Codebase overview, check index freshness |
| `gitnexus://repo/Wukong/clusters` | All functional areas |
| `gitnexus://repo/Wukong/processes` | All execution flows |
| `gitnexus://repo/Wukong/process/{name}` | Step-by-step execution trace |

## CLI

| Task | Read this skill file |
|------|---------------------|
| Understand architecture / "How does X work?" | `.claude/skills/gitnexus/gitnexus-exploring/SKILL.md` |
| Blast radius / "What breaks if I change X?" | `.claude/skills/gitnexus/gitnexus-impact-analysis/SKILL.md` |
| Trace bugs / "Why is X failing?" | `.claude/skills/gitnexus/gitnexus-debugging/SKILL.md` |
| Rename / extract / split / refactor | `.claude/skills/gitnexus/gitnexus-refactoring/SKILL.md` |
| Tools, resources, schema reference | `.claude/skills/gitnexus/gitnexus-guide/SKILL.md` |
| Index, status, clean, wiki CLI commands | `.claude/skills/gitnexus/gitnexus-cli/SKILL.md` |

<!-- gitnexus:end -->
