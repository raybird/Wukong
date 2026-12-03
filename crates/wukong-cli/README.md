# wukong-cli

> 柱 4 ──「修成正果・金箍棒」：統一 CLI（`wukong` 二進位）

把三柱合為一個產品。一回合 = 取得 session lease → recall → 以 OpenCode V2 的 primary agent `wukong` 執行一次 → remember。

> 2026-11-26（#45）起不再有 planner 與協作鏈：悟空自己回答，或用 V2 的 subagent 派給五個角色；派工時 stderr 印出 subagent 的角色。人格、角色卡與能力說明在工作區的 `.opencode/agents/`，技能在 `.opencode/skills/`。

## 進入點

產生 `wukong` 二進位（workspace 內唯一的 `wukong` bin）：

```bash
wukong "幫我重構這個函式"     # 單次：stdout 顯示答案；悟空派工時 stderr 印出 🐵 悟空·fixer
wukong                        # 無參數 → 進入互動 REPL（多輪、session 接續、記憶累積）
```

REPL meta 指令：`/exit`、`/quit`、Ctrl-D 離開；`/scope <x>` 切換本 session 記憶 scope；空行略過。`/new`、`/compact`、`/providers`、`/models`、`/set_models` 與 Web、Telegram 共用（見 [各進入點](../../docs/entrypoints.md#chat-control-commands)）。

旗標與 `wukong-gateway::cli::Cli` 共用：`[PROMPT]...`、`--scope`、`--db`、`--agent-cmd`、`--no-stream`、`--no-thinking`、`--new`。另有 `memory`、`schedule`、`opencode` 子命令，完整說明見 [CLI 參考](../../docs/cli-reference.md)；子命令前不能帶全域旗標。

### 記憶維護子命令

無 prompt + 子命令 → 走維護路徑(不進 REPL)。

| 子命令 | 旗標 | 說明 |
| :--- | :--- | :--- |
| `memory snapshot` | `--scope` | 印健康快照(總數/類型/年齡/覆蓋率/候選數) |
| `memory consolidate` | `--scope`、`--dry-run` | 經 opencode 把零碎 event 聚合成 Summary;`--dry-run` 只列批次 |
| `memory prune` | `--scope`、`--dry-run` | 刪已摘要/低價值記憶;`--dry-run` 只列清單 |
| `memory export` | `--dir` | 依 DB 全量重建 markdown(未給 `--dir` 則用 `WUKONG_MD_DIR`) |

設 `WUKONG_MD_DIR` 後,每次對話的 remember 會同步把記憶鏡像成 per-scope markdown。

## 活動渲染（串流）

預設開啟：解析 OpenCode 的事件——文字片段印到 **stdout**、工具活動（`▸ 使用工具 …`）與思考過程印到 **stderr**，管線相容。`--no-stream` 或 `WUKONG_STREAM=0` 退回純文字一次輸出。

> 注意：opencode 目前不吐逐 token delta，故串流顆粒度為「訊息片段／步驟」級而非逐字打字機。

## 公開 API（lib）

```rust
use wukong_cli::{run_turn, TurnOutput};

// on_event 收串流事件；on_role 在悟空派出 subagent 時回呼該角色
let out: TurnOutput = run_turn(&memory, &backend, &cfg, "fix the bug", &mut |_| {}, &mut |_| {}).await?;
// out.text（回答）

// 互動迴圈（注入式輸入，可測）
use wukong_cli::repl::run_repl_loop;
```

- `run_turn*` 與 `TurnOutput`、`WukongError` 由 `wukong-runtime` 轉出；`run_turn_observed` 另有 `on_step`，在 subagent 回報時收到角色與產出，`*_with_attachments` 帶附件。人格、輸出要求與排程能力等說明在 `wukong_runtime::persona`
- `render::StreamRenderer` — 事件 → stdout/stderr 分流
- `repl::{run_repl_loop, classify_line, LineAction}` — REPL 迴圈與行解析
- `command::{parse_session_command, run_session_command}` — 共用的 chat control commands
- `WukongError` — 收斂 memory 與 backend 錯誤

依賴：`wukong-cli → { wukong-runtime, wukong-gateway, wukong-memory, wukong-scheduler, wukong-settings }`（單向，頂層）。

## 技能

`wukong-skills` 內嵌的技能在入口啟動時寫到工作區的 `.opencode/skills/`，模型依 description 自己以 V2 的 `skill` 工具載入（#45）。

同步 selected Superpowers 技能：

```bash
scripts/sync-superpowers.sh <commit-or-tag> --dry-run
scripts/sync-superpowers.sh <commit-or-tag>
```

詳見 [`docs/superpowers/specs/2026-06-05-wukong-cli-design.md`](../../docs/superpowers/specs/2026-06-05-wukong-cli-design.md)。
