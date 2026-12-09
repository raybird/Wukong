# 審查報告
- 範圍：完整交付範圍
- Reviewed BASE SHA：54020478af3e7ae498ea75b70b20b4e062991004
- Reviewed HEAD SHA：9daf23a3c2af6ab5dfffc695d73076a1cbc59705
- Reviewed patch-id：322932aa77da850b5639e65d438e95224201858e
- 獨立 reviewer：Claude Code general-purpose subagent（非實作者，也不是 review-fdb04bf 的 reviewer session）
- 增量覆審：上一份報告 review-fdb04bf.md，增量範圍 fdb04bf..9daf23a

審查日期：2026-12-09。增量覆審的三個條件都成立：review-fdb04bf.md 綁定 fdb04bf、記完整範圍；fdb04bf 是 9daf23a 的祖先（`git log 5402047..9daf23a` 線性，沒有改寫歷史）；`git merge-base main HEAD` 仍是 5402047。patch-id 由 `git diff 5402047 9daf23a | git patch-id --stable` 重算，與協調者提供的值相同。增量範圍有兩個提交：1d2bbc1 只新增 review-fdb04bf.md 並在 README 加 `## 現況`、回填核准 commit；9daf23a 是修正。Gherkin 區塊從 707737c 到 9daf23a 沒有變動：兩版 README 的 gherkin fence 內容 md5 相同（`0535fbf5…`），`git diff 707737c 9daf23a -- README.md` 的四個 hunk 只落在 `## 現況`、`## 涉及檔案`、`**核准 commit**` 那一行與 `## 待確認事項`。

## 問題與風險

### MUST FIX

無。

### SHOULD FIX

- **S-1（續）S-1 沒有改完：上一份報告點名的兩支測試腳本註解，以及一則失敗訊息，仍寫著「2.x 換 Node 會死在 NODE_MODULE_VERSION」**（`scripts/test-memoria-runtime.sh:4-8`、`scripts/test-release-image.sh:183-190`、`scripts/test-release-image.sh:206-209`）。
  - review-fdb04bf S-1 列了這兩處（「既有、未更新的註解 `scripts/test-memoria-runtime.sh:3-8`、`scripts/test-release-image.sh:185-187`」），使用者決定修正。9daf23a 改了 `.env.example`、compose、runtime Dockerfile、docker.md、AGENTS.md，但沒有改這兩支腳本。implementation-plan.md 步驟 6 的產出清單本來就沒列這兩支腳本，所以不算不實回報，只是沒有做完。
  - 現況：`test-memoria-runtime.sh` 的檔頭還寫「the runtime image bundles better-sqlite3 and onnxruntime as ABI-specific native modules … it surfaces as NODE_MODULE_VERSION」（2.x 根本沒有 better-sqlite3）。`test-release-image.sh` 的 `check_memoria_node_major` 註解與 `fail` 訊息（「The Memoria overlay's native modules are built for the latter and will fail with NODE_MODULE_VERSION」）也一樣。那則訊息是會印給發版者看的文字。
  - 影響：檢查本身仍然正確（Node 大版本漂移照樣會紅），只是理由寫錯，會讓維護者以為 2.x 有 ABI 風險。沒有測試會因為這些文字紅燈（根目錄 AGENTS.md「驗證紀律」第一條）。
  - 建議：照 9daf23a 在其他檔案的寫法改：只有 1.x 是 ABI 專屬；2.x 的 helper 是 N-API，實測跨大版本可用，但只驗證相同版本，所以仍要求兩者一致。屬於可讀性問題，不阻擋 PASS。但這兩支腳本不在 README 記帳區段內，PASS 之後再改會讓 PASS 失效（review-evidence.md「審查之後的提交」），要不要現在修由協調者與使用者決定。

### NICE TO HAVE

