use std::sync::Arc;

use chrono::{DateTime, Utc};
use todorailway_contracts::{ActionCommand, ApiError, OperationInfo};
use todorailway_core::models::dispatcher::TrainDispatcher;
use todorailway_io::TodorailwayStore;
use uuid::Uuid;

use crate::{
    error::AppError,
    logic::{
        info_converter::operation_info_from_core,
        validators::{validate_schedule_from_json, validate_schedule_from_raw},
    },
};

// 学習メモ：OnceLockはstatic変数の初期化のみをunsafeなしで安全に行うことができる型。
// Mutexを併用することで、内部可変性を安全に獲得することができ、「初期化は1度だけ、書き換えは誰でも何度でも」を実現可能
// そもそもstatic mut が危険な理由は、
// - データ競合の危険性
// - 所有権ルールの崩壊
// をコンパイラが防げないからであって、Mutexという型で無理やりそれを解決してしまえばよいのだ。

pub struct TodorailwayApp {
    dispatcher: Option<TrainDispatcher>,
    store: Arc<dyn TodorailwayStore>,
}

impl TodorailwayApp {
    pub fn new(store: Arc<dyn TodorailwayStore>) -> Self {
        Self {
            dispatcher: None,
            store,
        }
    }

    pub async fn command(&mut self, cmd: ActionCommand) -> Result<OperationInfo, ApiError> {
        match cmd {
            ActionCommand::InitFromNow { now } => self.init_from_now(now).await,
            ActionCommand::Kill => self.kill_dispatcher(),
            ActionCommand::Start { now } => self.start_first_element(now),
            ActionCommand::End { now } => self.finish_current_element(now).map(|_| ()), // ActionCommand::CompleteTask { task_id, now } => {
            //     let _ = self.complete_task(task_id, now);
            // }
            // ActionCommand::Delay { delay_minutes, now } => {
            //     let _ = self.delay(delay_minutes, now);
            // }
            // ActionCommand::RequestReplan { reason, now } => {
            //     let _ = self.request_replan(reason, now);
            // }
            // ActionCommand::ApplyReplan { now } => {
            //     let _ = self.apply_replan(now);
            // }
            // ActionCommand::DeclineReplan { reason, now } => {
            //     let _ = self.decline_replan(reason, now);
            // }
            _ => unimplemented!(),
        }?;
        self.get_current_operation_info()
    }
    // -----------------------
    // API - 運行管理系
    // -----------------------
    fn init_from_raw_json(&mut self, json_str: &str) -> Result<(), ApiError> {
        if self.dispatcher.is_some() {
            return Err(AppError::TrainDispatcherAlreadySet.into());
        }
        let validated = validate_schedule_from_json(json_str)?;
        self.dispatcher = Some(TrainDispatcher::from(&validated));
        Ok(())
    }

    async fn init_from_now(&mut self, now: DateTime<Utc>) -> Result<(), ApiError> {
        if self.dispatcher.is_some() {
            return Err(AppError::TrainDispatcherAlreadySet.into());
        }

        let raw = self
            .store
            .load_schedule_latest(now)
            .await
            .map_err(Into::<AppError>::into)?;

        let validated = validate_schedule_from_raw(raw)?;
        self.dispatcher = Some(TrainDispatcher::from(&validated));
        Ok(())
    }

    fn kill_dispatcher(&mut self) -> Result<(), ApiError> {
        self.dispatcher = None;
        Ok(())
    }

    fn activate_first_path(&mut self) -> Result<(), ApiError> {
        self.command_dispatcher(|dispatcher| dispatcher.activate_first_train_path())
    }

    fn start_first_element(&mut self, now: DateTime<Utc>) -> Result<(), ApiError> {
        self.command_dispatcher(|dispatcher| dispatcher.activate_first_timeline_element(now))
    }

    fn finish_current_element(&mut self, now: DateTime<Utc>) -> Result<(Uuid, Uuid), ApiError> {
        self.command_dispatcher(|dispatcher| dispatcher.finish_current_active_timeline_element(now))
    }

    fn proceed_to_next_element(&mut self, now: DateTime<Utc>) -> Result<(), ApiError> {
        self.command_dispatcher(|dispatcher| dispatcher.proceed_next_timeline_element(now))
    }

    fn finish_current_path(&mut self) -> Result<Uuid, ApiError> {
        self.command_dispatcher(|dispatcher| dispatcher.finish_current_active_train_path())
    }

    fn proceed_to_next_path(&mut self) -> Result<(), ApiError> {
        self.command_dispatcher(|dispatcher| dispatcher.proceed_next_train_path())
    }

    // -----------------------
    // API - データ取得系
    // -----------------------

    fn get_current_operation_info(&mut self) -> Result<OperationInfo, ApiError> {
        let core_info = self.command_dispatcher(|d| d.dispatcher_core_info())?;
        Ok(operation_info_from_core(core_info))
    }

    // -----------------------
    // ヘルパー関数
    // -----------------------
    fn command_dispatcher<F, T, E>(&mut self, command: F) -> Result<T, ApiError>
    where
        F: FnOnce(&mut TrainDispatcher) -> Result<T, E>,
        E: Into<AppError>,
    {
        if let Some(dispatcher) = self.dispatcher.as_mut() {
            command(dispatcher).map_err(|e| e.into().into())
        } else {
            Err(AppError::TrainDispatcherNotSet.into())
        }
    }
}
