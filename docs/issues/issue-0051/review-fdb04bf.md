# 審查報告
- 範圍：完整交付範圍
- Reviewed BASE SHA：54020478af3e7ae498ea75b70b20b4e062991004
- Reviewed HEAD SHA：fdb04bf24ddde67ce797eeededa7543d8b3fd2fb
- Reviewed patch-id：f7fe4a5a5f637ca06c8b4fb4ca93ce6c25799d2c
- 獨立 reviewer：Claude Code general-purpose subagent（非實作者）
- 核准基線：707737c9c74566e1c6b606a7aa2a9732e41fe43f

審查日期：2026-12-09。BASE..HEAD 共 6 個提交（c1e033f、fcae65a、707737c、8c7a0ea、0feec1d、fdb04bf），19 個檔案，沒有 Rust 程式變更。核准基線依 docs/agents/acceptance.md「規格修訂的查核」的 `git log -1 --format=%H -G '^…\*\*核准來源\*\*…' fdb04bf -- docs/issues/issue-0051/README.md` 推導，結果是 707737c。`git diff 707737c fdb04bf -- docs/issues/issue-0051/README.md` 只改了 `## 涉及檔案`（多兩個腳本、publish.sh 改成不需修改）和 `## 待確認事項`（TBD-2、TBD-3 的結論），Gherkin 區塊與核准紀錄沒有變動。

## 問題與風險

### MUST FIX

- **M-1 `.env` 同時鎖住 Memoria 1.x 和 `WUKONG_MEMORIA_NODE_MAJOR=18` 時，SCN-004 不成立：沒有任何錯誤，agent 卻掛著 Node 18 的 runtime 啟動**（`docker/memoria-runtime/Dockerfile:28-34`、`CHANGELOG.md:16-18`、`docs/installation.md:56`）。`需決策`
  - 原因：檢查判斷的是 runtime 建置映像自己的 Node（`node_major -ge 24`），不是 Wukong 映像的 Node。`NODE_MAJOR=18` 加 `MEMORIA_VERSION=1.28.1` 時，`FROM node:18-bookworm-slim` 會讓檢查直接放行（實測見下方）。後面的建置和舊版的 Dockerfile 一樣成功，產出 tag `1.28.1-node18`、標記 `1.28.1-node18`。標記和 volume 裡舊的 `1.28.1` 不同，所以會重新發佈。Wukong 映像是 Node 24，`memoria init` 會因 NODE_MODULE_VERSION 108／137 失敗（probe.md 第 5 節已經重現這個組合）。installer 的健康檢查不會執行 memoria，所以升級算成功，沒有任何徵兆。這正是 README「風險與首要驗證」寫的那個風險，也違反 SCN-004 的 `Then … 新版的 agent 容器不會掛著 Node 18 的 runtime 啟動`。SCN-004 的 Given（「.env 鎖住 Memoria 1.x，volume 裡是以 Node 18 建置的 runtime」）並沒有排除這種 `.env`。這種設定也不罕見：舊的 `.env.example` 把 `# WUKONG_MEMORIA_NODE_MAJOR=18` 放在版本那一行旁邊，並寫著「Node 大版本必須與 Wukong image 一致（bookworm 為 18）」，會把版本鎖住的使用者很可能兩行都打開。
  - 升級說明（CHANGELOG、installation.md）只要求改 `WUKONG_MEMORIA_VERSION`，沒有提到 `WUKONG_MEMORIA_NODE_MAJOR`。`migrate_docker_env`（`scripts/install.sh:607` 起）也不處理這個變數。
  - 待決問題：這個 overlay 只隨 Node 24 的映像出貨，要怎麼擋住這種組合？
  - 可選做法：（a）runtime Dockerfile 一律拒絕 `0.*|1.*`，不看 `node_major`。最小改動，而且實測 2.x 在 Node 18 建置後放到 Node 24 也能用（見 S-1），所以不會誤擋。（b）保留 (a)，再在 CHANGELOG、installation.md 的升級注意寫明 `WUKONG_MEMORIA_NODE_MAJOR` 若設成 18 要一起刪掉。（c）installer 的 `migrate_docker_env` 在這個變數不是 24 時發出警告。
  - 建議：(a) 加 (b)。另外在 `test-memoria-runtime.sh` 第 6 段補一個 `NODE_MAJOR=18 MEMORIA_VERSION=1.28.1` 也要被拒絕的案例（只需建到檢查那一步，幾秒鐘）。

