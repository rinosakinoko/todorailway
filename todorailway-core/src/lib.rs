//! todorailway-core
//!
//! 「Coreは巨大な『状態（State）』という名の塊を管理し、外部（TS）からの刺激に応じて、その塊を書き換える変換機である」
//!
//! JsonからRaw経由でValidatedを作成する純粋関数
//! TrainDispatcherを新規作成する純粋関数。返り値はTrainDispatcherのResult
//! TrainDispatcherの更新はインスタンスメソッドで。
//!
//!
//!
//!
//!

use crate::{
    error::CoreError,
    models::{
        dispatcher::{self, TrainDispatcher},
        validated::ValidatedSchedule,
    },
};
use chrono::{DateTime, Utc};
use std::sync::{Mutex, MutexGuard, OnceLock};

pub mod error;
pub mod logic;
pub mod models;
pub use logic::validator::validate_schedule_from_raw;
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
    let mutex = GLOBAL_DISPATCHER.get_or_init(|| Mutex::new(None));
    let mut lock = mutex.lock().map_err(|_| "Failed to lock mutex")?;

    *lock = Some(TrainDispatcher::from(&schedule));

    Ok(())
}

pub fn kill_global_dispatcher() -> Result<(), CoreError> {
    if let Some(mutex) = GLOBAL_DISPATCHER.get() {
        let mut lock = mutex.lock().map_err(|_| "Failed to lock mutex")?;
        *lock = None;
    }

    Ok(())
}

// ----------------------
// 指示系
// ----------------------
pub fn proceed_next_timeline_element(now: DateTime<Utc>) -> Result<(), CoreError> {
    command_global_dispatcher(|d| d.proceed_next_timeline_element(now))
}

pub fn command_global_dispatcher<F>(f: F) -> Result<(), CoreError>
where
    F: FnOnce(&mut TrainDispatcher) -> Result<(), CoreError>,
{
    let mut lock = lock_global_dispatcher()?;

    // TODO: CoreErrorに修正
    let dispatcher = lock.as_mut().ok_or("Train Dispatcher not found")?;

    f(dispatcher)?;

    Ok(())
}

// ----------------------
// mutex処理系
// ----------------------

fn lock_global_dispatcher() -> Result<MutexGuard<'static, Option<TrainDispatcher>>, CoreError> {
    let mutex = GLOBAL_DISPATCHER
        .get()
        .ok_or("Dispatcher not Initialized")?;

    let lock = mutex.lock().map_err(|_| "Failed to lock mutex")?;
    Ok(lock)
}
