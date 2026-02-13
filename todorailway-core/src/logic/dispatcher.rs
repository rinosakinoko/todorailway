use crate::{
    error::{CoreError, RunningError},
    models::{dispatcher::TrainDispatcher, validated::ValidatedSchedule},
};
use chrono::{DateTime, Utc};
use std::sync::{Mutex, MutexGuard, OnceLock};

// 学習メモ：OnceLockはstatic変数の初期化のみをunsafeなしで安全に行うことができる型。
// Mutexを併用することで、内部可変性を安全に獲得することができ、「初期化は1度だけ、書き換えは誰でも何度でも」を実現可能
// そもそもstatic mut が危険な理由は、
// - データ競合の危険性
// - 所有権ルールの崩壊
// をコンパイラが防げないからであって、Mutexという型で無理やりそれを解決してしまえばよいのだ。
static GLOBAL_DISPATCHER: OnceLock<Mutex<Option<TrainDispatcher>>> = OnceLock::new();

// ----------------------
// 初期化など
// ----------------------

pub fn setup_global_dispatcher(schedule: ValidatedSchedule) -> Result<(), CoreError> {
    let mut lock = lock_global_dispatcher()?;
    *lock = Some(TrainDispatcher::from(&schedule));

    Ok(())
}

pub fn kill_global_dispatcher() -> Result<(), CoreError> {
    let mut lock = lock_global_dispatcher()?;
    *lock = None;

    Ok(())
}

// ----------------------
// 指示系
// ----------------------
pub fn proceed_next_timeline_element(now: DateTime<Utc>) -> Result<(), CoreError> {
    command_global_dispatcher(|d| d.proceed_next_timeline_element(now))
}

// ----------------------
// ヘルパー関数
// ----------------------

fn command_global_dispatcher<F>(f: F) -> Result<(), CoreError>
where
    F: FnOnce(&mut TrainDispatcher) -> Result<(), CoreError>,
{
    let mut lock = lock_global_dispatcher()?;

    // TODO: CoreErrorに修正
    let dispatcher = lock.as_mut().ok_or(RunningError::TrainDispatcherNotSet)?;

    f(dispatcher)?;

    Ok(())
}

fn lock_global_dispatcher() -> Result<MutexGuard<'static, Option<TrainDispatcher>>, CoreError> {
    let mutex = GLOBAL_DISPATCHER
        .get()
        .ok_or(RunningError::FailedToLockMutex)?;

    let lock = mutex.lock().map_err(|_| RunningError::FailedToLockMutex)?;
    Ok(lock)
}