- **M-2 SCN-004 的自動化檢查是假綠燈：拿掉檢查（guard）之後，它照樣回報通過**（`scripts/test-memoria-runtime.sh:272-281`）。
  - 判準是 `grep -q "WUKONG_MEMORIA_VERSION"` 加上「沒有 `naming to`」。但 BuildKit 的 `--progress=plain` 會先把整條 RUN 指令原文印出來，而 guard 的 RUN 原文本來就含 `WUKONG_MEMORIA_VERSION`（`#8 [2/7] RUN node_major=… echo "Set WUKONG_MEMORIA_VERSION in .env …"`）。所以只要 guard 那一步被執行到，不論它有沒有真的觸發，第一個條件都會成立。之後建置在 node-gyp 失敗，第二個條件也成立。
  - 實測：把 guard 複製到 scratchpad，改成 `-ge 99`（永遠不觸發），照這支腳本的判準跑，結果是 `TEST WOULD PASS (false green)`，log 裡實際的錯誤是 `gyp ERR! find Python`。步驟 4 的紅燈是在 guard 還不存在時取得的（那時 RUN 原文還沒有這個字串），所以那次紅燈證明不了現在這個判準有效。
  - 步驟 4 的綠燈證據引用了「17 項全部通過（…1.x 在 Node 24 建置時被拒）」，把這項說成 SCN-004 的回歸保障，等於高估了覆蓋範圍。SCN-004 的實際行為另有手動 compose 的 log 為證（`Memoria 1.28.1 cannot run on Node 24 …`），本次 reviewer 也直接建置確認過 guard 會觸發，所以驗收結果本身沒錯，錯的是會長期留下來的回歸檢查。
  - 建議：改成比對只有真正執行時才會出現的字串，例如 `grep -q "cannot run on Node 24"`（RUN 原文裡是字面上的 `$node_major`，不會展開成 24），或比對執行輸出那種 `#N 0.xxx Set WUKONG_MEMORIA_VERSION` 開頭的行。改完之後用上面的「停用 guard」對照組再確認一次會紅燈。

