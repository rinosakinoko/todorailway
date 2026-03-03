//! src-tauri,src-wasm,src-serverの全てで共通して使用するコードを配置するモジュール
//! srcからくるActionを元に、Coreを操作するための関数を提供する。
//! また、ioのトレイトの実行を抽象的に実装する。

pub mod error;
pub mod mock_builder;
use chrono::{DateTime, Utc};
use todorailway_contracts::{
    CurrentDispatcherInfo, RawSchedule, RawTimelineElement, RawTrainPath, TrainPathInfo,
    TrainStatus,
};
use todorailway_core::{
    error::schedule,
    models::dispatcher::{ActiveTrainStatus, TrainDispatcher},
    validator::{validate_schedule_from_json, validate_schedule_from_raw},
};
use uuid::Uuid;

use crate::{error::AppError, mock_builder::build_mock_schedule};

// 学習メモ：OnceLockはstatic変数の初期化のみをunsafeなしで安全に行うことができる型。
// Mutexを併用することで、内部可変性を安全に獲得することができ、「初期化は1度だけ、書き換えは誰でも何度でも」を実現可能
// そもそもstatic mut が危険な理由は、
// - データ競合の危険性
// - 所有権ルールの崩壊
// をコンパイラが防げないからであって、Mutexという型で無理やりそれを解決してしまえばよいのだ。

pub struct TodorailwayApp {
    dispatcher: Option<TrainDispatcher>,
    store: (),
}

impl TodorailwayApp {
    pub fn new() -> Self {
        Self {
            dispatcher: None,
            store: (),
        }
    }

    // -----------------------
    // API - 運行管理系
    // -----------------------
    pub fn init_from_raw_json(&mut self, json_str: &str) -> Result<(), AppError> {
        if self.dispatcher.is_some() {
            return Err(AppError::TrainDispatcherAlreadySet);
        }
        let validated = validate_schedule_from_json(json_str)?;
        self.dispatcher = Some(TrainDispatcher::from(&validated));
        Ok(())
    }

    /// データベース実装前なのでモックデータを投げています。
    pub fn init_from_now(&mut self, _now: DateTime<Utc>) -> Result<(), AppError> {
        if self.dispatcher.is_some() {
            return Err(AppError::TrainDispatcherAlreadySet);
        }
        let validated = validate_schedule_from_raw(build_mock_schedule())?;
        self.dispatcher = Some(TrainDispatcher::from(&validated));
        Ok(())
    }

    pub fn kill_dispatcher(&mut self) -> Result<(), AppError> {
        self.dispatcher = None;
        Ok(())
    }

    pub fn activate_first_path(&mut self) -> Result<(), AppError> {
        self.command_dispatcher(|dispatcher| dispatcher.activate_first_train_path())
    }

    pub fn start_first_element(&mut self, now: DateTime<Utc>) -> Result<(), AppError> {
        self.command_dispatcher(|dispatcher| dispatcher.activate_first_timeline_element(now))
    }

    pub fn finish_current_element(&mut self, now: DateTime<Utc>) -> Result<(Uuid, Uuid), AppError> {
        self.command_dispatcher(|dispatcher| dispatcher.finish_current_active_timeline_element(now))
    }

    pub fn proceed_to_next_element(&mut self, now: DateTime<Utc>) -> Result<(), AppError> {
        self.command_dispatcher(|dispatcher| dispatcher.proceed_next_timeline_element(now))
    }

    pub fn finish_current_path(&mut self) -> Result<Uuid, AppError> {
        self.command_dispatcher(|dispatcher| dispatcher.finish_current_active_train_path())
    }

    pub fn proceed_to_next_path(&mut self) -> Result<(), AppError> {
        self.command_dispatcher(|dispatcher| dispatcher.proceed_next_train_path())
    }

    // -----------------------
    // API - データ取得系
    // -----------------------

    pub fn get_current_dispatcher_info(&mut self) -> Result<CurrentDispatcherInfo, AppError> {
        let (schedule_id, schedule_name) = self.command_dispatcher(|d| {
            let s = d.get_schedule();
            Ok::<(Uuid, String), AppError>((s.id, s.name))
        })?;

        self.command_dispatcher(|d| {
            let status = d.active_train_status();
            match status {
                ActiveTrainStatus::Idle => Ok(CurrentDispatcherInfo {
                    schedule_id,
                    schedule_name,
                    status: TrainStatus::Idle,
                }),
                ActiveTrainStatus::Pending { train_path_id } => Ok(CurrentDispatcherInfo {
                    schedule_id,
                    schedule_name,
                    status: TrainStatus::Pending {
                        path_info: TrainPathInfo {},
                    },
                }),
                ActiveTrainStatus::Running {
                    train_path_id,
                    timeline_element_id,
                    element_start,
                } => Ok(CurrentDispatcherInfo {
                    schedule_id,
                    schedule_name,
                    status: TrainStatus::Running {
                        train_path_id: *train_path_id,
                        timeline_element_id: *timeline_element_id,
                        element_start: *element_start,
                    },
                }),
            }
        })
    }
    pub fn get_active_schedule(&mut self) -> Result<RawSchedule, AppError> {
        self.command_dispatcher(|dispatcher| Ok::<RawSchedule, AppError>(dispatcher.get_schedule()))
    }

    pub fn get_active_path(&mut self) -> Result<Option<RawTrainPath>, AppError> {
        self.command_dispatcher(|dispatcher| dispatcher.get_active_train_path())
    }

    pub fn get_active_element(&mut self) -> Result<Option<RawTimelineElement>, AppError> {
        self.command_dispatcher(|dispatcher| dispatcher.get_active_timeline_element())
    }

    // -----------------------
    // ヘルパー関数
    // -----------------------
    fn command_dispatcher<F, T, E>(&mut self, command: F) -> Result<T, AppError>
    where
        F: FnOnce(&mut TrainDispatcher) -> Result<T, E>,
        E: Into<AppError>,
    {
        if let Some(dispatcher) = self.dispatcher.as_mut() {
            command(dispatcher).map_err(Into::into)
        } else {
            Err(AppError::TrainDispatcherNotSet)
        }
    }
}

impl Default for TodorailwayApp {
    fn default() -> Self {
        Self::new()
    }
}
