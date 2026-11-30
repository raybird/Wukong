//! issue-0048：`wukong memory consolidate` 的摘要請求使用設定的預設模型，執行真正的
//! binary，agent 是記下參數的假腳本。
//!
//! 資料庫用 `WUKONG_MEMORY_DB` 指定（project.md 地雷 W-5）。

use std::path::Path;
use wukong_memory::{Memory, MemoryItem, MemoryKind, RememberInput};

/// 造兩筆可整併的記憶、寫入設定檔內容，跑一次整併，回傳假 agent 收到的參數。
async fn consolidate_with_settings(settings: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let dir: &Path = dir.path();
    let db_url = format!("sqlite://{}", dir.join("memory.db").display());
    let memory = Memory::open(&db_url).await.unwrap();
    for text in ["a", "b"] {
        memory
            .remember(RememberInput {
                scope: "project:X".to_string(),
                session_id: Some("ses_1".to_string()),
                items: vec![MemoryItem {
                    kind: MemoryKind::Event,
                    text: text.to_string(),
                    importance: None,
                    dedupe_key: None,
                }],
            })
            .await
            .unwrap();
    }
    std::fs::write(dir.join("settings.json"), settings).unwrap();
    std::fs::write(
        dir.join("agent.sh"),
        "state=$1\nshift\nfor arg in \"$@\"; do printf '%s\\n' \"$arg\" >> \"$state/argv\"; done\nprintf 'summary\\n'\n",
    )
    .unwrap();

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_wukong"))
        .args(["memory", "consolidate", "--scope", "project:X"])
        .current_dir(dir)
        .env("HOME", dir)
        .env("WUKONG_WORKSPACE", dir)
        .env("WUKONG_MEMORY_DB", &db_url)
        .env("WUKONG_SETTINGS_FILE", dir.join("settings.json"))
        .env(
            "WUKONG_AGENT_CMD",
            format!("sh {} {}", dir.join("agent.sh").display(), dir.display()),
        )
        .env_remove("WUKONG_AGENT_SERVER_URL")
        .env_remove("WUKONG_EMBED")
        .env_remove("WUKONG_MD_DIR")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "consolidate failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let snapshot = memory.snapshot(Some("project:X")).await.unwrap();
    assert_eq!(snapshot.consolidation_candidates, 0);
    std::fs::read_to_string(dir.join("argv"))
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

fn model_of(argv: &[String]) -> Option<&str> {
    argv.windows(2)
        .find(|pair| pair[0] == "--model")
        .map(|pair| pair[1].as_str())
}

// SCN-003
#[tokio::test]
async fn manual_consolidation_uses_the_default_model() {
    let argv = consolidate_with_settings(r#"{"agent":{"default_model":"provider/model"}}"#).await;
    assert_eq!(model_of(&argv), Some("provider/model"));
}

// SCN-004
#[tokio::test]
async fn manual_consolidation_without_a_default_model_names_none() {
    let argv = consolidate_with_settings(r#"{"agent":{}}"#).await;
    assert_eq!(model_of(&argv), None);
}

// SCN-008
#[tokio::test]
async fn manual_consolidation_with_broken_settings_behaves_like_a_turn() {
    let argv = consolidate_with_settings("{").await;
    assert_eq!(model_of(&argv), None);
}
