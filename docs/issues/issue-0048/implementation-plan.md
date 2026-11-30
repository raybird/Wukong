# Issue 48 實作計畫

建立日期：2026-11-30。驗收、涉及檔案與風險見 [README](./README.md)。

## 現況（2026-11-30，main 6e58a6e）

- `OpencodeSummarizer` 組出的 `AgentRequest` 固定 `model: None`；`memory_consolidate`、`memory_auto_maintenance` 沒有模型參數。
- CLI 在分派 `memory`、`schedule` 子命令前已把設定套進 `cfg.default_model`（`apply_settings_to_config`）；設定檔讀不到時用預設值。
- 整併工作由 `execute_job_inner` 執行，`ctx.base_config.default_model` 已可取得。
- schedulerd 啟動時讀一次設定；掃描前以 `refresh_model_settings` 重讀，讀不到就跳過掃描。自動整理分支不讀設定。
- server 與本機 backend 對 `provider/model` 寫法的模型在送 prompt 前選定；寫法不對時不切換（`parse_model_ref`）。
- 空白摘要不寫入、來源保留（`Memory::consolidate`）。

## 設計

- `OpencodeSummarizer::new(backend, model)`：`model: Option<&str>` 原樣放進 `AgentRequest.model`。
- `memory_consolidate`、`memory_auto_maintenance` 多一個 `model` 參數，傳給 summarizer。
- executor 傳 `ctx.base_config.default_model`；CLI 傳 `cfg.default_model`。
- schedulerd 的 `run_memory_maintenance`：先清 live event（維持現行順序），再以 `refresh_model_settings` 重讀設定；失敗就記警告並跳過整理。常駐與 `--once` 走同一個函式。

使用方式不變：沒有新旗標、環境變數或設定欄位。

## 實作步驟

依序執行；風險與首要驗證見 README `## 風險與首要驗證`。

### 步驟 1 — 隔離環境重現與紅燈基線

- 狀態：✅ 已完成（2026-11-30）
- 驗收：SCN-001～SCN-006 的基線
- 相依：無
- 產出：可重跑的隔離檢查腳本與紀錄（本目錄）。拋棄式容器、`--network none`、真的 OpenCode 2.3.2、本機假模型提供三個可區分的模型（OpenCode 預設、Wukong 預設 A、Wukong 預設 B）；記憶庫用臨時資料。
- 完成判準：現行版本的對話回合讓假模型收到 Wukong 預設模型（對照組，證明判準看得到模型選擇）；`memory consolidate` 讓假模型收到 OpenCode 預設模型（紅燈）。
- 證據：[isolated-check.md](./isolated-check.md)「紅燈基線」：對照組通過，SCN-001～SCN-003、SCN-005、SCN-006 失敗，SCN-004 通過。

### 步驟 2 — 摘要請求帶模型

- 狀態：✅ 已完成（2026-11-30）
- 驗收：SCN-001～SCN-004、SCN-007、SCN-008
- 相依：步驟 1
- 產出：summarize.rs、maintenance.rs、executor.rs、cli main.rs 與呼叫端的修改和測試。
- 完成判準：各路徑先有因「請求沒帶模型」而失敗的測試，修改後通過；沒設定時請求不帶模型；既有的空白摘要與整併失敗保留來源的測試照常通過。
- 證據：紅燈（2026-11-30，只接上參數、不使用模型時）`cargo test --locked -p wukong-gateway -p wukong-runtime -p wukong-scheduler -p wukong-schedulerd -p wukong-cli --no-fail-fast` exit 101：`summarizer_request_carries_the_model_as_given`、`consolidation_requests_use_the_given_model`、`maintenance_consolidate_job_uses_the_default_model`、`manual_consolidation_uses_the_default_model` 因收到 None 失敗；SCN-004、SCN-008 的對照測試通過（既有行為）。實作後同一組命令 exit 0，430 通過、0 失敗、10 忽略。commit `ad729f6`。重構檢查：無可改善項目。