- **N-6 「重跑同步不警告」只斷言沒有 WARNING，第二次同步整個失敗時也會通過**（`scripts/test-memoria-runtime.sh:165-174`）。指令以 `|| true` 收尾，判準是 `! grep -q WARNING`。例如 `memoria-vector-sync` 在 index build 或 payload 階段失敗、沒有印出 WARNING，這項照樣通過。第 3 段已經先證明第一次同步會寫入，所以實際風險低。可以改成正向比對 `nothing new`（9daf23a 的 vector-sync 在這種情況一定會印這句，本次實測輸出 `done: nothing new; 5 entities already current in …`）。
- **N-7 apt 檢查的殘留盲點**（`scripts/test-docker-runtime.sh:323-324`）：`nodejs;`（後面直接接 `;`）、`npm=9.2.0~ds1-1` 這種釘版本寫法，以及接續區塊中間夾了 `#` 註解行，都抓不到（本次以合成 Dockerfile 實測）。兩個 Dockerfile 目前都不用這些寫法，最可能發生的回歸（把 `nodejs npm` 加回套件清單）抓得到，所以只記錄，不建議為此把正規式改複雜。

## 已查核維度

### 上一份報告各項的修正確認

| 項目 | 使用者決定 | 本輪查核 | 結論 |
|---|---|---|---|
| M-1（需決策） | 一律拒絕 1.x、升級注意補 NODE_MAJOR=18、加 Node 18 + 1.x 測試 | `docker/memoria-runtime/Dockerfile:31-37` 不再看 `node -p`，大版本小於 2 一律 `exit 1`，訊息也提到 `WUKONG_MEMORIA_NODE_MAJOR`。把 RUN 本體抽出來，在 `node:24-bookworm-slim` 的 dash 逐一執行：`1`、`v1.28.1`、`1.28.1`、`0.9.0`、`1.x`、`01.2.0` 回 rc=1；`10.0.0`、`2.0.0`、`2.0.0-rc.1`、`latest`、空字串回 rc=0。測試第 6 段 `24:1.28.1`、`18:1.28.1`、`24:v1.28.1` 三組在新 HEAD 都通過（見下方輸出）。CHANGELOG:16-17、installation.md:56、.env.example、docker.md、AGENTS.md 都補了 NODE_MAJOR=18 要刪的說明 | 已修好 |
| M-2 | 修正 | 判準改成 `^#[0-9]+ [0-9]+\.[0-9]+ .*Set WUKONG_MEMORIA_VERSION`，只比對程序輸出行。本輪自己做對照組：用 HEAD 的 guard 原文組最小 Dockerfile，後面接 `RUN … false` 模擬建置失敗。guard 有效時新判準 PASS；guard 改成 `-lt 0` 時新判準 FAIL，舊判準仍 PASS。BuildKit 印出的 RUN 原文行（`#5 [2/3] RUN major=…`）、錯誤摘要（`0.087 Set …`）、Dockerfile 片段（`   8 \| >>> echo "Set …`）都不符合 `#N 秒數` 的開頭 | 已修好 |
| M-3 | 修正 | 本輪把新正規式（先併接續行、`[^&#]*`）套到 `git show 5402047:Dockerfile`、`5402047:Dockerfile.release`，兩個都 HIT；套到 9daf23a 的兩個檔都 clean。另外用合成檔確認 `&& npm install -g` 不會誤報、`nodejs-doc` 不會誤報、同一行 `apt-get install -y nodejs` 與獨立接續行上的 `npm` 都抓得到。盲點見 N-7 | 已修好 |
| S-1 | 修正 | `.env.example:137-141`、`docker-compose.memoria.yml:66-70`、runtime Dockerfile:10-17、docs/docker.md:56-57、AGENTS.md:315 都改成「2.x 是 N-API、實測可跨版本、只驗證相同版本」，與上一份報告的實測相符。上一份報告點名的兩支測試腳本沒有改 | **部分修好（S-1（續））** |
| S-2 | 修正 | `memoria-vector-sync.sh:47-57`：`embedded` 讀得到且等於 0、`unchanged` 大於 0 時印 nothing new 並 exit 0，其餘照舊。本輪把那段抽出來，餵合成的 ingest 輸出：`embedded:0,unchanged:0`、只有 `embedded:0`、`unchanged:"x"`、`ok:false`、空字串、`garbage` 都仍然 WARNING；`embedded:0,unchanged:5` 是 nothing new；`embedded:3` 是 done。issue-7 的防護沒有變弱。在臨時 volume 上實跑三次：`embedded:5` → done；`embedded:0,unchanged:5` → `done: nothing new; 5 entities already current`；新增一筆後 `embedded:4,unchanged:5` → done | 已修好 |
| N-1 | 隨 M-1 涵蓋 | `1`、`v1.28.1` 現在都會被拒絕（見 M-1 列）。`~1.28`、`^1.28.1`、`=1.28.1`、`>=1`、`V1.28.1` 會通過 guard，但都到不了 npm 安裝那一步：前四個含 docker tag 不允許的字元，compose 的 `image: …:${WUKONG_MEMORIA_VERSION}-node…` 會以 `invalid reference format` 失敗（本輪以 `docker build -t 'x:~1.28-node24'` 確認）；`V1.28.1` 被 npm-package-arg 解析成 dist-tag，而 registry 只有 `latest: 2.0.0` 一個 dist-tag。所以 SCN-004「agent 不會掛著 Node 18 的 runtime 啟動」在這些輸入下也成立 | 已涵蓋 |
| N-2 | 修正 | `test-memoria-runtime.sh:101-112`：在 volume 寫入舊格式標記 `2.0.0`，再發佈，確認 log 有 `publishing`，而且標記變回 `2.0.0-node24`。`already published` 不含 `publishing`，所以判準有鑑別力。publish.sh 如果改成只比對前綴，就會走 already published 而紅燈。先存輸出再 grep，避開 SIGPIPE，寫法正確 | 已修好 |
| N-3、N-4 | 不修，記入 TBD-5，在 PR 揭露 | TBD-5 的狀態欄有日期、追蹤：無與理由，沒有 `<`，格式符合 docs/AGENTS.md「待確認事項」 | 依決定處理 |
| N-5 | 修正 | `test-release-image.sh` static 的重複 apt 檢查已刪除，改由 `test-docker-runtime.sh:319-328` 的迴圈涵蓋 `Dockerfile` 與 `Dockerfile.release`。兩支腳本都在 `scripts/release.sh:120,123` 的 preflight 執行，所以 `Dockerfile.release` 的覆蓋沒有掉 | 已修好 |

