# Issue 51 - Docker 映像換到 Node 24，Memoria overlay 預設升到 2.0.0

## 概述

Memoria 2.0.0（2026-12-09 發布）改用 Node 內建的 `node:sqlite`，拿掉 better-sqlite3，`engines` 要求 Node 22.16 以上（22.13～22.15 的 `node:sqlite` 沒有編入 FTS5）。Wukong 映像的 Node 來自 bookworm 的 apt 套件，版本 18，所以選用的 Memoria overlay 升不到 2.0.0。

目標：Wukong 映像改用 Node 24，從 digest 釘選的官方 `node:24-bookworm-slim` 複製，維持可重現建置。overlay 預設改成 Node 24 與 Memoria 2.0.0。Memoria runtime 的映像 tag 與 volume 標記帶上 Node 大版本，讓以 `.env` 鎖住舊版 Memoria 的部署在 Node 換版後重建 runtime，不會沿用舊 Node 的原生模組。

不做：Rust 程式、Debian 基底映像、installer 的資料備份宣告（見 TBD-2）。發版另依使用者指示。

平台 issue：https://github.com/raybird/Wukong/issues/51 。背景來自 Memoria session 2026-12-09 的通知。

## 現況

**現行 review**: review-e4572c9.md

## 關鍵差異

| 項目 | 變更前 | 變更後 |
|------|--------|--------|
| 映像的 Node | bookworm apt 的 nodejs 18 | 從釘選 digest 的 `node:24-bookworm-slim` 複製的 Node 24 |
| Node 來源的釘選 | `DEBIAN_SNAPSHOT` | `release/runtime-inputs.env` 的官方映像 digest |
| overlay 預設 | Memoria 1.28.1、`NODE_MAJOR` 18 | Memoria 2.0.0、`NODE_MAJOR` 24 |
| runtime 映像 tag 與 volume 標記 | 只有 Memoria 版本 | Memoria 版本加 Node 大版本 |

## 涉及檔案

### 映像與發版
- `Dockerfile` - 本機建置的映像改用 Node 24
- `Dockerfile.release` - 發版映像改用 Node 24，不再從 apt 裝 nodejs、npm
- `release/runtime-inputs.env` - 新增官方 Node 映像的 digest
- `.github/workflows/release.yml` - 把 Node 映像 digest 傳進建置
- `scripts/generate-release-manifest.sh` - manifest 的 runtime inputs 多一個 `NODE_IMAGE`
- `scripts/test-docker-runtime.sh` - 兩個 Dockerfile 的 Node 來源與 digest 一致
- `scripts/test-release-image.sh`、`scripts/test-release-manifest.sh` - 新 runtime input 的格式檢查

### Memoria overlay
- `docker-compose.memoria.yml` - 預設版本、Node 大版本與映像 tag
- `docker/memoria-runtime/Dockerfile` - VERSION 標記帶 Node 大版本、Memoria 1.x 在 Node 24 建置時明確失敗，註解改寫 2.0.0 之後的原生模組
- `scripts/test-memoria-runtime.sh` - 新 tag 格式、Node 換版後重新發佈、向量庫 WAL 檢查
- `docker/memoria-runtime/memoria-vector-sync.sh` - 沒有新資料時不誤報警告（review-fdb04bf S-2）
- `.env.example` - 預設值與說明

### 文件
- `docs/docker.md`、`docs/installation.md`、`CHANGELOG.md`

## Gherkin 驗收劇本

