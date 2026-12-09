# 審查報告
- 範圍：完整交付範圍
- Reviewed BASE SHA：54020478af3e7ae498ea75b70b20b4e062991004
- Reviewed HEAD SHA：e4572c927595fbb51d00e7ddc344b393e1396928
- Reviewed patch-id：ecbc5063afef8b1e50feb6e2d8d05aa3ba3e51a9
- 獨立 reviewer：Claude Code general-purpose subagent（非實作者，也不是 review-fdb04bf、review-9daf23a 的 reviewer session）
- 增量覆審：上一份報告 review-9daf23a.md，增量範圍 9daf23a..e4572c9（處理 review-9daf23a 建議後的覆審：S-1 餘缺、N-6 修正）

審查日期：2026-12-09。增量覆審的三個條件都成立：review-9daf23a.md 綁定 9daf23a、記完整範圍；9daf23a 是 e4572c9 的祖先（`git log 9daf23a..e4572c9` 只有 c947998、e4572c9 兩個非 merge 提交，沒有改寫歷史）；`git merge-base main HEAD` 仍是 5402047。patch-id 由 `git diff 5402047 e4572c9 | git patch-id --stable` 重算，與協調者提供的值相同。Gherkin 區塊從核准 commit 707737c 到 e4572c9 沒有變動：兩版 README 的 gherkin fence 內容 md5 都是 `0535fbf5…`，`git diff 707737c e4572c9 -- README.md` 的四個 hunk 只落在 `## 現況`、`## 涉及檔案`、`**核准 commit**` 那一行與 `## 待確認事項`。

## 問題與風險

### MUST FIX

無。

### SHOULD FIX

無。

### NICE TO HAVE

無。

## 已查核維度

### 選了修正的建議逐項確認

| 項目 | 使用者決定（TBD-6） | 本輪查核 | 結論 |
|---|---|---|---|
| S-1（續） | 修正 | `scripts/test-memoria-runtime.sh:4-10` 的檔頭改成：1.x 的 better-sqlite3 是 ABI 專屬 prebuild、不合時死在 NODE_MODULE_VERSION；2.x 用 node:sqlite，helper 的原生模組是 N-API，實測可跨 Node 大版本（review-fdb04bf S-1），只驗證相同版本。`scripts/test-release-image.sh:183-189` 的 `check_memoria_node_major` 註解，以及 `:205-208` 的 fail 訊息，都改成「runtime 為 overlay 宣告的 Node 建置，只驗證相同版本」，不再說 2.x 會 NODE_MODULE_VERSION。全 repo 用 `grep NODE_MODULE_VERSION\|better-sqlite3` 掃過（issue 目錄除外）：剩下的都是把這個錯誤歸給 1.x 的正確敘述（compose:68、runtime Dockerfile:16-34、docker.md:53、.env.example:134、AGENTS.md:315、測試第 6 段註解），以及 CHANGELOG 舊版條目（歷史紀錄，不改）。檢查邏輯沒有變：把函式抽出來，以 `v24.11.1`、`v18.20.4`、`v26.0.0` 呼叫，分別回 rc=0、rc=1、rc=1，fail 訊息的反斜線續行串接正確（`… only a matching pair is verified. Update the overlay default and re-run scripts/test-memoria-runtime.sh.`） | 已修好 |
| N-6 | 修正 | `scripts/test-memoria-runtime.sh:172-178`：判準由「沒有 WARNING」改成「沒有 WARNING 而且有 `nothing new`」，fail 訊息同步改寫。本輪對照組在臨時 volume 上取得真實輸出：正常重跑（`done: nothing new; 5 entities already current …`）新舊判準都通過；未初始化的 MEMORIA_HOME（`❌ 執行失敗: sessions.db not found`）與 `MEMORIA_PKG_DIR` 指錯（node 拋例外）兩種第二次同步失敗，舊判準都通過、新判準都失敗。`nothing new` 只由 `memoria-vector-sync.sh:53` 在 `embedded=0` 且 `unchanged>0` 時印出；其他路徑（`no bridge payload produced — nothing to embed`、WARNING、`entities embedded`）都不含這個字串，第一次同步與 `memoria remember` 的輸出都導到 /dev/null，所以不會被別的輸出誤中 | 已修好 |
| N-7 | 不修（追蹤：無） | 本輪不查核，依使用者決定 | 依決定處理 |

