# Issue 48 隔離檢查紀錄

判準：假模型實際收到的 model 欄位。拋棄式容器、無網路、合成資料。腳本見 [probe.sh](./probe.sh)、[probe.py](./probe.py)。

## 紅燈基線（步驟 1，2026-11-30）

- 被測版本：`ghcr.io/raybird/wukong:v0.26.0`（image 9d6d8a19d1eb）內建 binary；`git diff v0.26.0 0ed74e8 -- crates scripts Cargo.toml Cargo.lock Dockerfile` 無差異。
- 命令：`docs/issues/issue-0048/probe.sh ghcr.io/raybird/wukong:v0.26.0`
- 結果：2/9 PASS。通過的是對照組（回合用到 Wukong 預設模型）與 SCN-004；其餘整併檢查都打到 OpenCode 預設模型 `dflt`。

```text
opencode v2.3.2
PASS  對照組：對話回合使用 Wukong 預設模型  expected=True observed=True
      回合期間收到的模型=['wk-a']
FAIL  SCN-003 CLI 手動整併  expected=['wk-a'] observed=['dflt']
FAIL  SCN-002 排程整併工作  expected=['wk-a'] observed=['dflt']
PASS  SCN-004 沒有預設模型  expected=['dflt'] observed=['dflt']
FAIL  SCN-001 自動整理  expected=['wk-a'] observed=['dflt']
FAIL  SCN-005 改預設模型不重啟  expected=['wk-b'] observed=['dflt']
FAIL  SCN-006 設定檔損壞時不送摘要請求  expected=[] observed=['dflt']
      候選筆數 前=2 後=0
FAIL  SCN-006 設定修好後恢復  expected=['wk-a'] observed=[]
FAIL  SCN-006 --once 設定檔損壞  expected=[] observed=['dflt']

2/9 PASS
-- schedulerd 整理相關 log（僅供參考，不作判準）
memory_consolidated scope=user:auto1 summaries=1 pruned=2
memory maintenance completed scopes=4 summaries=1 pruned=8
memory_consolidated scope=user:auto2 summaries=1 pruned=2
memory maintenance completed scopes=5 summaries=1 pruned=2
memory_consolidated scope=user:bad1 summaries=1 pruned=2
memory maintenance completed scopes=6 summaries=1 pruned=2
```