### 增量範圍每個變動檔案的結論

| 檔案 | 結論 |
|---|---|
| `.env.example` | 正確。1.x 不論 Node 一律失敗；NODE_MAJOR 的說明與實測一致；`test-docker-runtime.sh` 的「.env.example 的變數都有 compose 接上」檢查通過 |
| `AGENTS.md` | 正確，補了 M-1 的理由與 S-1 的事實。屬常青規範，內容與產物一致 |
| `CHANGELOG.md` | 正確。粗體跨軟換行在 CommonMark 合法 |
| `docker-compose.memoria.yml` | 只改註解，正確。image 與 build args 不變 |
| `docker/memoria-runtime/Dockerfile` | 正確。guard 用 POSIX 參數展開，在 dash 下實測過；`exit 0` 只結束那一個 RUN。VERSION 標記那一步（:110）沒動 |
| `docker/memoria-runtime/memoria-vector-sync.sh` | 正確（見 S-2 列）。repo 裡沒有程式解析它的輸出文字（grep 確認：Rust 只在 persona.rs 提到指令名稱，agent_assets.rs 只放行權限）。本機的 `wukong-memoria-runtime:2.0.0-node24` 映像裡這支檔、publish.sh、wrapper 與 HEAD 逐位元組相同，所以端到端測試驗的就是新版 |
| `docs/docker.md`、`docs/installation.md` | 正確，與 Dockerfile 的行為一致 |
| `docs/issues/issue-0051/README.md` | 只改記帳與 `## 涉及檔案`（補 vector-sync.sh，屬實），新增 TBD-4、TBD-5。Gherkin 沒有改動。`**狀態**` 仍是「待實作」（TBD-5 已決定不修，留給記帳提交） |
| `docs/issues/issue-0051/implementation-plan.md` | 步驟 6 的證據與本輪重現的結果一致（21 項、對照組、5402047 的 apt 對照）。「紅燈」那段說的 Node 18 + 1.28.1 與 v1.28.1 失敗，從舊 guard 的邏輯推得到 |
| `docs/issues/issue-0051/review-fdb04bf.md` | 上一份報告原文保存，不審內容 |
| `scripts/test-docker-runtime.sh` | 正確（見 M-3 列） |
| `scripts/test-memoria-runtime.sh` | 正確，新增四項都在新 HEAD 通過；判準強度見 N-6；檔頭註解見 S-1（續） |
| `scripts/test-release-image.sh` | 刪除重複檢查，正確；同檔的舊敘述見 S-1（續） |