```gherkin
Feature: Wukong 映像使用 Node 24，Memoria overlay 可以使用 2.0.0

  @SCN-001
  Scenario: 映像內的 Node 是 24 而且 opencode 正常運作
    Given 以 Dockerfile.release 與 release/runtime-inputs.env 建置的映像
    When 在映像內執行 node --version，並對它執行 scripts/test-opencode-baseline.sh
    Then node 的大版本是 24
    And opencode 2.3.2 讀入 baseline 設定、權限規則生效，檢查全部通過

  @SCN-002
  Scenario: Node 來自釘選的官方映像
    Given release/runtime-inputs.env 記錄官方 node:24-bookworm-slim 的 sha256 digest
    When 發版 workflow 建置映像
    Then 映像內的 node 與 npm 與該 digest 的映像相同
    And apt 沒有安裝 nodejs、npm 套件
    And runtime input 缺少 digest 或不是 sha256 格式時，scripts/test-release-image.sh 失敗

  @SCN-003
  Scenario: 預設設定的 Memoria overlay 使用 2.0.0
    Given 啟用 docker-compose.memoria.yml，.env 沒有設定 WUKONG_MEMORIA_VERSION 與 WUKONG_MEMORIA_NODE_MAJOR
    When 對新映像執行 scripts/test-memoria-runtime.sh
    Then agent 容器內 memoria --version 是 2.0.0
    And init、remember、brief、memoria-vector-sync 成功，語意召回的 route_mode 是 vector 或 hybrid_vector
    And 以非 root 使用者走 entrypoint 時同樣成功
    And ingest 之後向量庫的 SQLite 檔頭是 WAL（第 18、19 位元組為 2），之後語意召回的 route_mode 仍是 vector 或 hybrid_vector

  @SCN-004
  Scenario: 鎖住 Memoria 1.x 的部署升級時明確失敗並保留舊版
    Given 啟用 overlay，.env 鎖住 Memoria 1.x，volume 裡是以 Node 18 建置的 runtime
    When 以新版 installer 升級到 Node 24 的 Wukong
    Then runtime 建置在安裝 Memoria 之前停下，訊息指出 Memoria 1.x 不支援 Node 24，要把 WUKONG_MEMORIA_VERSION 改成 2.0.0 以上或拿掉
    And installer 還原升級前的版本並重新啟動
    And 新版的 agent 容器不會掛著 Node 18 的 runtime 啟動

  @SCN-005
  Scenario: Node 大版本改變時重建並重新發佈 runtime
    Given volume 裡已發佈以 Node 18 建置的 Memoria 2.0.0 以上 runtime，.env 鎖住同一個 Memoria 版本
    When WUKONG_MEMORIA_NODE_MAJOR 改成 24 並執行 docker compose up -d
    Then compose 以 Node 24 建置 runtime 並重新發佈到 volume
    And agent 容器內 memoria init 成功，沒有 NODE_MODULE_VERSION 錯誤
```

## Gherkin 核准紀錄

- **核准 commit**: 707737c
- **核准來源**: 2026-12-09 使用者轉述 Memoria session 的通知後回覆「好可以開 issue」，範圍是換 Node 與升 Memoria。同日逐題確認，四題都選建議答案：第 1 題 Node 24（SCN-001）；第 2 題從 digest 釘選的官方映像以 COPY --from 複製 node 與 npm，digest 記在 runtime-inputs.env（SCN-002）；第 3 題 overlay 預設在同一版改成 2.0.0（SCN-003）；第 4 題 runtime 映像 tag 與 VERSION 標記帶 Node 大版本，Node 一換就自動重建、重新發佈（SCN-005）。同日步驟 1 探測後重新核准（probe.md）：SCN-004 選建議「建置時明確失敗」，runtime 建置先檢查版本，1.x 以明確訊息停下、指出改成 2.0.0 以上或拿掉，installer 照現有機制還原舊版並重新啟動；SCN-003 最後一條選建議「改用檔頭判定」

| Scenario | 核准日期 | 狀態 |
|----------|---------|------|
| SCN-001 | 2026-12-09 | 已核准 |
| SCN-002 | 2026-12-09 | 已核准 |
| SCN-003 | 2026-12-09 | 已核准 |
| SCN-004 | 2026-12-09 | 已核准 |
| SCN-005 | 2026-12-09 | 已核准 |

