mod auto_maintenance;
mod notify;
mod session_retention;

use clap::Parser;
use std::io::Write;
use std::time::Duration;
use tokio::time::interval;
use wukong_chat_history::ChatHistoryStore;
use wukong_gateway::backend::{build_backend_from_env, AgentBackend};
use wukong_gateway::config::{default_scope, GatewayConfig};
use wukong_gateway::workspace_dir;
use wukong_memory::Memory;
use wukong_runtime::util::now_unix;
use wukong_scheduler::{
    ClaimedJobOutcome, ExecutionContext, ExecutionOutput, Job, PermissionPolicy, SchedulerStore,
};
use wukong_tg_client::client::ReqwestTgClient;

#[derive(Debug, Parser)]
#[command(name = "wukong-schedulerd", about = "Wukong scheduler daemon")]
struct Cli {
    /// Override the memory database URL.
    #[arg(long)]
    db: Option<String>,
    /// Override the agent command (whitespace-separated, e.g. "opencode run").
    #[arg(long = "agent-cmd")]
    agent_cmd: Option<String>,
    /// Default base scope for runtime config.
    #[arg(long)]
    scope: Option<String>,
    /// Seconds between scheduler scans.
    #[arg(long, default_value_t = 60)]
    tick_secs: u64,
    /// Seconds before a claimed job lease expires.
    #[arg(long, default_value_t = 300)]
    lease_secs: i64,
    /// Maximum jobs to claim per scan.
    #[arg(long, default_value_t = 10)]
    limit: i64,
    /// Run one scan and exit.
    #[arg(long)]
    once: bool,
    /// Seconds between automatic memory maintenance passes.
    #[arg(long)]
    maintenance_interval_secs: Option<u64>,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli).await {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

async fn run(cli: Cli) -> Result<(), String> {
    let mut cfg = resolve_config(&cli);
    let settings_path = wukong_settings::default_settings_path();
    let settings = wukong_settings::load_settings(&settings_path).unwrap_or_default();
    let agent_settings = wukong_settings::effective_agent_settings(&settings);
    cfg.apply_default_model(agent_settings.default_model.as_deref());
    wukong_runtime::bootstrap::prepare_workspace_assets();
    let memory = wukong_runtime::bootstrap::open_memory_from_env(&cfg.db_url).await?;
    let backend = build_backend_from_env(cfg.agent_command.clone(), workspace_dir())
        .map_err(|e| e.to_string())?;
    let store = SchedulerStore::open(&cfg.db_url)
        .await
        .map_err(|e| e.to_string())?;
    match clear_orphan_scopes(&store, &memory, cli.once).await {
        Ok(0) => {}
        Ok(n) => eprintln!("cleared {n} orphan scheduled-turn scope(s)"),
        Err(e) => eprintln!("warning: orphan scheduled-turn scope cleanup failed: {e}"),
    }
    let history = match ChatHistoryStore::open(&cfg.db_url).await {
        Ok(store) => Some(store),
        Err(e) => {
            eprintln!("warning: chat history disabled for scheduler: {e}");
            None
        }
    };
    let worker_id = format!("schedulerd-{}-{}", std::process::id(), uuid::Uuid::new_v4());
    let notifier = build_notifier();

    if cli.once {
        run_scan(
            &store,
            &memory,
            &backend,
            &cfg,
            &worker_id,
            cli.lease_secs,
            cli.limit,
            notifier.as_ref(),
            history.as_ref(),
        )
        .await?;
        run_memory_maintenance(
            &memory,
            &backend,
            history.as_ref(),
            auto_maintenance::AutoMaintenanceConfig::from_env(),
            wukong_runtime::util::now_unix(),
            &mut cfg,
            &settings_path,
        )
        .await?;
        return Ok(());
    }

    let mut ticks = interval(Duration::from_secs(cli.tick_secs));
    let maintenance_config = auto_maintenance::AutoMaintenanceConfig::from_env();
    let mut maintenance_ticks = interval(Duration::from_secs(
        cli.maintenance_interval_secs
            .unwrap_or(maintenance_config.interval_secs)
            .max(1),
    ));
    let retention_policy = session_retention::active_policy(
        &backend,
        wukong_runtime::session_retention::RetentionPolicy::from_env(),
        wukong_runtime::session_retention::retention_days_configured(),
    );
    let retention_interval = session_retention::interval();
    match retention_policy {
        Ok(policy) => eprintln!(
            "opencode session retention enabled retention_days={} first_run_in_secs={} interval_secs={}",
            policy.retention_days,
            retention_interval.as_secs(),
            retention_interval.as_secs()
        ),
        Err(reason) => eprintln!("opencode session retention disabled ({reason})"),
    }
    let retention_policy = retention_policy.ok();
    let mut retention_ticks = session_retention::ticker(retention_interval);
    loop {
        tokio::select! {
            _ = ticks.tick() => {
                if let Err(e) = refresh_model_settings(&mut cfg, &settings_path) {
                    eprintln!("warning: scheduler settings reload failed: {e}");
                    continue;
                }
                if let Err(e) = run_scan(&store, &memory, &backend, &cfg, &worker_id, cli.lease_secs, cli.limit, notifier.as_ref(), history.as_ref()).await {
                    eprintln!("warning: scheduler scan failed: {e}");
                }
            }
            _ = maintenance_ticks.tick() => {
                if let Err(e) = run_memory_maintenance(
                    &memory,
                    &backend,
                    history.as_ref(),
                    auto_maintenance::AutoMaintenanceConfig::from_env(),
                    wukong_runtime::util::now_unix(),
                    &mut cfg,
                    &settings_path,
                )
                .await
                {
                    eprintln!("warning: memory maintenance failed: {e}");
                }
            }
            _ = retention_ticks.tick() => {
                if let Some(policy) = retention_policy {
                    if let Err(e) = session_retention::run_once(&memory, &backend, policy, &cfg.db_url).await {
                        eprintln!("warning: opencode session retention failed: {e}");
                    }
                }
            }
            _ = shutdown_signal() => {
                eprintln!("wukong-schedulerd stopping");
                break;
            }
        }
    }
    Ok(())
}

/// issue-0028：live event 只給 Web 即時觀看，Web 從最新的 id 開始讀，超過一天的不會
/// 再有人讀。
const LIVE_EVENT_RETENTION_SECS: i64 = 24 * 60 * 60;

async fn run_memory_maintenance(
    memory: &Memory,
    backend: &AgentBackend,
    history: Option<&ChatHistoryStore>,
    policy: auto_maintenance::AutoMaintenanceConfig,
    now: i64,
    cfg: &mut GatewayConfig,
    settings_path: &std::path::Path,
) -> Result<(), String> {
    // live event 不屬於記憶，`WUKONG_MEMORY_AUTO_MAINTENANCE` 關不掉它；失敗也不擋記憶維護。
    if let Some(history) = history {
        match history
            .prune_live_events_before(now - LIVE_EVENT_RETENTION_SECS)
            .await
        {
            Ok(0) => {}
            Ok(deleted) => eprintln!("chat live events pruned deleted={deleted}"),
            Err(e) => eprintln!("warning: chat live event prune failed: {e}"),
        }
    }
    // issue-0048：摘要請求用目前的預設模型。讀不到設定就跳過這一輪，記憶內容不送到沒選的
    // 模型，也不沿用舊模型；下一輪再試。
    if policy.enabled {
        if let Err(e) = refresh_model_settings(cfg, settings_path) {
            eprintln!("warning: memory maintenance skipped, settings reload failed: {e}");
            return Ok(());
        }
    }
    let model = cfg.default_model.as_deref();
    let report = auto_maintenance::run_once(memory, backend, policy, model).await?;
    if report.summaries_created > 0 || report.memories_pruned > 0 {
        eprintln!(
            "memory maintenance completed scopes={} summaries={} pruned={}",
            report.scopes_checked, report.summaries_created, report.memories_pruned
        );
    }
    Ok(())
}

/// issue-0022：排程在執行中被刪除、行程又在回合結束前結束時，它的 scope 沒有人清。
/// 只在常駐模式啟動時做一次，`--once` 不做。
async fn clear_orphan_scopes(
    store: &SchedulerStore,
    memory: &Memory,
    once: bool,
) -> Result<u64, String> {
    if once {
        return Ok(0);
    }
    wukong_scheduler::clear_orphan_turn_scopes(store, memory)
        .await
        .map_err(|e| e.to_string())
}

async fn claim_ready_jobs(
    store: &SchedulerStore,
    backend: &AgentBackend,
    now: i64,
    worker_id: &str,
    lease_secs: i64,
    limit: i64,
) -> Result<Vec<Job>, String> {
    backend.check_ready().await.map_err(|e| e.to_string())?;
    store
        .claim_due_jobs(now, worker_id, lease_secs, limit)
        .await
        .map_err(|e| e.to_string())
}

#[allow(clippy::too_many_arguments)]
async fn run_scan(
    store: &SchedulerStore,
    memory: &Memory,
    backend: &AgentBackend,
    cfg: &GatewayConfig,
    worker_id: &str,
    lease_secs: i64,
    limit: i64,
    notifier: Option<&ReqwestTgClient>,
    history: Option<&ChatHistoryStore>,
) -> Result<(), String> {
    let now = now_unix();
    // issue-0022：每輪都檢查，行程在 lease 到期前就重啟時，舊 run 也會在 lease 到期後被標記。
    // `--once` 也會標記。啟動時不另外檢查，所以設定檔讀不到、主迴圈跳過掃描時，標記也跟著延後。
    let interrupted = store
        .interrupt_stale_runs(now)
        .await
        .map_err(|e| e.to_string())?;
    if interrupted > 0 {
        eprintln!("marked {interrupted} stale scheduler run(s) as interrupted");
    }
    let jobs = claim_ready_jobs(store, backend, now, worker_id, lease_secs, limit).await?;
    for job in jobs {
        let ctx = ExecutionContext {
            memory,
            backend,
            base_config: cfg,
            permission_policy: PermissionPolicy::from_env(),
        };
        let outcome = wukong_scheduler::run_claimed_job(store, &ctx, &job, worker_id, lease_secs)
            .await
            .map_err(|e| e.to_string())?;
        let Some(output) = deliverable_output(&job.id, outcome) else {
            continue;
        };
        if output.success {
            eprintln!("job {} succeeded", job.id);
        } else {
            eprintln!("job {} failed: {}", job.id, output.message);
        }
        // Best-effort delivery to the originating Telegram chat; a push failure
        // must not fail the job (which already ran and is recorded).
        if let Some(client) = notifier {
            match notify::notify_turn_result_with_history(client, history, &job, &output).await {
                Ok(true) => eprintln!("job {} result delivered to telegram", job.id),
                Ok(false) => {}
                Err(e) => eprintln!("warning: telegram delivery for job {} failed: {e}", job.id),
            }
        }
        let _ = std::io::stderr().flush();
    }
    Ok(())
}

/// 決定一個 job 的結果要不要記成 succeeded／failed 並送通知；不送的情況在這裡印出原因。
fn deliverable_output(job_id: &str, outcome: ClaimedJobOutcome) -> Option<ExecutionOutput> {
    match outcome {
        ClaimedJobOutcome::Completed(output) => Some(output),
        ClaimedJobOutcome::NotHeld => {
            eprintln!(
                "warning: job {job_id} skipped: lease no longer held when its turn came (taken by another worker, or the job was disabled, re-enabled or deleted while queued)"
            );
            None
        }
        ClaimedJobOutcome::Deleted(output) => {
            eprintln!("job {job_id} was deleted while running; cleared its scope");
            Some(output)
        }
        ClaimedJobOutcome::LeaseLost(_) => {
            eprintln!("warning: job {job_id} lease was taken by another worker before completion");
            None
        }
    }
}

/// Build the optional Telegram notifier. Disabled when `WUKONG_SCHED_NOTIFY=0`
/// or when no Telegram token is configured (the daemon still runs all jobs).
fn build_notifier() -> Option<ReqwestTgClient> {
    if std::env::var("WUKONG_SCHED_NOTIFY").as_deref() == Ok("0") {
        eprintln!("🐵 scheduler 通知停用：WUKONG_SCHED_NOTIFY=0");
        return None;
    }
    let path = wukong_settings::default_settings_path();
    let file = wukong_settings::load_settings(&path).unwrap_or_default();
    let token = wukong_settings::effective_telegram_settings(&file)
        .token
        .trim()
        .to_string();
    if token.is_empty() {
        eprintln!("🐵 scheduler 通知停用：未設定 Telegram token（WUKONG_TG_TOKEN 或 settings）");
        None
    } else {
        Some(ReqwestTgClient::new(&token))
    }
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        let mut sigterm = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("install SIGTERM handler");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = sigterm.recv() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

// Reload before claiming jobs and before memory maintenance so UI model changes take effect
// without a restart. Invalid settings must not run jobs or maintenance with a stale model.
fn refresh_model_settings(
    cfg: &mut GatewayConfig,
    path: &std::path::Path,
) -> Result<(), wukong_settings::SettingsError> {
    let settings = wukong_settings::load_settings(path)?;
    let agent = wukong_settings::effective_agent_settings(&settings);
    cfg.apply_default_model(agent.default_model.as_deref());
    Ok(())
}

fn resolve_config(cli: &Cli) -> GatewayConfig {
    GatewayConfig {
        scope: cli.scope.clone().unwrap_or_else(default_scope),
        db_url: cli
            .db
            .clone()
            .or_else(|| std::env::var("WUKONG_MEMORY_DB").ok())
            .unwrap_or_else(wukong_runtime::util::default_db_url),
        agent_command: cli
            .agent_cmd
            .clone()
            .or_else(|| std::env::var("WUKONG_AGENT_CMD").ok())
            .map(|s| split_ws(&s))
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| vec!["opencode".to_string(), "run".to_string()]),
        default_model: None,
        thinking: std::env::var("WUKONG_THINKING").as_deref() != Ok("0"),
        recall_top_k: 5,
        stream: false,
    }
}

fn split_ws(s: &str) -> Vec<String> {
    s.split_whitespace().map(|t| t.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use wukong_scheduler::{Job, JobKind, NewJob, RunStatus};

    /// issue-0028 SCN-008、SCN-009：維護迴圈刪掉建立超過 24 小時的 live event，而且
    /// 關閉記憶自動維護也照樣刪。backend 是不能執行的命令：記憶維護若沒有被關掉、真的
    /// 去跑摘要，就會失敗。
    #[tokio::test]
    async fn maintenance_prunes_day_old_live_events_even_with_memory_maintenance_off() {
        let file = NamedTempFile::new().unwrap();
        let db_url = format!("sqlite://{}", file.path().display());
        let memory = Memory::open(&db_url).await.unwrap();
        let history = ChatHistoryStore::open(&db_url).await.unwrap();
        let now = 1_800_000_000;
        for (content, created_at) in [
            ("older than a day", now - 86_401),
            ("exactly a day", now - 86_400),
            ("recent", now - 10),
        ] {
            history
                .insert_live_event("user:tg-1", "answer", None, content, None, created_at)
                .await
                .unwrap();
        }
        let backend = AgentBackend::Cli(wukong_gateway::backend::AgentCliBackend {
            command: vec!["command-that-must-not-run".to_string()],
            workspace: None,
        });
        let memory_maintenance_off =
            auto_maintenance::AutoMaintenanceConfig::from_values(Some("0"), None, None);

        run_memory_maintenance(
            &memory,
            &backend,
            Some(&history),
            memory_maintenance_off,
            now,
            &mut resolve_config(&Cli::parse_from(["wukong-schedulerd"])),
            std::path::Path::new("/nonexistent/settings.json"),
        )
        .await
        .unwrap();

        let left: Vec<String> = history
            .live_events_after("user:tg-1", 0, 100)
            .await
            .unwrap()
            .into_iter()
            .map(|event| event.content)
            .collect();
        assert_eq!(left, vec!["exactly a day", "recent"]);
    }

    #[test]
    fn model_settings_follow_changes_and_removal_without_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut cfg = resolve_config(&Cli::parse_from(["wukong-schedulerd"]));
        for model in [
            Some("opencode/old-model"),
            Some("opencode/big-pickle"),
            None,
        ] {
            let mut settings = wukong_settings::Settings::default();
            settings.agent.default_model = model.map(str::to_string);
            wukong_settings::save_settings(&path, &settings).unwrap();
            refresh_model_settings(&mut cfg, &path).unwrap();
            assert_eq!(cfg.default_model.as_deref(), model);
        }
        cfg.apply_default_model(Some("opencode/old-model"));
        std::fs::write(&path, "{").unwrap();
        assert!(refresh_model_settings(&mut cfg, &path).is_err());
        assert_eq!(cfg.default_model.as_deref(), Some("opencode/old-model"));
    }

    // issue-0017 SCN-004：執行中被刪除的回合照常記錄與送通知；lease 被接手的才跳過。
    #[test]
    fn deleted_job_output_is_still_delivered() {
        let output = |message: &str| ExecutionOutput {
            success: true,
            message: message.to_string(),
        };
        assert_eq!(
            deliverable_output("j", ClaimedJobOutcome::Deleted(output("提醒完成"))),
            Some(output("提醒完成"))
        );
        assert_eq!(
            deliverable_output("j", ClaimedJobOutcome::Completed(output("ok"))),
            Some(output("ok"))
        );
        assert_eq!(
            deliverable_output("j", ClaimedJobOutcome::LeaseLost(output("x"))),
            None
        );
        assert_eq!(deliverable_output("j", ClaimedJobOutcome::NotHeld), None);
    }

    async fn open_store() -> (NamedTempFile, SchedulerStore) {
        let file = NamedTempFile::new().unwrap();
        let url = format!("sqlite://{}", file.path().display());
        let store = SchedulerStore::open(&url).await.unwrap();
        (file, store)
    }

    async fn health_server() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buf = [0; 1024];
            let _ = socket.read(&mut buf).await.unwrap();
            socket
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 16\r\nConnection: close\r\n\r\n{\"healthy\":true}",
                )
                .await
                .unwrap();
        });
        format!("http://{addr}")
    }

    async fn due_job(store: &SchedulerStore) -> Job {
        store
            .add_job(NewJob {
                name: "due".to_string(),
                kind: JobKind::Turn {
                    scope: "project:test".to_string(),
                    prompt: "run".to_string(),
                    model: None,
                },
                cron: "* * * * *".to_string(),
            })
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn unavailable_backend_leaves_due_job_unclaimed() {
        let (_file, store) = open_store().await;
        let job = due_job(&store).await;
        let backend = AgentBackend::Server(
            wukong_gateway::opencode_server::OpencodeServerBackend::from_env(
                "http://127.0.0.1:1".to_string(),
                None,
            ),
        );

        let err = claim_ready_jobs(
            &store,
            &backend,
            job.next_run_at.unwrap(),
            "worker",
            300,
            10,
        )
        .await
        .unwrap_err();

        assert!(err.contains("health_check"), "{err}");
        assert!(store.recent_runs(None, 10).await.unwrap().is_empty());
        assert_eq!(store.get_job(&job.id).await.unwrap().unwrap(), job);
        assert_eq!(
            store
                .claim_due_jobs(job.next_run_at.unwrap(), "other", 300, 10)
                .await
                .unwrap()
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn retained_due_job_is_claimed_after_backend_recovers() {
        let (_file, store) = open_store().await;
        let job = due_job(&store).await;
        let unavailable = AgentBackend::Server(
            wukong_gateway::opencode_server::OpencodeServerBackend::from_env(
                "http://127.0.0.1:1".to_string(),
                None,
            ),
        );
        assert!(claim_ready_jobs(
            &store,
            &unavailable,
            job.next_run_at.unwrap(),
            "worker",
            300,
            10
        )
        .await
        .is_err());

        let available = AgentBackend::Server(
            wukong_gateway::opencode_server::OpencodeServerBackend::from_env(
                health_server().await,
                None,
            ),
        );
        let claimed = claim_ready_jobs(
            &store,
            &available,
            job.next_run_at.unwrap(),
            "worker",
            300,
            10,
        )
        .await
        .unwrap();

        assert_eq!(claimed, vec![job]);
    }

    // issue-0022 SCN-004：每輪掃描都把 lease 已到期的 running run 標成 interrupted，
    // 即使 backend 還沒準備好、這一輪取得不到排程；lease 還在別人手上的 run 不動。
    #[tokio::test]
    async fn each_scan_interrupts_runs_whose_lease_expired() {
        let (file, store) = open_store().await;
        let url = format!("sqlite://{}", file.path().display());
        let memory = Memory::open(&url).await.unwrap();
        let now = now_unix();
        // 已結束的 worker 在 600 秒前取得、lease 300 秒，現在已經到期。
        let stale = due_job(&store).await;
        store
            .claim_job(&stale.id, now - 600, "dead", 300)
            .await
            .unwrap()
            .unwrap();
        let stale_run = store.start_run(&stale.id, now - 600).await.unwrap();
        let held = due_job(&store).await;
        store
            .claim_job(&held.id, now, "other", 300)
            .await
            .unwrap()
            .unwrap();
        let held_run = store.start_run(&held.id, now).await.unwrap();
        let unavailable = AgentBackend::Server(
            wukong_gateway::opencode_server::OpencodeServerBackend::from_env(
                "http://127.0.0.1:1".to_string(),
                None,
            ),
        );
        let cfg = GatewayConfig {
            scope: "project:test".to_string(),
            db_url: url.clone(),
            agent_command: vec![],
            default_model: None,
            thinking: false,
            recall_top_k: 5,
            stream: false,
        };

        assert!(run_scan(
            &store,
            &memory,
            &unavailable,
            &cfg,
            "worker",
            300,
            10,
            None,
            None
        )
        .await
        .is_err());

        let status = |job: &Job, run_id: i64| {
            let store = &store;
            let job_id = job.id.clone();
            async move {
                let runs = store.recent_runs(Some(&job_id), 10).await.unwrap();
                let run = runs.into_iter().find(|run| run.id == run_id).unwrap();
                (run.status, run.message)
            }
        };
        assert_eq!(
            status(&stale, stale_run).await,
            (
                RunStatus::Interrupted,
                "scheduler process ended before the run completed".to_string()
            )
        );
        assert_eq!(status(&held, held_run).await.0, RunStatus::Running);
    }

    // issue-0022 SCN-005：常駐模式啟動時清掉排程已不存在的 scope，`--once` 不清。
    #[tokio::test]
    async fn orphan_scopes_are_cleared_only_for_daemon_mode() {
        let (file, store) = open_store().await;
        let memory = Memory::open(&format!("sqlite://{}", file.path().display()))
            .await
            .unwrap();
        let live = due_job(&store).await;
        let orphan = "agent:schedule-0b5c3a52-6f2e-4c55-9d0e-0a6f1e2b3c4d";
        let live_scope = format!("agent:schedule-{}", live.id);
        for scope in [orphan, live_scope.as_str()] {
            memory.set_agent_session(scope, "ses-1").await.unwrap();
        }

        assert_eq!(clear_orphan_scopes(&store, &memory, true).await.unwrap(), 0);
        assert!(memory.agent_session(orphan).await.unwrap().is_some());

        assert_eq!(
            clear_orphan_scopes(&store, &memory, false).await.unwrap(),
            1
        );
        assert_eq!(memory.agent_session(orphan).await.unwrap(), None);
        assert!(memory.agent_session(&live_scope).await.unwrap().is_some());
    }

    #[test]
    fn parses_once_flag_and_tuning() {
        let cli = Cli::try_parse_from([
            "wukong-schedulerd",
            "--once",
            "--tick-secs",
            "5",
            "--lease-secs",
            "30",
            "--limit",
            "2",
        ])
        .unwrap();
        assert!(cli.once);
        assert_eq!(cli.tick_secs, 5);
        assert_eq!(cli.lease_secs, 30);
        assert_eq!(cli.limit, 2);
    }

    #[test]
    fn parses_maintenance_interval_override() {
        let cli = Cli::try_parse_from(["wukong-schedulerd", "--maintenance-interval-secs", "30"])
            .unwrap();
        assert_eq!(cli.maintenance_interval_secs, Some(30));
    }

    #[test]
    fn resolve_config_uses_cli_overrides() {
        let cli = Cli::try_parse_from([
            "wukong-schedulerd",
            "--db",
            "sqlite://x.db",
            "--agent-cmd",
            "agent go",
            "--scope",
            "project:X",
        ])
        .unwrap();
        let cfg = resolve_config(&cli);
        assert_eq!(cfg.db_url, "sqlite://x.db");
        assert_eq!(
            cfg.agent_command,
            vec!["agent".to_string(), "go".to_string()]
        );
        assert_eq!(cfg.scope, "project:X");
    }

    /// 記下每次呼叫參數、回一段摘要的假 agent。
    fn recording_agent(dir: &std::path::Path) -> AgentBackend {
        let script = dir.join("agent.sh");
        std::fs::write(
            &script,
            "state=$1\nshift\nfor arg in \"$@\"; do printf '%s\\n' \"$arg\" >> \"$state/argv\"; done\nprintf 'summary\\n'\n",
        )
        .unwrap();
        AgentBackend::Cli(wukong_gateway::backend::AgentCliBackend {
            command: vec![
                "sh".to_string(),
                script.to_string_lossy().into_owned(),
                dir.to_string_lossy().into_owned(),
            ],
            workspace: None,
        })
    }

    /// 取走假 agent 到目前為止收到的 `--model` 值；沒被呼叫過時是 `None`。
    fn take_models(dir: &std::path::Path) -> Option<Vec<String>> {
        let path = dir.join("argv");
        let argv = std::fs::read_to_string(&path).ok()?;
        std::fs::remove_file(&path).unwrap();
        let lines: Vec<&str> = argv.lines().collect();
        Some(
            lines
                .windows(2)
                .filter(|pair| pair[0] == "--model")
                .map(|pair| pair[1].to_string())
                .collect(),
        )
    }

    async fn two_events(memory: &Memory, scope: &str) {
        for text in ["a", "b"] {
            memory
                .remember(wukong_memory::RememberInput {
                    scope: scope.to_string(),
                    session_id: Some("ses_1".to_string()),
                    items: vec![wukong_memory::MemoryItem {
                        kind: wukong_memory::MemoryKind::Event,
                        text: text.to_string(),
                        importance: None,
                        dedupe_key: None,
                    }],
                })
                .await
                .unwrap();
        }
    }

    async fn candidates(memory: &Memory, scope: &str) -> i64 {
        memory
            .snapshot(Some(scope))
            .await
            .unwrap()
            .consolidation_candidates
    }

    fn save_default_model(path: &std::path::Path, model: &str) {
        let mut settings = wukong_settings::Settings::default();
        settings.agent.default_model = Some(model.to_string());
        wukong_settings::save_settings(path, &settings).unwrap();
    }

    // issue-0048 SCN-001、SCN-005：每次整理前重讀設定，改模型不用重啟。
    #[tokio::test(flavor = "multi_thread")]
    async fn maintenance_reads_the_default_model_before_each_pass() {
        let dir = tempfile::tempdir().unwrap();
        let db_url = format!("sqlite://{}", dir.path().join("memory.db").display());
        let memory = Memory::open(&db_url).await.unwrap();
        let backend = recording_agent(dir.path());
        let settings = dir.path().join("settings.json");
        let mut cfg = resolve_config(&Cli::parse_from(["wukong-schedulerd"]));
        let policy = auto_maintenance::AutoMaintenanceConfig::from_values(None, None, Some("2"));

        for (scope, model) in [
            ("project:A", "provider/first"),
            ("project:B", "provider/second"),
        ] {
            two_events(&memory, scope).await;
            save_default_model(&settings, model);
            run_memory_maintenance(&memory, &backend, None, policy, 0, &mut cfg, &settings)
                .await
                .unwrap();
            assert_eq!(take_models(dir.path()), Some(vec![model.to_string()]));
            assert_eq!(candidates(&memory, scope).await, 0);
        }
    }

    // issue-0048 SCN-006：設定檔損壞時不呼叫模型、記憶不動、live event 照常清理，修好後恢復。
    #[tokio::test(flavor = "multi_thread")]
    async fn maintenance_is_skipped_while_settings_are_broken() {
        let dir = tempfile::tempdir().unwrap();
        let db_url = format!("sqlite://{}", dir.path().join("memory.db").display());
        let memory = Memory::open(&db_url).await.unwrap();
        let history = ChatHistoryStore::open(&db_url).await.unwrap();
        let now = 1_800_000_000;
        history
            .insert_live_event("user:tg-1", "answer", None, "old", None, now - 86_401)
            .await
            .unwrap();
        let backend = recording_agent(dir.path());
        let settings = dir.path().join("settings.json");
        std::fs::write(&settings, "{").unwrap();
        let mut cfg = resolve_config(&Cli::parse_from(["wukong-schedulerd"]));
        cfg.apply_default_model(Some("provider/stale"));
        let policy = auto_maintenance::AutoMaintenanceConfig::from_values(None, None, Some("2"));
        two_events(&memory, "project:A").await;

        run_memory_maintenance(
            &memory,
            &backend,
            Some(&history),
            policy,
            now,
            &mut cfg,
            &settings,
        )
        .await
        .unwrap();

        assert_eq!(take_models(dir.path()), None);
        assert_eq!(candidates(&memory, "project:A").await, 2);
        assert!(history
            .live_events_after("user:tg-1", 0, 100)
            .await
            .unwrap()
            .is_empty());

        save_default_model(&settings, "provider/fixed");
        run_memory_maintenance(
            &memory,
            &backend,
            Some(&history),
            policy,
            now,
            &mut cfg,
            &settings,
        )
        .await
        .unwrap();

        assert_eq!(
            take_models(dir.path()),
            Some(vec!["provider/fixed".to_string()])
        );
        assert_eq!(candidates(&memory, "project:A").await, 0);
    }
}
