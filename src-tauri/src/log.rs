use std::path::PathBuf;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;

const LOG_RETENTION_SECS: u64 = 7 * 24 * 60 * 60; // 7日

pub(crate) fn init_log_to_dir(log_dir: PathBuf, log_file_name: String) -> WorkerGuard {
    // 毎日ローテーション
    let file_appender = tracing_appender::rolling::daily(log_dir.clone(), log_file_name);
    // 非同期の書き込みのガードを作成(Drop時のバッファをフラシュするために必要)
    let (non_blocking, tracing_guard) = tracing_appender::non_blocking(file_appender);

    let init_res = tracing_subscriber::fmt()
        .json()
        .with_writer(non_blocking)
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            EnvFilter::new(
                "warn,todorailway_tauri_lib=info,todorailway_engine=info,todorailway_core=info",
            )
        }))
        .flatten_event(true)
        .with_current_span(true)
        .with_span_list(true)
        .with_thread_names(true)
        .with_thread_ids(true)
        .try_init();

    if init_res.is_err() {
        tracing::warn!(
            event = "log.init.failed",
            message = "log may already be initialized",
            log_dir = %log_dir.display(),
            error = init_res.err().map(|e| e.to_string()).unwrap_or_default()
        );
    }

    delete_old_logs(log_dir.clone());

    tracing::debug!(event = "log.init.completed", log_dir = %log_dir.display());
    tracing_guard
}

fn delete_old_logs(log_dir: PathBuf) {
    let Ok(entries) = std::fs::read_dir(&log_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(modified) = entry.metadata().and_then(|m| m.modified()) else {
            continue;
        };
        let Ok(elapsaed) = modified.elapsed() else {
            continue;
        };
        if elapsaed.as_secs() > LOG_RETENTION_SECS {
            match std::fs::remove_file(entry.path()) {
                Ok(_) => {
                    tracing::info!(event = "log.deleted", path = %entry.path().display(),);
                }
                Err(e) => {
                    tracing::error!(
                        event = "log.delete.failed",
                        path = %entry.path().display(),
                        error = %e
                    );
                }
            }
        }
    }
}