- **M-3 「apt 沒有安裝 nodejs、npm」的兩處靜態檢查也是假綠燈：它們連改動前的 Dockerfile 都抓不到**（`scripts/test-docker-runtime.sh:322`、`scripts/test-release-image.sh:50`）。
  - 正規式 `'^[^#]*apt-get install[^#]*[[:space:]](nodejs|npm)…'` 要求套件名稱和 `apt-get install` 在同一行。但兩個 Dockerfile 的套件清單都寫在 `\` 接續的下一行。實測拿 5402047 的 `Dockerfile`、`Dockerfile.release`（兩者都還有 `nodejs npm`）去跑，結果都是 `regex MISSES nodejs/npm`。
  - 這兩項檢查從來沒有紅過：步驟 2、3 的紅燈分別來自 `check_pins` 和 `ARG NODE_IMAGE=` 那一項。SCN-002 第二條 Then 的驗收另有產物證據（步驟 2 的 `dpkg -l nodejs npm`，以及本次比對兩個映像的套件清單，nodejs、npm 只出現在 v0.26.1），所以驗收本身成立，但這個回歸保障不存在。
  - 建議：先把 `\` 接續行接起來再比對，例如 `sed -e ':a' -e '/\\$/N; s/\\\n//; ta' "$df" | grep -Eq '…'`，或用 awk 合併接續行。改完之後拿 5402047 的 Dockerfile 當對照組確認會紅燈。兩支腳本的這段可以共用同一個寫法（見 N-5）。

### SHOULD FIX

- **S-1 文件與註解說「語意召回 helper 的原生模組依 Node 版本建置，不一致就死在 NODE_MODULE_VERSION」，對 Memoria 2.x 不成立**（`.env.example:137-139`、`docker-compose.memoria.yml:66-68`、`docker/memoria-runtime/Dockerfile:11-16`、`docs/docker.md:54`、`AGENTS.md:315`；既有、未更新的註解 `scripts/test-memoria-runtime.sh:3-8`、`scripts/test-release-image.sh:185-187`）。
  - 實測：用 `wukong-memoria-runtime:2.0.0-node18`（實作者以 Node 18 建置）發佈到臨時 volume，掛到 `wukong-issue51-release:local`（Node v24.23.0）。init、remember 都成功，`memoria-vector-sync` 寫入 5 筆，`recall --mode vector` 的 `route_mode` 是 `hybrid_vector`。helper 的原生模組都是 N-API：`onnxruntime-node/bin/napi-v6/…`、`@libsql/linux-x64-gnu/index.node`（napi-rs），可以跨 Node 大版本使用。實作者自己在步驟 4 的 SCN-005 證據裡也寫了「Node 18 建的 2.0.0 runtime 配 Node 24 映像時 init 也是 rc=0」。
  - 這些句子沒有執行語意，沒有任何測試會因它們紅燈（根目錄 AGENTS.md「驗證紀律」第一條／W-1）。它們會讓之後的維護者以為 2.x 也有 ABI 風險，AGENTS.md 那一條還會把錯的事實長期留給 agent。
  - 建議：改成實際的狀況：2.x 的核心用內建 `node:sqlite`，helper 的原生模組是 N-API，Node 大版本放進 tag 只是預防措施，也讓 1.x 那種 ABI 專屬的 runtime 在 Node 換版後一定會重建。「要用 `memoria init` 驗證配對」只對 1.x 有意義；對 2.x 真正有鑑別力的是語意召回那一項。SCN-005 的行為不用改，這是已核准的設計。

- **S-2 預設版本升到 2.0.0 之後，`memoria-vector-sync` 只要沒有新資料就會印出錯誤的 WARNING**（`docker/memoria-runtime/memoria-vector-sync.sh:44-50`；檔案本身沒改，是預設版本改變讓它開始出現）。
  - 原因：1.28.1 的 `vector-ingest` 每次都全量重新 embed，所以 `embedded` 一定大於 0。2.0.0（自 1.37.0 起）只 embed 有變動的資料列，輸出 `{"ok":true,"embedded":0,"unchanged":5,…}`。
  - 實測：同一個 volume 連跑兩次，第二次印出 `WARNING: embedded 0 entities — semantic recall will return the keyword floor. Check that this MEMORIA_HOME has memories.`，但語意召回其實正常。從 1.28.1 資料升級後第一次 resync 也一樣會印。
  - primary agent 被允許執行 `memoria-vector-sync*`，看到這段話可能會向使用者回報記憶層壞了。exit code 仍是 0。
  - 建議：一起取出 `unchanged`，`embedded + unchanged` 等於 0 時才警告。

### NICE TO HAVE

- **N-1** guard 的 case 樣式抓不到 `1`、`v1.28.1`、`~1.28`、`^1.28.1` 這類 npm 也接受的寫法。實測 Node 24 下 `1`、`v1.28.1` 都放行，之後會掉進沒有說明的 node-gyp 錯誤（`docker/memoria-runtime/Dockerfile:29-30`）。`10.0.0` 正確放行、`1.0.0-rc.1` 正確拒絕，空字串會被 compose 的 `:-` 換成預設值。可以考慮把樣式放寬到 `0|0.*|1|1.*|v0*|v1*|[~^]0*|[~^]1*`，或只取第一段數字來判斷。
- **N-2** SCN-005 的自動化檢查（`scripts/test-memoria-runtime.sh:91-99`）只檢查標記帶 `-node{major}` 的格式。「標記不同就重新發佈」靠的是 publish.sh 比對整個字串，這是步驟 4 的手動 compose 驗證的。以後如果有人把 publish.sh 改成只比對版本前綴，這項檢查不會發現。可以補一段：先在 volume 寫入舊格式的標記（例如 `2.0.0`），再發佈，確認 log 出現 `publishing`。
- **N-3** 舊映像有幾個由 Debian nodejs/npm 間接裝進來的指令，新映像都沒有了：`eslint`、`webpack`、`terser`、`handlebars`、`node-gyp`、`gyp`、`nodejs`（實測 v0.26.1 都在 `/usr/bin`）。這屬於 TBD-3 的範圍，建議在 CHANGELOG 的 Changed 補一句，讓自己依賴這些指令的使用者知道。
- **N-4** 記帳：README 的 `**狀態**` 還是「待實作」（`docs/issues/issue-0051/README.md:134`），可以在記帳提交時更新。`## 涉及檔案` 沒有列出根目錄 `AGENTS.md`，但那一節屬凍結內容，只能在下次重審前一起修。
- **N-5** 重複：「apt 不裝 nodejs/npm」的正規式在 `test-docker-runtime.sh` 與 `test-release-image.sh static` 各寫一次，而且前者的迴圈也檢查 `Dockerfile.release`，和後者重疊。修 M-3 時可以只留一處（例如 test-docker-runtime.sh 管 `Dockerfile`，test-release-image.sh 管 `Dockerfile.release`）。兩個 Dockerfile 各有一份 COPY/ln 區塊是必要的，不算過度設計。