### 重新查核的項目與理由

- SCN-004：guard 的條件改變，直接影響這個 Scenario，所以在新 HEAD 重跑第 6 段三組組合，也重新查了 N-1 列出的輸入，以及 docker tag 與 npm 的解析。上一份「不成立（M-1）」改為**成立**。
- SCN-003：vector-sync 改了，而且它會被烘進 runtime 映像，所以整支 `test-memoria-runtime.sh` 在新 HEAD 重跑，並確認映像內的檔案與 HEAD 相同。
- SCN-005：多了舊標記重新發佈的檢查（N-2），已在新 HEAD 重跑。
- SCN-002 的回歸檢查：apt 檢查搬了位置、改了寫法，所以重跑 `test-docker-runtime.sh`、`test-release-image.sh`（all），並用 5402047 當對照組。
- 發版鏈：`test-release-image.sh` 改了，所以重跑 all、`smoke wukong-issue51-release:local`、`test-release-workflow.sh`（會掃描 runtime 目錄的檔案）、`test-release-manifest.sh`、`test-installer-upgrade.sh`。
- 沿用的結論：SCN-001 與兩個主映像 Dockerfile。`Dockerfile`、`Dockerfile.release`、`release/runtime-inputs.env`、release.yml、`generate-release-manifest.sh`、publish.sh 在 fdb04bf..9daf23a 都沒有變動，增量也沒有改到它們依賴的東西，所以沿用 review-fdb04bf 的 SCN-001 結論與「相關失敗面」中 COPY node/npm、發版鏈多一個鍵、`--wait-timeout` 那三列。

### 驗收與證據（本輪）

| Scenario | 本輪查核 | 結論 |
|---|---|---|
| SCN-001 | 沿用（理由見上）；本輪重跑 `test-release-image.sh smoke wukong-issue51-release:local` exit 0 | 成立 |
| SCN-002 | 產物證據沿用；回歸檢查已修好（M-3），對 5402047 會紅 | 成立 |
| SCN-003 | `test-memoria-runtime.sh` 21 項全部通過，包括 WAL 與 `route_mode=hybrid_vector` | 成立 |
| SCN-004 | Node 24 與 Node 18 加 1.28.1、Node 24 加 v1.28.1 都在建置時以訊息拒絕；判準有對照組 | **成立** |
| SCN-005 | 標記 `2.0.0-node24`；舊格式標記會重新發佈 | 成立 |

### 相關失敗面（本輪新增或改變的列）

| 輸入／狀態 | 預期 | 覆蓋 | 判定 |
|---|---|---|---|
| `.env` 鎖住 1.x 加 `NODE_MAJOR=18` | 建置拒絕 | 自動化（第 6 段 `18:1.28.1`） | 成立（M-1 已修） |
| 版本 `1`、`v1.28.1`、`1.x`、`0.9.0` | 拒絕 | guard 抽出來實測；`v1.28.1` 有自動化 | 成立 |
| 版本 `10.0.0`、`2.0.0-rc.1`、`latest`、空字串 | 放行 | guard 抽出來實測。空字串在 compose 會被 `:-` 換成預設值 | 成立 |
| npm range（`~`、`^`、`=`、`>=`）、`V1.28.1` | 不會產生 1.x runtime | docker tag 無效；`V1.28.1` 被 npm 當成 dist-tag，registry 沒有這個 tag | 成立（訊息不如 guard 清楚，可接受） |
| 第二次同步沒有新資料 | 不警告，印 nothing new | 自動化（判準強度見 N-6）；本輪實跑 | 成立 |
| ingest 寫入 0、`unchanged` 也是 0 或讀不到、輸出不是 JSON | 仍然警告 | 本輪以合成輸出逐一實測 | 成立（issue-7 防護不變） |
| volume 標記是舊格式 | 重新發佈 | 自動化 | 成立 |

