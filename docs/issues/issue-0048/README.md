# Issue 48 - 記憶整併使用設定的預設模型

## 概述

記憶整併的摘要請求固定不帶模型（`crates/wukong-gateway/src/summarize.rs` 的 `model: None`），所以落到 OpenCode 自己的預設模型，不受 `settings.json` 的 `agent.default_model` 影響。免費額度受限時每輪整併失敗；額度可用時，記憶內容會送到使用者沒有選擇的模型。

目標：自動整理、排程的整併工作、CLI 手動整併三條路徑改用設定的預設模型。

不做：摘要專用模型設定、維護排程的個別模型設定、手動 `/compact` 的模型（見 TBD-1）。

平台 issue：<https://github.com/raybird/Wukong/issues/48>。內文原列的「部署驗收」依 2026-11-30 第 3 題改為隔離容器驗收；內文寫的分級 Small 依 project.md「規模判定」改判 Medium（跨多個 crate、沿既有相依方向、沒有 schema 變更）。

## 現況

**現行 review**: review-605d448.md

## 關鍵差異

| 項目 | 變更前 | 變更後 |
|------|--------|--------|
| 摘要請求的模型 | 不指定 | 設定的預設模型；沒設定時不指定 |
| schedulerd 自動整理讀設定 | 不讀 | 每次整理前重讀 |
| 設定檔損壞時的自動整理 | 照常送出（不指定模型） | 跳過本輪並記警告 |

## 涉及檔案

### wukong-gateway
- `crates/wukong-gateway/src/summarize.rs` - 摘要請求帶模型

### wukong-runtime
- `crates/wukong-runtime/src/maintenance.rs` - 兩個整併入口接收模型

### wukong-scheduler、wukong-cli、wukong-schedulerd
- `crates/wukong-scheduler/src/executor.rs` - 整併工作傳入預設模型
- `crates/wukong-cli/src/main.rs` - `memory consolidate` 傳入預設模型
- `crates/wukong-schedulerd/src/main.rs`、`crates/wukong-schedulerd/src/auto_maintenance.rs` - 整理前重讀設定、讀不到就跳過

### 文件
- `CHANGELOG.md`、`docs/memory.md`、`AGENTS.md`

## Gherkin 驗收劇本

```gherkin
Feature: 記憶整併使用設定的預設模型

  @SCN-001
  Scenario: 自動整理使用預設模型
    Given 設定檔的預設模型是模型 A，某個 scope 的整併候選達到門檻
    When wukong-schedulerd 執行自動整理
    Then 摘要請求使用模型 A
    And 摘要寫入記憶，被併入的來源記憶清除

  @SCN-002
  Scenario: 排程的整併工作使用預設模型
    Given 預設模型是模型 A，有一個 consolidate 維護排程
    When 該排程到期執行或手動 trigger
    Then 摘要請求使用模型 A

  @SCN-003
  Scenario: CLI 手動整併使用預設模型
    Given 預設模型是模型 A
    When 執行 wukong memory consolidate
    Then 摘要請求使用模型 A

  @SCN-004
  Scenario: 沒有設定預設模型
    Given 設定檔沒有預設模型
    When 任一整併路徑執行
    Then 摘要請求不指定模型，由 OpenCode 預設模型處理

  @SCN-005
  Scenario: 變更預設模型後不需重啟
    Given 常駐的 wukong-schedulerd 啟動時預設模型是模型 A
    When 預設模型改成模型 B 之後執行下一次自動整理
    Then 摘要請求使用模型 B

  @SCN-006
  Scenario: 設定檔損壞時跳過自動整理
    Given 設定檔無法解析
    When wukong-schedulerd（常駐或 --once）到了自動整理時間
    Then 不送出摘要請求，記憶保持原狀，log 記一行警告
    And 過期的聊天 live event 照常清理
    And 設定檔修好後的下一次整理恢復執行

  @SCN-007
  Scenario: 預設模型寫法錯誤
    Given 預設模型缺少 provider 前綴
    When 整併執行
    Then 結果與對話回合相同：server 與本機 backend 不切換模型，由 OpenCode 預設模型處理
    And 不另外檢查或報錯

  @SCN-008
  Scenario: CLI 手動整併遇到損壞的設定檔
    Given 設定檔無法解析
    When 執行 wukong memory consolidate
    Then 行為與對話回合相同：不指定模型，指令照常執行
```

## Gherkin 核准紀錄