### 增量範圍每個變動檔案的結論

| 檔案 | 結論 |
|---|---|
| `scripts/test-memoria-runtime.sh` | 正確。檔頭只改註解；N-6 判準有真實輸出的對照組（見上），在新 HEAD 重跑通過。`pass` 的文字仍是「does not warn」，與新判準相比少說了一半，不影響判定 |
| `scripts/test-release-image.sh` | 正確。只改註解與 fail 訊息文字，檢查邏輯不變（漂移時仍 rc=1）；all 與 smoke 在新 HEAD 都 exit 0 |
| `docs/issues/issue-0051/README.md` | c947998 把 `**現行 review**` 改成 review-9daf23a.md；e4572c9 新增 TBD-6，狀態欄有日期、決定與「追蹤：無」的理由，整列不含 `<`，格式符合 docs/AGENTS.md「待確認事項」。`## 現況` 位在 `## 概述` 之後。Gherkin 沒有改動。`**狀態**` 仍是「待實作」（與上一輪相同，屬記帳欄位，可在之後的記帳提交更新） |
| `docs/issues/issue-0051/implementation-plan.md` | 新增步驟 7。產出清單與實際 diff 相符；證據（對照、21 項、release-image all 與 smoke）與本輪重現的結果一致 |
| `docs/issues/issue-0051/review-9daf23a.md` | 上一份報告原文保存，不審內容 |

### 重新查核的項目與理由

- SCN-003：`test-memoria-runtime.sh` 的重跑同步判準變了，所以在新 HEAD 整支重跑（21 項全過）。先確認本機 `wukong-memoria-runtime:2.0.0-node24` 映像裡的 `memoria-vector-sync`、`publish.sh`、wrapper 與 HEAD 的 `docker/memoria-runtime/` 逐位元組相同，所以測到的是 HEAD 的 vector-sync。
- SCN-004、SCN-005：同一支腳本，一併重跑，第 6 段三組 1.x 組合與舊標記重新發佈都通過。
- SCN-001 與發版鏈：`test-release-image.sh` 改了，所以重跑 all 與 `smoke wukong-issue51-release:local`；`check_memoria_node_major` 另以抽出的函式驗證漂移時仍會紅。
- 沿用的結論：`docker/`、Dockerfile、compose、`.env.example`、docs、AGENTS.md、`test-docker-runtime.sh` 與發版鏈其他腳本在 9daf23a..e4572c9 都沒有變動（`git diff --stat 9daf23a e4572c9` 只列出五個檔），增量也沒有改到它們依賴的東西，所以 SCN-002 與 M-1、M-2、M-3、S-2、N-1、N-2、N-5 的結論沿用 review-9daf23a。`test-docker-runtime.sh`、`test-release-workflow.sh`、`test-release-manifest.sh`、`test-installer-upgrade.sh` 沒有重跑，理由同上（增量沒有碰到它們檢查的檔案）。

### 驗收與證據（本輪）

| Scenario | 本輪查核 | 結論 |
|---|---|---|
| SCN-001 | `test-release-image.sh smoke wukong-issue51-release:local` exit 0 | 成立 |
| SCN-002 | 沿用 review-9daf23a | 成立 |
| SCN-003 | `test-memoria-runtime.sh` 21 項全過，含加強後的重跑同步、`route_mode=hybrid_vector`、WAL | 成立 |
| SCN-004 | 第 6 段 `24:1.28.1`、`18:1.28.1`、`24:v1.28.1` 都在建置時以訊息拒絕 | 成立 |
| SCN-005 | 標記 `2.0.0-node24`；舊格式標記 `2.0.0` 會重新發佈 | 成立 |

