# 審查報告

- 範圍：完整交付範圍（第一次審查，審查日期 2026-11-30）
- Reviewed BASE SHA：6e58a6e8e198541cdf1e3869c51e49b070564a8a
- Reviewed HEAD SHA：605d4489b64fd9851ea1d474a3bd385da5bbbd2d
- Reviewed patch-id：0a360b3fd0ca49e018d5c3db1b8e74693cca9cca（以 `git diff BASE HEAD | git patch-id --stable` 重算相符）
- 獨立 reviewer：Claude Code 獨立 reviewer subagent（模型 claude-sonnet-5-5），未參與本 issue 的實作
- 核准基線：0ed74e8（README 已回填）
- 風險：High（記憶內容送往哪個模型；整併後清除來源記憶）

## 問題與風險

### MUST FIX

無。

### SHOULD FIX

#### SF-1 純 CLI backend 的標題請求仍把整併內容送到沒選的模型（需決策）

- 位置：`crates/wukong-gateway/src/backend.rs:182`（`assemble_argv` 不帶 `--title`）、`crates/wukong-gateway/src/backend.rs:585`；對照 `crates/wukong-gateway/src/opencode_server.rs:361`（server 與本機 backend 建 session 時固定帶 `title: "Wukong"`）。
- 實測（reviewer 隔離探測，假 provider 內放一個 `family: claude-haiku` 的模型 `wk-small`，預設模型 `wk-a`）：
  - `WUKONG_AGENT_CMD="opencode run --standalone"` 執行 `memory consolidate`：摘要請求用 `wk-a`，另有一個 OpenCode 的標題請求（system 開頭 `You name conversations…`）帶著完整的整併 prompt 送到 `wk-small`。
  - v0.26.0 binary 相同（摘要走 `dflt`，標題走 `wk-small`）；同一命令的對話回合也會送到 `wk-a` 與 `wk-small`。
  - 本機按需 backend 與 server backend：整併期間只有一個請求，只到 `wk-a`。
  - 命令加上 `--title Wukong` 後，只剩 `wk-a` 一個請求。
  - 映像內 OpenCode 2.3.2 的選擇順序：標題 agent 自己設定的模型，否則同一 provider 的小模型（家族 `gpt-luna`、`gemini-flash-lite`、`gemini-flash`、`claude-haiku`），否則 session 的模型。
- 影響：只在純 CLI backend（命令帶額外 run 旗標或自訂寫法，`docs/docker.md` 有記載的路徑），且所選 provider 有上述家族的模型時發生；送往同一個 provider 的另一個模型。這是既有行為、本 diff 沒有引入也沒有加重，SCN-001～SCN-003 指的摘要請求確實使用設定模型，預設部署不受影響，所以不列 MUST FIX。但它落在 README 宣告的最大風險「記憶內容仍送到沒選的模型」上，文件目前沒有揭露。
- 待決問題：純 CLI backend 的標題請求是否接受。
- 可選做法：
  1. 接受，記入 README `## 待確認事項`（記帳區段，不影響 PASS）並在 PR 揭露。
  2. 同 1，另開追蹤 issue 處理（回合與整併一起看）。
  3. 本次就修：整併這類一次性請求讓 CLI backend 帶 `--title`。需要新增行為的核准與重新審查。
- reviewer 建議：2。回合本來就有同樣行為，屬獨立議題，不必擋本次修正。

#### SF-2 SCN-006 的 `--once` 判準與「記一行警告」沒有自動斷言

- 位置：`docs/issues/issue-0048/probe.py:198-200`。
- `wukong-schedulerd --once` 以 `capture_output=True` 執行後丟棄結果，不看 exit code 與 stderr；判準只有「沒收到摘要請求、候選筆數不變」。若 `--once` 遇到損壞設定直接以錯誤結束，或根本沒走到整理，這一項仍會 PASS。
- SCN-006 的「log 記一行警告」在 probe 與 Rust 測試都沒有斷言；目前的依據是 `isolated-check.md` 標為「僅供參考，不作判準」的常駐模式 log。
- 判定：屬證據持久力，不是本次的假綠燈。紅燈基線上這項確實因送出摘要請求而失敗；`maintenance_is_skipped_while_settings_are_broken` 對回傳值 `unwrap`；reviewer 另跑 `--once` 損壞設定，得到 exit 0、一行 `warning: memory maintenance skipped, settings reload failed: …`、候選 2→2、無摘要請求。
- 建議：斷言 `returncode == 0` 與 stderr 含 `memory maintenance skipped`，常駐段落斷言 `DAEMON_LOG` 含同一字串。改 `probe.py` 會讓本次 PASS 失效，要不要在本分支改由協調者先告知使用者；也可併入日後的修正。

