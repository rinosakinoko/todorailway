use std::path::PathBuf;

use tracing_appender::non_blocking::WorkerGuard;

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

    tracing::info!(
        "Logging initialized. Logs will be written to: {:?}",
        log_dir
    );
    tracing_guard
}