- **核准 commit**: 0ed74e8
- **核准來源**: 2026-11-30 使用者看過對話中的建議內容（三條路徑改用預設模型、每次執行重讀設定且不需重啟、沒設定時維持現行、以測試確認摘要請求帶不帶模型、不做摘要專用模型、`/compact` 列為待查）後回覆「開 issue」，再以「/dev-cycle #48」要求推進（SCN-001～SCN-005）。同日逐題確認：第 1 題選建議「跳過本輪整理」（記警告、這輪不整理、修好後下一輪恢復、過期聊天事件照常清理、CLI 手動指令維持與對話回合相同）對應 SCN-006、SCN-008；第 2 題選建議「和對話回合一致」對應 SCN-007；第 3 題選建議「隔離容器驗收」（合併前用拋棄式容器與本機假模型跑真的 OpenCode，不碰正式部署、不送真實記憶，正式環境不列為驗收）決定驗證方式。

| Scenario | 核准日期 | 狀態 |
|----------|---------|------|
| SCN-001 | 2026-11-30 | 已核准 |
| SCN-002 | 2026-11-30 | 已核准 |
| SCN-003 | 2026-11-30 | 已核准 |
| SCN-004 | 2026-11-30 | 已核准 |
| SCN-005 | 2026-11-30 | 已核准 |
| SCN-006 | 2026-11-30 | 已核准 |
| SCN-007 | 2026-11-30 | 已核准 |
| SCN-008 | 2026-11-30 | 已核准 |

## 重構步驟概要

任務清單與狀態見 [implementation-plan.md](./implementation-plan.md)。

## 文件清單
- [implementation-plan.md](./implementation-plan.md)

## 風險與首要驗證

- **最大風險**：整併改成能成功執行後，摘要請求實際沒有打到設定的模型，記憶內容仍送到沒選的模型，而來源記憶在摘要寫入後會被清除。
- **風險等級與理由**：High。涉及記憶內容送往哪個外部模型，整併又會清除來源記憶（不可逆）。整併與刪除邏輯本身不改，空白摘要已有防護。
- **首要驗證**：主要實作前，在拋棄式容器用真的 OpenCode 2.3.2 與本機假模型（兩個可區分的模型）跑現行版本：對話回合打到設定的模型，`memory consolidate` 打到 OpenCode 預設模型。
- **選擇理由**：以假模型實際收到的請求判斷模型，不依賴 Wukong 自己的 log；同一套環境先給出紅燈基線與對照組，修改後再拿綠燈。
- **完成證據**：修改後假模型收到的摘要請求模型與設定值一致（SCN-001～SCN-006），沒設定時為 OpenCode 預設模型；現行版本的同一組檢查在整併路徑上失敗。

## 待確認事項

| 編號 | 事項 | 狀態 | 影響 |
|------|------|------|------|
| TBD-1 | 手動 `/compact` 實際使用哪個模型：server backend 的 compact_session 不把指定模型傳給 OpenCode，對話路徑呼叫時也傳 None | 待確認 | 本次範圍不含；不影響 SCN-001～SCN-008 |
| TBD-2 | 預設模型寫法錯誤時，server 與本機 backend 的整併由 OpenCode 預設模型處理；純 CLI backend 整併失敗、來源記憶保留 | 不影響本次交付（2026-11-30 使用者第 2 題決定與對話回合一致。同日依審查建議 SF-3 決定修正敘述。追蹤：無，刻意維持與回合相同的行為） | SCN-007 |
| TBD-3 | schedulerd 以 --once 執行且設定檔損壞時，排程工作（含整併工作）仍以不指定模型執行 | 不影響本次交付（2026-11-30。追蹤：無，docker-compose.yml 以常駐模式啟動 schedulerd，常駐模式讀不到設定時整輪不執行工作；--once 這段是既有行為，第 1 題只涵蓋自動整理） | SCN-006 |
| TBD-4 | 審查建議 SF-1：純 CLI backend 的標題請求把完整整併 prompt 送到同一 provider 的另一個小模型；v0.26.0 與對話回合同樣如此，server 與本機 backend 沒有 | 不影響本次交付（2026-11-30 使用者決定另開追蹤 issue。追蹤：https://github.com/raybird/Wukong/issues/49） | 純 CLI backend 的記憶內容仍可能送到沒選的模型；SCN-001～SCN-003 的摘要請求不受影響 |
| TBD-5 | 審查建議 SF-2、N-1～N-4：隔離腳本未斷言 --once 的離開碼與警告、建置命令漏記 CARGO_PROFILE_DEV_DEBUG=0、少數不帶模型與關閉維護的測試案例、兩個 crate 的測試輔助程式重複 | 不影響本次交付（2026-11-30 使用者決定不修、在 PR 說明。追蹤：無，對應行為審查時已實測通過，完整建置命令寫在 PR，重複只在測試且出現第三處再抽共用） | SCN-004、SCN-006 的回歸保護較弱 |

## Timeline

| 日期 | 異動 |
|------|------|
| 2026-11-30 | 建立 issue 文件；SCN-001～SCN-008 核准（來源見核准紀錄） |

---
**建立日期**: 2026-11-30  
**分級**: Medium  
**風險**: High\
**狀態**: 已完成（review-605d448）