### 需求、架構、安全、品質（本輪）

- 需求：「一律拒絕 1.x」符合 TBD-4 的使用者決定，也和 SCN-004 的 Then 一致。overlay 從此不支援 1.x，已寫進 docker.md、.env.example、CHANGELOG。
- 架構與安全：沒有新的權限或網路面。guard 不再依賴 runtime 的 Node，判斷比之前簡單。
- 品質：沒有過度設計。N-5 的重複已消除。測試新增的四項各自有紅燈基線或對照組。
- 其餘沿用 review-fdb04bf.md

### 豁免、待確認與限制（本輪新增的）

- 沒有新的 Gate 豁免。
- TBD-4（已解決）與 TBD-5（不影響本次交付，在 PR 揭露）的結論合理，格式符合規範。
- 限制：N-2 的紅燈基線（舊規則映像回 `already published`）沒有重跑，而是由讀 publish.sh 的比對邏輯確認判準有鑑別力。SCN-004 的 installer 還原路徑沒有重跑臨時 compose 演練，沿用上一份報告：guard 只是更早、更全面地失敗，installer 看到的仍然是建置失敗。CI 的 cargo 三道沒有跑（增量沒有 Rust 變更）。

### reviewer 執行過的命令（摘要）

- `git rev-parse HEAD`、`git merge-base main HEAD`、`git diff 5402047 9daf23a | git patch-id --stable` → `322932aa…`（相符）；`git diff 707737c 9daf23a -- README.md` 的 hunk 位置，以及 gherkin fence 的 md5 比對
- `bash scripts/test-memoria-runtime.sh "" wukong-issue51-release:local` → 21 項 ✓，`all checks passed`，exit 0
- `bash scripts/test-docker-runtime.sh`、`test-release-image.sh`、`test-release-image.sh smoke wukong-issue51-release:local`、`test-release-workflow.sh`、`test-release-manifest.sh`、`test-installer-upgrade.sh` → 全部 exit 0；四支改動過的腳本 `bash -n` 都通過
- `docker run --entrypoint cat wukong-memoria-runtime:2.0.0-node24 …` 和 HEAD 的 vector-sync.sh、publish.sh、memoria-wrapper.sh 逐一 diff → 相同
- 把 guard RUN 本體抽出來，在 `node:24-bookworm-slim`（/bin/sh 是 dash）以 16 種版本字串執行
- npm-package-arg 解析 `V1.28.1`、`~1.28`、`^1.28.1`、`1.x`、`latest`、空字串；`npm view … dist-tags` → `{ latest: '2.0.0' }`；`docker build -t 'x:~1.28-node24'` → invalid reference format
- M-2 對照組：最小 Dockerfile（HEAD 的 guard 加 `RUN false`），guard 有效與改成 `-lt 0` 各建置一次，分別套用新、舊判準
- M-3：新正規式套到 5402047 與 9daf23a 的兩個 Dockerfile，加上 7 個合成變體
- vector-sync 判定段落以 8 種合成 ingest 輸出執行；在臨時 volume `rv51-*-$$` 上實跑三次同步
- 建立的臨時 volume 與 tag 檢查用的映像都已刪除；沒有碰正式部署的容器或 RunWuKong，也沒有改追蹤檔案（本報告除外）

## 流程判定
PASS

PASS 只適用於上列 Reviewed HEAD SHA；之後提交 README 記帳區段與本報告以外的檔案會讓它失效，提交前先告知使用者（review-evidence.md「審查之後的提交」）。