### 步驟 3 — schedulerd 整理前重讀設定

- 狀態：✅ 已完成（2026-11-30）
- 驗收：SCN-005、SCN-006
- 相依：步驟 2
- 產出：schedulerd 的修改和測試。
- 完成判準：改設定後下一次整理帶新模型；設定檔損壞時不呼叫 backend、記憶不變、過期 live event 仍清除，修好後恢復；先紅後綠。
- 證據：紅燈（同上一次執行）`maintenance_reads_the_default_model_before_each_pass` 收到的模型清單是空的、`maintenance_is_skipped_while_settings_are_broken` 仍呼叫了 agent；實作後兩者通過（同一次綠燈執行）。commit `ad729f6`。

### 步驟 4 — 隔離環境綠燈

- 狀態：✅ 已完成（2026-11-30）
- 驗收：SCN-001～SCN-006
- 相依：步驟 3
- 產出：步驟 1 的腳本對修改後版本的結果紀錄。
- 完成判準：三條整併路徑讓假模型收到 Wukong 預設模型；沒設定時收到 OpenCode 預設模型；常駐 schedulerd 改設定後收到新模型；設定檔損壞時假模型沒收到摘要請求且記憶筆數不變。
- 證據：[isolated-check.md](./isolated-check.md)「修改後」：9/9 PASS。

### 步驟 5 — 文件與交付檢查

- 狀態：✅ 已完成（2026-11-30）
- 驗收：全部
- 相依：步驟 3
- 產出：CHANGELOG `[Unreleased]`、docs/memory.md、AGENTS.md 中受影響的段落；CI 三道檢查紀錄。
- 完成判準：`cargo fmt --all -- --check`、`cargo clippy --all-targets --locked -- -D warnings`、`cargo test --workspace --locked` 全部通過。
- 證據（2026-11-30，工作區內容即 commit `ad729f6`）：`cargo fmt --all -- --check` 通過；`cargo clippy --all-targets --locked -- -D warnings` 無警告；`cargo test --workspace --locked --no-fail-fast` exit 0，791 通過、0 失敗、14 忽略。CHANGELOG、docs/memory.md、AGENTS.md 已更新。未改 compose、Dockerfile、entrypoint、installer，所以沒有跑對應的腳本測試。

## 測試策略

| 驗收 | 層級 | 方式 |
|------|------|------|
| SCN-001 | runtime 整合＋隔離容器 | 記錄請求的假 backend 驗自動整併；容器內以假模型確認 |
| SCN-002 | scheduler 整合＋隔離容器 | 整併工作的 executor 測試 |
| SCN-003 | CLI 整合＋隔離容器 | 真的 `wukong` binary 搭配記錄參數的假 agent |
| SCN-004 | 同 SCN-001～SCN-003 | 沒設定時斷言請求不帶模型 |
| SCN-005、SCN-006 | schedulerd 整合＋隔離容器 | 以臨時設定檔驅動 `run_memory_maintenance` |
| SCN-007 | 與回合共用 `parse_model_ref` | 摘要請求原樣帶值的測試，加上既有的解析測試 |
| SCN-008 | CLI 整合 | 損壞的臨時設定檔，指令成功且不帶模型 |

模型是否正確以假 backend 或假模型實際收到的內容判斷，不看 Wukong 的 log（地雷 W-2、W-7）。

## 檢查清單

- [x] 修改符號前跑 GitNexus impact，提交前跑 detect_changes
- [x] 不碰正式部署 RunWuKong
- [x] 隔離驗證只用合成資料

GitNexus（2026-11-30）：`memory_consolidate`、`memory_auto_maintenance` impact 為 HIGH（直接呼叫端 executor、schedulerd 自動整理與測試；CLI 呼叫端由文字搜尋補上），`run_memory_maintenance` 為 LOW；提交前 detect_changes 為 high，受影響流程限於記憶整理與其測試。