#### SF-3 TBD-2 的敘述只對 server 與本機 backend 成立

- 位置：`docs/issues/issue-0048/README.md:131`。
- TBD-2 寫「預設模型寫法錯誤時，整併由 OpenCode 預設模型處理」。實測預設模型 `wk-a`（缺 provider 前綴）：
  - 本機與 server backend：由 OpenCode 預設模型處理，符合敘述。
  - 純 CLI backend：整併失敗（`Invalid model reference: wk-a`），來源保留。v0.26.0 在同一條件下整併成功（走 OpenCode 預設模型）。
  - 純 CLI backend 的對話回合同樣失敗，所以符合 SCN-007「結果與對話回合相同」與第 2 題決定，不是缺陷。
- 影響：這類使用者（純 CLI 加寫錯的預設模型）升級後自動整併會每輪失敗，PR 若照抄 TBD-2 會漏掉這點。
- 建議：保留原狀態，只把敘述限定為 server 與本機 backend，並註明純 CLI backend 會失敗、保留來源（待確認事項屬記帳區段），PR 一併揭露。

### NICE TO HAVE

- N-1 `docs/issues/issue-0048/isolated-check.md:38`：建置命令漏記 `CARGO_PROFILE_DEV_DEBUG=0`。照文件命令兩次乾淨建置得到 `168a1793…`／`f7706dfd…`（約 118 MB 的 `wukong`）；加上該變數後得到與文件完全相同的 `85d9946d…`／`9eb90e22…`。證據本身成立，只是重現步驟不完整。
- N-2 `docs/issues/issue-0048/implementation-plan.md:79`：測試策略寫 SCN-004 在三條路徑「斷言請求不帶模型」，實際只有 summarizer、`memory_consolidate` 與 CLI 有不帶模型的斷言，自動整理與排程整併工作沒有專屬案例（`probe.py:143` 也只跑 CLI）。兩者是同一個 `cfg.default_model.as_deref()` 傳遞，移除模型由既有測試 `model_settings_follow_changes_and_removal_without_restart` 守住，reviewer 端到端實測兩條路徑都到 OpenCode 預設模型。可各補一個 `None` 案例。
- N-3 `crates/wukong-schedulerd/src/main.rs:204`：AGENTS.md 寫「記憶維護關閉時不讀」，拿掉 `if policy.enabled` 後測試仍全綠。失敗後果只是關閉維護時多一行警告。
- N-4 `crates/wukong-cli/tests/consolidate_model.rs:15-40,67` 與 `crates/wukong-schedulerd/src/main.rs:763-810`：假 agent 的 shell 腳本字串、`--model` 取值與造兩筆事件的步驟在兩個 crate 各寫一份。只在測試、跨 crate，現在抽共用不划算，再出現第三處時再處理。

## 已查核維度

### 驗收與證據

| 編號 | 證據 | 結論 |
|---|---|---|
| SCN-001 | `consolidation_requests_use_the_given_model`、`maintenance_reads_the_default_model_before_each_pass`、既有 `auto_maintenance_consolidates_all_scopes_and_prunes_only_folded_sources`（清除來源、保留 Decision）；probe 重跑紅 `dflt`→綠 `wk-a` | 成立 |
| SCN-002 | `maintenance_consolidate_job_uses_the_default_model`；probe 手動 trigger 紅→綠；reviewer 另驗到期執行（`--once`，`wk-b`） | 成立 |
| SCN-003 | `manual_consolidation_uses_the_default_model`（真 binary）；probe 紅→綠 | 成立 |
| SCN-004 | summarizer 與 runtime 的 `None` 斷言、`manual_consolidation_without_a_default_model_names_none`、probe CLI；reviewer 另驗自動整理、到期工作、常駐中移除模型、設定檔不存在、空白字串，皆到 `dflt` | 成立（見 N-2） |
| SCN-005 | `maintenance_reads_the_default_model_before_each_pass`；probe 紅→綠。probe 的 `--tick-secs 3600` 讓期間沒有掃描分支代為重讀，判準確實量到整理路徑 | 成立 |
| SCN-006 | `maintenance_is_skipped_while_settings_are_broken`（不呼叫 agent、候選不變、live event 清理、修好恢復）；probe 三項；reviewer 另驗 `--once` 警告與空檔 | 成立（見 SF-2） |
| SCN-007 | `summarizer_request_carries_the_model_as_given`、既有 `parse_model_ref` 測試；reviewer 實測本機與 server 到 `dflt`、純 CLI 與回合同樣報錯 | 成立（見 SF-3） |
| SCN-008 | `manual_consolidation_with_broken_settings_behaves_like_a_turn`；程式上 CLI 沿用 `unwrap_or_default` | 成立 |

