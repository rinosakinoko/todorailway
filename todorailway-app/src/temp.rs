use todorailway_core::{
    models::{dispatcher::TrainDispatcher, validated::ValidatedSchedule},
    validator::validate_schedule_from_json,
};

use crate::error::AppError;

// 学習メモ：OnceLockはstatic変数の初期化のみをunsafeなしで安全に行うことができる型。
// Mutexを併用することで、内部可変性を安全に獲得することができ、「初期化は1度だけ、書き換えは誰でも何度でも」を実現可能
// そもそもstatic mut が危険な理由は、
// - データ競合の危険性
// - 所有権ルールの崩壊
// をコンパイラが防げないからであって、Mutexという型で無理やりそれを解決してしまえばよいのだ。

pub struct TodorailwayApp {
    dispatcher: Option<TrainDispatcher>,
}

impl TodorailwayApp {
    fn new(schedule: &ValidatedSchedule) -> Self {
        Self {
            dispatcher: Some(TrainDispatcher::from(schedule)),
        }
    }

    // -----------------------
    // API
    // -----------------------
    pub fn init_from_raw_json(json_str: &str) -> Result<(), AppError> {
        let validated = validate_schedule_from_json(json_str)?;
        Self::new(&validated);
        Ok(())
    }

    pub fn activate_first_path(&mut self) -> Result<(), AppError> {
        let dispatcher = self.require_dispatcher_mut()?;
        dispatcher.activate_first_train_path()?;

        Ok(())
    }

    // -----------------------
    // ヘルパー関数
    // -----------------------
    fn require_dispatcher(&self) -> Result<&TrainDispatcher, AppError> {
        self.dispatcher
            .as_ref()
            .ok_or(AppError::TrainDispatcherNotSet)
    }

    fn require_dispatcher_mut(&mut self) -> Result<&mut TrainDispatcher, AppError> {
        self.dispatcher
            .as_mut()
            .ok_or(AppError::TrainDispatcherNotSet)
    }
}
