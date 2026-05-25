use std::path::PathBuf;

use tracing_appender::non_blocking::WorkerGuard;

const LOG_RETENTION_SECS: u64 = 7 * 24 * 60 * 60; // 7日

pub(crate) fn init_log_to_dir(log_dir: PathBuf, log_file_name: String) -> WorkerGuard {
    // 毎日ローテーション
    let file_appender = tracing_appender::rolling::daily(log_dir.clone(), log_file_name);
    // 非同期の書き込みのガードを作成(Drop時のバッファをフラシュするために必要)
    let (non_blocking, tracing_guard) = tracing_appender::non_blocking(file_appender);

    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_file(true)
        .with_line_number(true)
        .with_thread_names(true)
        .with_ansi(false) // Windowsのcmd.exeで見やすくするため
        .init();

    delete_old_logs(log_dir.clone());

    tracing::info!(
        "<<<<<<< [ Todorailway started ] >>>>>>> Logs will be written to: {:?}",
        log_dir
    );
    tracing_guard
}

fn delete_old_logs(log_dir: PathBuf) {
    let Ok(entries) = std::fs::read_dir(&log_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(created) = entry.metadata().and_then(|m| m.created()) else {
            continue;
        };
        let Ok(elapsaed) = created.elapsed() else {
            continue;
        };
        if elapsaed.as_secs() > LOG_RETENTION_SECS {
            let _ = std::fs::remove_file(entry.path());
            tracing::info!("Deleted old log file: {:?}", entry.path());
        }
    }
}
