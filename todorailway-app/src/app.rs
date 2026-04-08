use std::sync::Arc;

use chrono::{DateTime, Utc};
use todorailway_contracts::{ActionCommand, ApiError, OperationInfo, RawSchedule};
use todorailway_core::models::dispatcher::TrainDispatcher;
use todorailway_io::TodorailwayStore;
use uuid::Uuid;

use crate::{
    actor::actor_supporter::IoJobResult,
    error::AppError,
    logic::{
        info_converter::{operation_info_from_core, operation_info_with_not_initialized},
        validators::validate_schedule_from_raw,
    },
};

// 学習メモ：OnceLockはstatic変数の初期化のみをunsafeなしで安全に行うことができる型。
// Mutexを併用することで、内部可変性を安全に獲得することができ、「初期化は1度だけ、書き換えは誰でも何度でも」を実現可能
// そもそもstatic mut が危険な理由は、
// - データ競合の危険性
// - 所有権ルールの崩壊
// をコンパイラが防げないからであって、Mutexという型で無理やりそれを解決してしまえばよいのだ。

pub(crate) struct TodorailwayApp {
    dispatcher: Option<TrainDispatcher>,
    store: Arc<dyn TodorailwayStore>,
}

impl TodorailwayApp {
    pub(crate) fn new(store: impl TodorailwayStore + 'static) -> Self {
        Self {
            dispatcher: None,
            store: Arc::new(store),
        }
    }

    /// TodorailwayStoreは関数だけなので、不変。Arcで共有できるようにした関数です。
    pub(crate) fn store(&self) -> Arc<dyn TodorailwayStore> {
        self.store.clone()
    }

    // TODO: 最終的に、fast_actionとaction_with_io_resultの使い分けが正しいかどうかはコンパイルエラーで弾きたい。
    /*
    副作用の結果(最新状態)を返す現状の設計は、Great!
    「APIは副作用だから戻り値は void がきれい」みたいな美学に寄ってませんか？
    アンチテーゼ：現実の UI は「最新の真実」を必要とします。副作用の結果（新状態）を返すのは全然“汚く”ない。むしろ UI整合性のコストを下げる合理設計です。

    失敗したときにErrorだけ返すのもGood。
    エラーなのにstateが動くという不整合が起こり得るので、失敗したときはErrorだけ返すのが安全。フロント側はエラーならstateを無効化してrefetchしてもらえばいい。
    */
    pub(crate) fn fast_action(&mut self, cmd: ActionCommand) -> Result<OperationInfo, ApiError> {
        match cmd {
            ActionCommand::InitFromNow { .. } => Err(ApiError::Internal {
                message:
                    "InitFromNowはfast_actionではなく、action_with_io_resultで動かしてください。"
                        .to_string(),
                details: None,
            }),
            ActionCommand::Kill => self.kill_dispatcher(),
            ActionCommand::Start { now } => {
                let has_prev_path = self.command_dispatcher(|d| d.has_previous_train_path())?;

                if has_prev_path {
                    self.proceed_to_next_path()?;
                } else {
                    self.activate_first_path()?;
                }
                self.start_first_element(now)?;
                Ok(())
            }
            ActionCommand::Next { now } => {
                self.proceed_to_next_element(now)?;
                Ok(())
            }
            ActionCommand::End { now } => {
                self.finish_current_element(now)?;

                let unfinished_elem_count =
                    self.command_dispatcher(|d| d.count_unfinished_timeline_element())?;

                if unfinished_elem_count == 0 {
                    self.finish_current_path()?;
                }

                Ok(())
            }

            _ => unimplemented!(),
        }?;
        self.get_current_operation_info()
    }

    pub(crate) fn action_with_io_result(
        &mut self,
        io_result: IoJobResult,
    ) -> Result<OperationInfo, ApiError> {
        match io_result {
            IoJobResult::InitialScheduleLoaded { schedule } => self.init_from_raw(schedule),
            _ => Err(ApiError::Internal {
                message: "サポートされていないIOジョブ結果です。".to_string(),
                details: None,
            }),
        }?;
        self.get_current_operation_info()
    }

    // -----------------------
    // API - 運行管理系
    // -----------------------
    fn init_from_raw(&mut self, raw: RawSchedule) -> Result<(), ApiError> {
        if self.dispatcher.is_some() {
            return Err(AppError::TrainDispatcherAlreadySet.into());
        }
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

    pub(crate) fn get_current_operation_info(&mut self) -> Result<OperationInfo, ApiError> {
        if let Some(dispatcher) = self.dispatcher.as_mut() {
            let info = dispatcher
                .dispatcher_core_info()
                .map(operation_info_from_core)
                .map_err(Into::<AppError>::into)?;
            Ok(info)
        } else {
            Ok(operation_info_with_not_initialized())
        }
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