## 已查核維度

### 驗收與證據

| Scenario | 證據位置 | reviewer 查核 | 結論 |
|---|---|---|---|
| SCN-001 | implementation-plan.md 步驟 2、3；probe.md 第 1 節 | 自己跑 `bash scripts/test-opencode-baseline.sh wukong-issue51-release:local`：11 passed、0 failed（含反向對照）；`node --version` v24.23.0、npm／npx 11.21.3；`test-release-image.sh smoke wukong-issue51-release:local` 通過（opencode 2.3.2、Node 大版本與 overlay 一致）。`Dockerfile`、`Dockerfile.release` 在 8c7a0ea..fdb04bf 之間沒有再改，映像建置時間（10:24、10:27）也和提交時間吻合 | 成立 |
| SCN-002 | 步驟 2 | 官方映像 `node:24-bookworm-slim@sha256:f3690d9d…`、release 映像、dev 映像三者的 `/usr/local/bin/node` sha256 相同（`20cde0b1…`），npm 目錄雜湊也相同（`3ec2d2ac…`），所以 node、npm 確實逐位元組來自那個 digest。套件清單比對：nodejs、npm 只出現在 v0.26.1。`test-release-image.sh pins` 的格式檢查在缺少或非 sha256 時會失敗（步驟 2 的紅燈；manifest 測試也加了沒有 digest 的負向案例）。靜態的 apt 檢查是假綠燈（M-3），但驗收靠的是產物，所以成立 | 成立（回歸檢查見 M-3） |
| SCN-003 | 步驟 4 | 自己跑 `bash scripts/test-memoria-runtime.sh "" wukong-issue51-release:local`：17 項全部通過，其中 `memoria opens its database … (v2.0.0)`、init／remember／brief、vector-sync、`route_mode=hybrid_vector`、WAL 檔頭 `header=22` 加之後的語意召回，以及非 root 經 entrypoint 的三項。WAL 判準有鑑別力：1.28.1 是 `header=11`，那是步驟 4 的紅燈 | 成立 |
| SCN-004 | 步驟 4（手動 compose、`test-installer-upgrade.sh`） | 自己用 `NODE_MAJOR=24 MEMORIA_VERSION=1.28.1` 建置，在第 2 步停下，印出 `Set WUKONG_MEMORIA_VERSION in .env to 2.0.0 or later…`。`test-installer-upgrade.sh` exit 0；installer 在 `activate_docker_services` 失敗時，還原舊檔再重新 up 的路徑已讀碼確認，舊的 `wukong-memoria-runtime:1.28.1` tag 在本機還在，不需要重建。缺口：`NODE_MAJOR=18` 的 `.env` 不成立（M-1）；自動化檢查是假綠燈（M-2） | **不成立（M-1）** |
| SCN-005 | 步驟 4（臨時 compose 專案） | 標記格式由 runtime 映像自己確認（`2.0.0-node24`）；publish.sh 比對整個字串，讀碼確認。實測舊格式標記 `1.28.1` 的 volume 發佈 2.0.0-node24 時會 `publishing 2.0.0-node24` 並覆寫。agent 容器內 `memoria init` 成功 | 成立（自動化強度見 N-2） |

### 相關失敗面

