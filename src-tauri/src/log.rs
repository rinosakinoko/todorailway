use std::path::PathBuf;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::fmt::format::FmtSpan;

const LOG_RETENTION_SECS: u64 = 7 * 24 * 60 * 60; // 7日

pub(crate) fn init_log_to_dir(log_dir: PathBuf, log_file_name: String) -> WorkerGuard {
    // 毎日ローテーション
    let file_appender = tracing_appender::rolling::daily(log_dir.clone(), log_file_name);
    // 非同期の書き込みのガードを作成(Drop時のバッファをフラシュするために必要)
    let (non_blocking, tracing_guard) = tracing_appender::non_blocking(file_appender);

    let init_res = tracing_subscriber::fmt()
        .json()
        .with_writer(non_blocking)
        .flatten_event(true)
        .with_current_span(true)
        .with_span_list(true)
        .with_target(true)
        .with_file(true)
        .with_line_number(true)
        .with_thread_names(true)
        .with_thread_ids(true)
        .with_span_events(FmtSpan::CLOSE)
        .try_init();

    if init_res.is_err() {
        tracing::warn!(
            "Failed to initialize file logging to {:?}, log may already be initialized. Error: {:?}",
            log_dir,
            init_res.err()
        );
    }

    delete_old_logs(log_dir.clone());

    tracing::info!(event = "todorailway.started", log_dir = %log_dir.display());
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
                        event = "log.delete_failed",
                        path = %entry.path().display(),
                        error = %e
                    );
                }
            }
        }
    }
}