## 重構步驟概要

任務清單與狀態見 [implementation-plan.md](./implementation-plan.md)。

## 文件清單
- [implementation-plan.md](./implementation-plan.md)

## 風險與首要驗證

- **最大風險**：換 Node 會影響每個 Docker 部署的執行環境。opencode 2.3.2 在 Node 24 下能不能正常執行，以及 Memoria 2.0.0 語意召回 helper 的原生模組（`@libsql/client`、`onnxruntime-node`）在 Wukong 映像裡的 Node 24 下能不能載入，目前都沒有證據；任一項不行，agent 或記憶層就會在使用者的 shell 裡壞掉。另一個風險是：鎖住舊版 Memoria 的部署升級後，會沿用 Node 18 的 runtime，在 agent 第一次呼叫 memoria 時才失敗，沒有其他徵兆。
- **風險等級與理由**：High。影響範圍涵蓋所有 Docker 部署，核心外部行為（opencode 與 helper 在新 Node 下的行為）尚未確認，而且失敗點在無人看著的 agent shell。
- **首要驗證**：主要實作前做相容性探測。以 Node 24 建置探測用的 Wukong 映像，以 `NODE_MAJOR=24` 建置 Memoria 2.0.0 與 1.28.1 的 runtime，對探測映像跑 `scripts/test-opencode-baseline.sh` 與 `scripts/test-memoria-runtime.sh`。對照組：同一個 2.0.0 runtime 掛到現行 Node 18 映像時必須失敗。另外重現舊 tag 規則下沿用 Node 18 runtime 的失敗。
- **選擇理由**：兩個未知都是外部套件在新 Node 下的契約，用真的映像跑真的命令最直接。對照組證明這個判準抓得到 Node 不相容。
- **完成證據**：探測映像的 opencode baseline 檢查全數通過；2.0.0 runtime 在探測映像上全綠，在 Node 18 映像上失敗；舊 tag 規則下可以重現 NODE_MODULE_VERSION 失敗。

## 待確認事項