核准與規格：`git diff 0ed74e8 605d448 -- README.md` 只有核准 commit 回填與狀態欄，Gherkin 沒有修訂。核准表八列與 Scenario 集合一致。平台 issue #48 內文（唯讀查詢）記有授權原話「開 issue」與相同的三條路徑範圍；逐題確認第 1～3 題的對話本身無法獨立查證，依 README 紀錄。平台內文的「部署驗證」依第 3 題改為隔離容器驗收，PR 要揭露。

實作者宣稱的核對（以下由 reviewer 重跑或向產物查證）：

- `cargo fmt --all -- --check`：exit 0。
- `cargo clippy --all-targets --locked -- -D warnings`：在乾淨的審查 worktree（605d448）執行，workspace crate 重新檢查，exit 0。
- `cargo test --workspace --locked --no-fail-fast`：791 通過、0 失敗、14 忽略，與宣稱相符。
- 五個 crate 的子集：430 通過、0 失敗、10 忽略，與宣稱相符。
- 紅燈：summarizer 改回 `model: None` 並拿掉 schedulerd 重讀後，恰好宣稱的六個測試失敗。
- `probe.sh` 基線：2/9、exit 1，各項 observed 值與紀錄相同；image ID 9d6d8a19d1eb 與兩個內建 binary 的 SHA-256 相符；`git diff v0.26.0 0ed74e8 -- crates scripts Cargo.toml Cargo.lock Dockerfile` 無差異。
- `probe.sh` 修改後：以既有建置目錄執行 9/9、exit 0；該目錄 binary 可由 605d448 的原始碼逐位元重建（見 N-1），`ad729f6..605d448` 只有 issue 文件變動。
- `probe.py` 自 fd459a1 以來只改開頭印出的版本資訊，檢查項目與判準未變。

### 反向驗證（改程式後跑五個 crate 的測試）

| 改法 | 失敗的測試 |
|---|---|
| 排程 executor 傳 `None` | `maintenance_consolidate_job_uses_the_default_model` |
| CLI 傳 `None` | `manual_consolidation_uses_the_default_model` |
| 設定壞掉只警告、沿用舊模型繼續 | `maintenance_is_skipped_while_settings_are_broken` |
| 重讀與跳過移到 live event 清理之前 | `maintenance_is_skipped_while_settings_are_broken` |
| 只在沒有模型時重讀 | schedulerd 兩個新測試 |
| `run_once` 收到 `None` | schedulerd 兩個新測試 |
| `maintain_scope` 傳 `None` | runtime 一個、schedulerd 兩個 |
| 重讀時忽略「模型被移除」 | `model_settings_follow_changes_and_removal_without_restart` |
| 記憶維護關閉時也重讀 | 無（N-3） |

新測試的期望值都是字面值或假 backend／假 agent 實際收到的參數，沒有以實作同一算式重算；沒設定與損壞設定的 CLI 對照案例會先斷言候選歸零，agent 沒被呼叫時不會空過。

### 相關失敗面

呼叫路徑盤點（全 repo 搜尋）：`OpencodeSummarizer` 只由 `maintenance.rs` 建立；`Memory::consolidate` 在產品程式只由這兩個入口呼叫；`memory_consolidate` 的呼叫端是 scheduler executor 與 CLI `memory consolidate`；`memory_auto_maintenance` 的呼叫端是 schedulerd。排程的手動 trigger（CLI）與到期執行（schedulerd）共用 executor。`wukong-web`、`wukong-telegram`、`wukong-memoryd` 沒有整併入口。與 issue 文件的三條路徑一致。

下列為 reviewer 在拋棄式容器（`--network none`、OpenCode 2.3.2、假模型、合成資料、605d448 的 binary）的實測，以假模型收到的請求與記憶庫筆數判斷：