| 輸入／狀態 | 預期 | 現有覆蓋 | 判定 |
|---|---|---|---|
| `.env` 鎖住 1.x，沒有設 NODE_MAJOR | 建置以訊息拒絕，installer 還原舊版 | 手動 compose 加讀碼；自動化是假綠燈 | 行為正確，回歸檢查無效（M-2） |
| `.env` 鎖住 1.x 加 `NODE_MAJOR=18` | 同上 | 沒有 | 缺口（M-1） |
| `.env` 只設 `NODE_MAJOR=18`（版本用預設 2.0.0） | 可以運作 | 本次實測 Node 18 建的 2.0.0 在 Node 24 完整可用 | 沒有問題；但與 S-1 的文件敘述矛盾 |
| 既有 volume 有 1.28.1 的資料（sessions.db、rollback-journal 模式的 vectors.db）升級到 2.0.0 | 資料讀得到，語意召回正常 | 沒有自動化。本次實測：v0.26.1 加 1.28.1 寫入資料並同步，同一個 volume 改發佈 2.0.0-node24，在 Node 24 映像上 keyword recall 找到舊資料，resync 前的 vector recall 是 `hybrid_vector`，brief rc=0，resync 後檔頭 `22`，新資料也寫得進去 | 成立，支持 TBD-2 的結論 |
| 沒有新資料時重跑 `memoria-vector-sync` | 不應該警告 | 沒有 | 錯誤警告（S-2） |
| 版本寫成 `10.0.0`、`1.0.0-rc.1`、`1`、`v1.28.1`、空字串 | 只擋 1.x | 本次以只含 guard 的 Dockerfile 逐一實測 | `1`、`v1.28.1` 漏擋（N-1），其他正確 |
| 標記是舊格式（沒有 `-node`） | 重新發佈 | 實測 | 成立 |
| `check_memoria_node_major` 和 `_node_major` 從新的 image 行（同一行有 VERSION 和 NODE_MAJOR）解析 | 取到 24 | smoke 通過；test-memoria-runtime 組出 `2.0.0-node24`；步驟 2 時 smoke 回報 `24 vs 18` 的紅燈證明它比對得到差異 | 成立 |
| 只有 COPY node、npm、include/node 是否足夠 | npm、npx 可用，`npm install -g` 寫到 /usr/local | 實測 prefix `/usr/local`、`npm root -g` `/usr/local/lib/node_modules`（Debian 的 npm 也是 /usr/local）；corepack、yarn、pnpm 在新舊映像都沒有；`ldd /usr/local/bin/node` 沒有 not found；兩個映像都沒有 gcc、make，所以原生模組的編譯能力沒有退步（npm 內建 node-gyp）。非 root 使用者的 `npm install -g` 在新舊映像一樣會 EACCES；npx 的快取在 `$HOME/.npm` | 足夠；消失的間接指令見 N-3 |
| 發版鏈多一個鍵 | workflow、manifest、installer 都正常 | release.yml 用 `source runtime-inputs.env` 匯出並傳入 `--build-arg`；package-release 從整份 env 檔產生 JSON，`generate-release-manifest.sh` 的必要鍵已加上 `NODE_IMAGE` 和格式檢查；installer 只讀 manifest 的 `image.digest` 和 `dataCompatibility`，不檢查 runtimeInputs 的鍵；`resolve-opencode-version.sh` 改寫 env 時會保留其他行；release bundle 不帶 Dockerfile，`.dockerignore` 和 COPY --from 無關；`check_context` 正確略過 `--from=`。`test-release-image.sh`（all）、`test-release-manifest.sh`、`test-release-workflow.sh`、`test-docker-runtime.sh`、`test-installer-upgrade.sh` 都 exit 0 | 成立 |
| `--wait-timeout` 是否包含 runtime 重建時間（所有 overlay 使用者這次都要重建約 5 分鐘） | 不包含 | 依 compose v2 的實作，WaitTimeout 只套用在 start 之後的等待；這個行為在本次之前就存在 | 沒有問題（未實測） |

### 需求、架構、安全、品質

- 需求：issue 範圍內的檔案都有改動，沒有超出範圍的 Rust 變更。README 列的 `publish.sh` 在 707737c 改成不需修改，理由成立（它比對整個字串）。
- 架構與安全：Node 來源由 apt snapshot 換成 digest 釘選的官方映像，可重現性不變；`Dockerfile` 的預設值和 runtime-inputs.env 由 test-docker-runtime.sh 對齊（這項檢查有效，紅燈也確實發生過）。runtime 映像的 `FROM node:${NODE_MAJOR}-bookworm-slim` 仍然是浮動 tag，這是既有寫法，而且 helper 用的是 N-API，影響很低，不列為發現。
- 品質（跨 Task 的重複與過度設計）：兩處 apt 正規式重複且都無效（M-3、N-5）。guard 和 VERSION 標記各算一次 `node -p` 的大版本，可以接受。整體沒有過度設計，但 SCN-005 的 Node 大版本 tag 對 2.x 的必要性比文件寫的低（S-1）。
- 文件：docker.md 的備份指令符合 compose 的 volume 命名（`{專案}_memoria-data`），先停服務再 tar，可行。CHANGELOG 和 installation.md 的升級注意缺少 `WUKONG_MEMORIA_NODE_MAJOR`（M-1）。關於 helper 原生模組的敘述與產物不符（S-1）。