### 相關失敗面（本輪新增或改變的列）

| 輸入／狀態 | 預期 | 覆蓋 | 判定 |
|---|---|---|---|
| 第二次同步整個失敗、沒有印 WARNING（資料庫不存在、套件路徑錯） | 測試紅燈 | 本輪以真實輸出套用新判準：FAIL；舊判準：PASS | 成立（N-6 已修） |
| 第二次同步沒有新資料 | 測試通過 | 自動化，本輪實跑 | 成立 |
| 發版映像與 overlay 的 Node 大版本不同 | 發版檢查紅燈，訊息正確 | 抽出函式以 18、26 實測 rc=1 | 成立 |

### 需求、架構、安全、品質（本輪）

- 需求：修正範圍與 TBD-6 的使用者決定一致，沒有超出範圍的改動。
- 架構與安全：只改測試腳本的判準、註解與訊息，沒有產品程式、權限或網路面的變更。
- 品質：N-6 的修法是最小改動（多一個正向比對），沒有新的假綠燈；S-1 的敘述與 docker.md、AGENTS.md 已改好的寫法一致，達成「只有一份真相」。
- 其餘沿用 review-9daf23a.md

### 豁免、待確認與限制（本輪新增的）

- 沒有新的 Gate 豁免。
- TBD-6（已解決，N-7 不修、追蹤：無）的結論合理。
- 限制：CI 的 cargo 三道沒有跑（增量沒有 Rust 變更）。N-6 的對照沒有把舊判準放回腳本整支重跑，而是取兩種真實失敗輸出，套用與腳本相同的 grep 判準比對。

### reviewer 執行過的命令（摘要）

- `git rev-parse HEAD`、`git merge-base main HEAD`、`git diff 5402047 e4572c9 | git patch-id --stable` → `ecbc5063…`（相符）；`git diff --stat 9daf23a e4572c9`；707737c 與 e4572c9 的 gherkin fence md5 比對、README hunk 位置
- `bash -n scripts/test-memoria-runtime.sh`、`bash -n scripts/test-release-image.sh` → 都通過
- `docker run --entrypoint cat wukong-memoria-runtime:2.0.0-node24 …` 與 HEAD 的 vector-sync.sh、publish.sh、memoria-wrapper.sh 逐一 diff → 相同
- `bash scripts/test-memoria-runtime.sh "" wukong-issue51-release:local` → 21 項 ✓，`all checks passed`，EXIT=0
- `bash scripts/test-release-image.sh` → `release image checks passed`，exit 0；`bash scripts/test-release-image.sh smoke wukong-issue51-release:local` → exit 0
- 抽出 `check_memoria_node_major`（連同 `fail`）在暫存目錄執行，`v24.11.1` rc=0、`v18.20.4` 與 `v26.0.0` rc=1
- N-6 對照：建立臨時 volume `rv51r-{rt,data,empty}-1439953`，發佈 runtime，在 `wukong-issue51-release:local` 取得正常重跑、未初始化 MEMORIA_HOME、`MEMORIA_PKG_DIR=/nonexistent` 三種輸出，分別套用新舊判準
- 全 repo `grep -rn "NODE_MODULE_VERSION\|better-sqlite3"` 檢查 S-1 有無殘留
- 臨時 volume 都已刪除；沒有碰正式部署的容器或 RunWuKong，沒有刪除既有映像，也沒有改追蹤檔案（本報告除外）

## 流程判定
PASS

PASS 只適用於上列 Reviewed HEAD SHA；之後提交 README 記帳區段與本報告以外的檔案會讓它失效，提交前先告知使用者（review-evidence.md「審查之後的提交」）。