| 編號 | 事項 | 狀態 | 影響 |
|------|------|------|------|
| TBD-1 | Memoria 1.28.1 依賴 better-sqlite3 ^11.8.1，它在 Node 24 下有沒有 prebuild；沒有的話在 node:24-bookworm-slim 裡會需要編譯，可能建置失敗 | 已解決（2026-12-09 步驟 1 探測：沒有 prebuild，退回 node-gyp 後因映像沒有 Python 而建置失敗；1.x 各版都依賴 ^11.8.1，Node 24 只能用 Memoria 2.0.0 以上。見 probe.md 第 4 節） | 步驟 1 探測得到答案。若裝不起來，SCN-004 的結果要改成升級時建置失敗並提示換版，需要重新核准 |
| TBD-2 | 升級到 Memoria 2.0.0 前是否要讓 installer 備份 memoria-data volume。overlay 是選用的，Memoria 端說資料相容、不需要 migration | 不影響本次交付（2026-12-09。追蹤：無，overlay 是選用的，installer 不管理 memoria-data volume，Memoria 端表示資料相容、不需要遷移；docker.md「選用的 Memoria 記憶層」寫明停服務後手動備份，CHANGELOG 與 installation.md 提醒，data-compatibility.json 不變） | 不影響 SCN-001～SCN-005 |
| TBD-3 | 映像裡 agent 透過 npm、npx 自行安裝的工具換到 Node 24 之後是否相容 | 不影響本次交付（2026-12-09。追蹤：無，這些工具不在 Wukong 釘選的範圍，無法逐一驗證；CHANGELOG 與 docker.md 已寫明 agent 自行安裝的工具改在 Node 24 執行） | 使用者自行安裝的工具可能需要更新；不影響 SCN-001～SCN-005 |
| TBD-4 | 審查 M-1（需決策）：.env 同時鎖 1.x 與 WUKONG_MEMORIA_NODE_MAJOR=18 時，舊的建置檢查看 runtime 自己的 Node 而放行，Node 18 的 runtime 會掛到 Node 24 的 agent | 已解決（2026-12-09 使用者選建議「一律拒絕 1.x」：建置檢查不再看 Node，Memoria 大版本小於 2 一律拒絕，升級注意補刪除 NODE_MAJOR=18，加 Node 18 加 1.x 的測試；overlay 從此不支援 1.x。見 implementation-plan.md 步驟 6） | SCN-004 |
| TBD-5 | 審查 N-3（舊映像由 Debian 套件間接帶進的 eslint、webpack、terser、handlebars、node-gyp、gyp、nodejs 指令在新映像沒有了）與 N-4（README 狀態欄、涉及檔案未列根目錄 AGENTS.md） | 不影響本次交付（2026-12-09 使用者選擇不修，在 PR 揭露。追蹤：無，這些指令不是 Wukong 宣告提供的工具，Node 與 npm 本身仍在；狀態欄依流程在審查後更新，涉及檔案只是索引） | agent 若依賴這些間接指令需自行安裝；不影響 SCN-001～SCN-005 |
| TBD-6 | 審查 review-9daf23a 的建議：S-1 餘缺（兩支測試腳本的註解與 fail 訊息仍說 2.x 換 Node 會 NODE_MODULE_VERSION）、N-6（重跑同步的檢查在第二次同步失敗時也會通過）、N-7（apt 檢查抓不到 nodejs;、npm=版本、接續區塊夾註解行等寫法） | 已解決（2026-12-09 使用者選建議：S-1 餘缺與 N-6 修正，見 implementation-plan.md 步驟 7；N-7 不修，追蹤：無，兩個 Dockerfile 目前的寫法都抓得到，映像實際的套件另有 smoke 與 SCN-002 的實查證據） | SCN-002、SCN-003、SCN-005 |
| TBD-7 | PR 52 外部審查（ChatGPT 第一輪，PASS，審查 HEAD 4728e17）P3-1：Memoria runtime 的基底 node:{NODE_MAJOR}-bookworm-slim 是浮動 tag，同版本重建可能拿到不同 Node 小版本 | 不影響本次交付（2026-12-09 使用者照建議不修。追蹤：無，改動前就是這個寫法；NODE_MAJOR 可由使用者設定，無法釘單一 digest；Memoria 本體以 npm install -g 安裝時依賴仍在建置當下解析，只釘 Node 也不會可重現；compose 只在 tag 不存在時建置，Memoria 2.0.0 只要求 22.16 以上） | 不同主機建出的 runtime 可能 Node 小版本不同；不影響 SCN-001～SCN-005 |
| TBD-8 | 同一份外部審查 P3-2：memoria-vector-sync 判定 nothing new 時沒有一併檢查 ingest 的 ok 欄位 | 不影響本次交付（2026-12-09 使用者照建議不修。追蹤：無，Memoria 2.0.0 的 vector-ingest.mjs 只輸出 ok 為 true 的結果，失敗時以非 0 結束，memoria-vector-sync.sh 有 set -euo pipefail，非 0 時不會走到這個判定） | 上游日後改變輸出契約時才可能誤判；不影響 SCN-003 |

## Timeline

| 日期 | 異動 |
|------|------|
| 2026-12-09 | 建立 issue 文件；SCN-001～SCN-004 核准（來源見核准紀錄） |
| 2026-12-09 | 步驟 1 探測後修訂規格並重新核准（舊基線 c1e033f）：SCN-003 的 WAL 判定改用檔頭；SCN-004 改為鎖住 1.x 時明確失敗並保留舊版；原 SCN-004 的重建行為移到 SCN-005 |

---
**建立日期**: 2026-12-09  
**分級**: Medium  
**風險**: High\
**狀態**: 已完成（review-e4572c9）