| 輸入／狀態 | 預期 | 實測（本機／純 CLI／server） | 判定 |
|---|---|---|---|
| 模型不存在、provider 不存在 | 失敗、不退回其他模型、來源保留 | 本機兩種、CLI 與 server 驗不存在模型：`provider.no-route`，零請求，候選 2→2 | 通過 |
| 上游 410 | 同上 | 三種 backend：只有所選模型收到請求，回報模型已下架，候選 2→2 | 通過 |
| 模型回空白 | 不寫摘要、來源保留 | 本機與 server：`blank summary`，候選 2→2 | 通過 |
| 缺 provider 前綴 | 與回合相同 | 本機、server 到 `dflt`；CLI 整併與回合都報錯 | 通過（SF-3） |
| 前後空白／全空白 | 修剪／視為未設定 | `wk-b`／`dflt` | 通過 |
| AGENT_CMD 帶 `--model`、設定另有預設 | 用設定值（同回合） | `wk-a` | 通過 |
| 設定檔空檔（Web 以非原子寫入存檔時可能讀到） | 跳過本輪、常駐不中斷 | 無摘要請求、候選不變、行程存活 | 通過 |
| 常駐中移除預設模型 | 不沿用舊模型 | `dflt` | 通過 |
| `--once` 損壞設定 | 跳過自動整理並警告 | exit 0、警告一行、候選不變 | 通過 |
| 摘要以外的輔助請求 | 不把內容送到別的模型 | 本機、server 無輔助請求；純 CLI 有標題請求 | SF-1 |

多批次中途失敗：已成功的批次標記完成、其餘保留，這段邏輯本次未改。`Memory::consolidate` 的空白摘要防護與單一 scope 失敗隔離有既有測試，重跑通過。

### 需求、架構、安全、品質

- 需求：diff 對應 SCN-001～SCN-008，沒有新增旗標、設定欄位或超出範圍的行為。CHANGELOG、`docs/memory.md`、AGENTS.md 的敘述與程式相符。
- 架構：模型由呼叫端以 `Option<&str>` 往下傳，沿既有相依方向（cli、scheduler、schedulerd → runtime → gateway → memory），沒有反向相依，記憶層仍不知道 LLM。
- 安全與資料：本機與 server backend 在送 prompt 前選模型，選擇失敗就中止，不退回預設模型；失敗路徑不清除來源。設定讀不到時 schedulerd 不整理。剩餘的送出路徑見 SF-1 與 TBD-3。
- 品質與簡化：production 改動約十餘行，重用 `refresh_model_settings`，沒有新抽象。`run_memory_maintenance` 與 `auto_maintenance::run_once` 各檢查一次 `enabled`，用途不同（是否讀設定／是否整理），可接受。跨檔重複只在測試（N-4）。

## 豁免、待確認與限制

- Gate 豁免：無。
- TBD-1（待確認，維持原狀）：`compact_session` 是 session 壓縮，不寫入也不清除記憶，不影響本次交付。覆核時看到：產品程式唯一呼叫端是 CLI REPL 的 `/compact`（`crates/wukong-cli/src/command.rs`，有傳預設模型，server backend 忽略）；傳 `None` 的 `run_turn_session_passthrough`（TBD-1 所說的對話路徑）目前只有測試呼叫。之後查這一項時可用。
- TBD-2（不影響本次交付，維持原狀）：結論成立，敘述範圍見 SF-3。
- TBD-3（不影響本次交付，維持原狀）：屬實。`--once` 啟動時 `unwrap_or_default`，到期的整併工作在損壞設定下不帶模型執行；兩份 compose 都以常駐模式啟動，`scripts/` 與頂層文件沒有使用 `--once`；常駐掃描分支讀不到設定就 `continue`。另外 CLI 手動 `schedule trigger` 在損壞設定下同樣不帶模型，符合第 1 題「CLI 手動指令與回合相同」。
- 既有行為、不在本次範圍：三種 backend 的整併請求都以 OpenCode 預設 agent 執行且帶工具定義（實測 12～13 個），記憶內容原樣放進 prompt。本次沒有改 `agent: None`（`crates/wukong-gateway/src/summarize.rs:38`）。若要讓整併改用無工具的 agent，建議另開 issue。
- 限制：只用假 provider 驗模型選擇，沒有驗真實模型的摘要品質與真實 provider 目錄下的行為；server backend 是同一容器內啟動 `opencode serve`，不是 compose 拓撲；實作者的 GitNexus impact／detect_changes 宣稱沒有重跑；正式部署依核准不列驗收，沒有查核。reviewer 查 baseline 設定時有一個命令順帶指到正式部署目錄的 `.env`，被權限檢查拒絕、沒有讀到任何內容，之後只查 repo 內檔案。
- 清理：審查 worktree `~/.cache/wukong-issue48-review` 與 reviewer 自建的建置目錄已移除，容器皆以 `--rm` 結束；實作者的 `~/.cache/wukong-issue48-target` 保留。

## 流程判定

PASS

PASS 只適用於上列 Reviewed HEAD SHA；之後提交 README 記帳區段與本報告以外的檔案會讓它失效，提交前先告知使用者（review-evidence.md「審查之後的提交」）。
