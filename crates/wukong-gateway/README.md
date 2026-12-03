# wukong-gateway

> 柱 2 ──「齊天大聖・肉身」：執行閘道（函式庫）

驅動 OpenCode V2（版本由 `release/runtime-inputs.env` 釘選）或可設定的 agent CLI，並提供統一 CLI 共用的設定/介面零件。
**純 lib**（`wukong` 進入點由 `wukong-cli` 提供）。

## 提供的零件

| 模組 | 內容 |
| :--- | :--- |
| `backend` | `AiBackend` trait、`AgentRequest`/`AgentResponse`、`AgentBackend`（三種 backend 的 enum）、`build_backend_from_env`、`AgentCliBackend`、`assemble_argv` |
| `local_process` | `LocalProcessBackend`：按需啟動私有的 `opencode serve`（隨機密碼），回合結束就停 |
| `opencode_server` | `OpencodeServerBackend`：連既有 V2 server（`/api/...`、basic auth），等背景 subagent 結束才收尾 |
| `stream` | `StreamEvent` 與事件解析（文字、思考、工具、問答（含權限詢問）、subagent 派出與回報） |
| `upstream_error` | 上游錯誤分類（模型下架、限流、連不到等） |
| `summarize` | `OpencodeSummarizer`：記憶整併用的摘要器 |
| `cli` | `Cli`（clap 參數與子命令）、`prompt_text()` |
| `config` | `GatewayConfig`（CLI > env > 預設）、`resolve` |
| `prompt` | `compose_prompt(hits, input)` — 記憶 context + 使用者輸入 |
| `workspace` | `workspace_dir()` — 工作區路徑 |
| `error` | `GatewayError` |

## AiBackend

```rust
pub trait AiBackend {
    async fn run(&self, req: AgentRequest) -> Result<AgentResponse, GatewayError>;
}
```

trait 另有串流、session 刪除與列表、壓縮、session 指令層等方法，預設實作讓不支援的 backend 照常可用。

`build_backend_from_env` 依環境選 backend：設了 `WUKONG_AGENT_SERVER_URL` 用 `OpencodeServerBackend`（必須同時有 `WUKONG_AGENT_SERVER_PASSWORD`）；命令是 `opencode run`（除了 `--model` 沒有其他旗標）用 `LocalProcessBackend`；其他命令或帶額外旗標的 opencode 命令走 `AgentCliBackend`。

`AgentCliBackend` 以子程序執行 `assemble_argv` 組出的命令（opencode 命令補上 `--standalone --print-logs --log-level error`，接續 session 時加 `-s <id>`），**不經 shell**（無跳脫/注入）、`stdin` 設為 null；非零退出 → `AgentFailed`。它與 `LocalProcessBackend` 第一次呼叫前檢查 opencode 版本，1.x 直接回錯誤。

`wukong-runtime` 的 `run_turn` 建立在這個 trait 上，因此可用假 agent（`scripts/test-support/cli_backend.rs`）或 mock 測試。

詳見 [`docs/superpowers/specs/2026-06-05-wukong-gateway-design.md`](../../docs/superpowers/specs/2026-06-05-wukong-gateway-design.md)。
