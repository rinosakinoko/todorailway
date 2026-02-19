use crate::{
    error::{CoreError, RunningError},
    models::{dispatcher::TrainDispatcher, validated::ValidatedSchedule},
};
use chrono::{DateTime, Utc};
use std::sync::{Mutex, MutexGuard, OnceLock};
use uuid::Uuid;

// 学習メモ：OnceLockはstatic変数の初期化のみをunsafeなしで安全に行うことができる型。
// Mutexを併用することで、内部可変性を安全に獲得することができ、「初期化は1度だけ、書き換えは誰でも何度でも」を実現可能
// そもそもstatic mut が危険な理由は、
// - データ競合の危険性
// - 所有権ルールの崩壊
// をコンパイラが防げないからであって、Mutexという型で無理やりそれを解決してしまえばよいのだ。
static TRAIN_DISPATCHER: OnceLock<Mutex<Option<TrainDispatcher>>> = OnceLock::new();

// ----------------------
// 初期化など
// ----------------------

pub fn setup_train_dispatcher(schedule: ValidatedSchedule) -> Result<(), CoreError> {
    let mut lock = lock_train_dispatcher()?;
    *lock = Some(TrainDispatcher::from(&schedule));

    Ok(())
}

pub fn kill_train_dispatcher() -> Result<(), CoreError> {
    let mut lock = lock_train_dispatcher()?;
    *lock = None;

    Ok(())
}

// ----------------------
// 指示系
// ----------------------
// === Path系 ===
pub fn activate_first_train_path() -> Result<(), CoreError> {
    command_train_dispatcher(|d| d.activate_first_train_path())
}

pub fn activate_train_path_from_id(id: Uuid) -> Result<(), CoreError> {
    command_train_dispatcher(|d| d.activate_train_path_from_id(id))
}

pub fn activate_train_path_from_now(now: DateTime<Utc>) -> Result<(), CoreError> {
    command_train_dispatcher(|d| d.activate_train_path_from_now(now))
}

/// 終了させたtimeline_elementのUuidを返す
pub fn finish_current_active_train_path() -> Result<Uuid, CoreError> {
    command_train_dispatcher(|d| d.finish_current_active_train_path())
}

pub fn proceed_next_train_path() -> Result<(), CoreError> {
    command_train_dispatcher(|d| d.proceed_next_train_path())
}

pub fn count_remaining_path() -> Result<usize, CoreError> {
    command_train_dispatcher(|d| d.count_remaining_path())
}

// === Element系 ===
pub fn activate_first_timeline_element(now: DateTime<Utc>) -> Result<(), CoreError> {
    command_train_dispatcher(|d| d.activate_first_timeline_element(now))
}

pub fn activate_timeline_element_from_id(id: Uuid, now: DateTime<Utc>) -> Result<(), CoreError> {
    command_train_dispatcher(|d| d.activate_timeline_element_from_id(id, now))
}

pub fn proceed_next_timeline_element(now: DateTime<Utc>) -> Result<(), CoreError> {
    command_train_dispatcher(|d| d.proceed_next_timeline_element(now))
}

/// 現在のpath_id及び、終了させたtimeline_elementのUuidを返す
/// DateTime<Utc> -> Result<(path_id, elem_id), CoreError>
pub fn finish_current_active_timeline_element(
    now: DateTime<Utc>,
) -> Result<(Uuid, Uuid), CoreError> {
    command_train_dispatcher(|d| d.finish_current_active_timeline_element(now))
}

pub fn count_remaining_timeline_element() -> Result<usize, CoreError> {
    command_train_dispatcher(|d| d.count_remaining_timeline_element())
}
// ----------------------
// ヘルパー関数
// ----------------------

fn command_train_dispatcher<F, T, E>(f: F) -> Result<T, CoreError>
where
    F: FnOnce(&mut TrainDispatcher) -> Result<T, E>,
    E: Into<CoreError>,
{
    let mut lock = lock_train_dispatcher()?;

    let dispatcher = lock.as_mut().ok_or(RunningError::TrainDispatcherNotSet)?;

    // ErrorはCoreErrorに変換して返す。
    f(dispatcher).map_err(Into::into)
}

fn lock_train_dispatcher() -> Result<MutexGuard<'static, Option<TrainDispatcher>>, CoreError> {
    let mutex = TRAIN_DISPATCHER.get_or_init(|| Mutex::new(None));

    let lock = mutex.lock().map_err(|_| RunningError::FailedToLockMutex)?;
    Ok(lock)
}