### 豁免、待確認與限制

- 沒有 Gate 豁免。
- TBD-1：已解決，有 probe.md 第 4 節的證據，結論合理。
- TBD-2（installer 不備份 memoria-data）：結論合理。overlay 是選用的，installer 也不管理這個 volume；本次實測 1.28.1 的資料由 2.0.0 讀寫正常，進一步支持「不需要遷移」。交付影響已在 docker.md、CHANGELOG、installation.md 揭露。
- TBD-3（agent 自己安裝的 npm 工具）：結論合理，已揭露；建議補充 N-3。
- 限制：本次沒有重跑 SCN-005 和 SCN-004 的臨時 compose 演練，那部分沿用實作者的紀錄，只用讀碼和直接建置交叉確認。M-1 是由「guard 放行（實測）＋舊 Dockerfile 在 Node 18 建置 1.28.1 會成功（既有映像）＋Node 18 的 1.28.1 runtime 掛到 Node 24 會失敗（probe.md 第 5 節）」推導出來的，沒有完整重建 `1.28.1-node18` 映像。CI 的 cargo 三道沒有跑（沒有 Rust 變更）。

### reviewer 執行過的命令（摘要）

- `git diff 5402047 fdb04bf | git patch-id --stable` → `f7fe4a5a…`（相符）；推導核准基線 → `707737c…`；`git diff 707737c fdb04bf -- …/README.md` 沒有改到 Gherkin
- `bash scripts/test-release-image.sh`、`… pins`、`… smoke wukong-issue51-release:local`、`test-release-manifest.sh`、`test-release-workflow.sh`、`test-docker-runtime.sh`、`test-installer-upgrade.sh`：全部 exit 0；改動過的腳本 `bash -n` 都通過
- `bash scripts/test-opencode-baseline.sh wukong-issue51-release:local`：11 passed、0 failed
- `bash scripts/test-memoria-runtime.sh "" wukong-issue51-release:local`：17 項通過
- `docker build --no-cache --progress=plain --build-arg NODE_MAJOR=24 --build-arg MEMORIA_VERSION=1.28.1 docker/memoria-runtime`：guard 在第 2 步拒絕；RUN 原文那一行也含 `WUKONG_MEMORIA_VERSION`
- guard 改成 `-ge 99` 的 scratchpad 副本，套用相同判準 → `TEST WOULD PASS (false green)`（M-2）
- 只含 guard 的 Dockerfile × NODE_MAJOR {18, 24} × 版本 {1.28.1, 10.0.0, 1.0.0-rc.1, 1, v1.28.1, 2.0.0}（M-1、N-1）；建出來的暫存映像已刪除
- 正規式套用到 5402047 的兩個 Dockerfile → 都沒抓到（M-3）
- 官方映像、release 映像、dev 映像的 node、npm sha256 比對；v0.26.1 和 release 映像的 dpkg 套件清單差集；corepack、yarn、node-gyp、gcc 的存在與否
- 臨時 volume：1.28.1 的資料升級到 2.0.0-node24；`2.0.0-node18` 的 runtime 掛到 Node 24 映像；`memoria-vector-sync` 連跑兩次（S-1、S-2）。volume 全部用 `rv-*-$$` 名稱，跑完已刪除，沒有碰到正式部署的容器或 RunWuKong

## 流程判定
RETURN TO execute-task

理由：SCN-004 在合法的 Given（`.env` 同時鎖住 1.x 和 `NODE_MAJOR=18`）下不成立（M-1），而且交付的測試裡有兩處假綠燈，宣稱的保障其實不存在（M-2：SCN-004 的建置檢查；M-3：apt 不裝 nodejs/npm）。修好之後可以依 review-evidence.md「增量覆審」以 fdb04bf 為 H1 重新審查。
