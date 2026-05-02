use std::sync::Arc;

use chrono::{DateTime, Utc};
use todorailway_contracts::{
    ActionCommand, ApiError, DispatcherInfo, OperationInfo, RawSchedule, TaskInfo,
};
use todorailway_core::dispatcher::TrainDispatcher;
use todorailway_io::TodorailwayStore;
use uuid::Uuid;

use crate::{
    app_actor::supporter::IoJobResult,
    core_dispatcher_info_from_contracts, core_task_info_into_contracts,
    error::AppError,
    logic::{
        operation_info_from_core, operation_info_with_not_initialized, validate_schedule_from_raw,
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
    ///
    /// ## Errors
    pub(crate) fn fast_action(&mut self, cmd: ActionCommand) -> Result<OperationInfo, ApiError> {
        match cmd {
            ActionCommand::InitFromNow { .. } => Err(ApiError::Internal {
                message:
                    "InitFromNowはfast_actionではなく、action_with_io_resultで動かしてください。"
                        .to_string(),
                details: None,
            }),
            ActionCommand::Kill => self.kill_dispatcher(),
            ActionCommand::Start { now } => self.start(now),
            ActionCommand::Next { now } => self.next(now),
            ActionCommand::CompleteTask { task_id, now } => self.complete_task(task_id, now),
            ActionCommand::Terminate { now } => self.command_dispatcher(|d| d.next(now)),
            ActionCommand::ApplyReplan { .. } => {
                unimplemented!()
            }
            ActionCommand::DeclineReplan { .. } => {
                unimplemented!()
            }
            ActionCommand::Delay { .. } => {
                unimplemented!()
            }
            ActionCommand::RequestReplan { .. } => {
                unimplemented!()
            }
        }?;
        self.get_current_operation_info()
    }

    pub(crate) fn action_with_io_result(
        &mut self,
        io_result: IoJobResult,
    ) -> Result<OperationInfo, ApiError> {
        match io_result {
            IoJobResult::InitialScheduleLoaded { schedule } => {
                println!("dispatcher_infoなんてねぇぞ");
                self.init_from_raw(schedule)
            }
            IoJobResult::ScheduleWithRecoveryInfoLoaded {
                schedule,
                dispatcher_info,
            } => {
                println!("dispatcher_info loaded: {:#?}", dispatcher_info);
                self.init_from_recovery_info(schedule, *dispatcher_info)
            }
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

    /// ## Errors
    /// -  すでにdispatcherがセットされている場合は、AppError::TrainDispatcherAlreadySetエラーを返す。
    /// -  rawの内容が不正でスケジュールの検証に失敗した場合は、CoreError::Validationエラーを返す。
    /// -  dispatcher_infoの内容が不正で、core_dispatcher_info_from_contracts関数が失敗した場合は、AppError::InfoInvertFailedエラーを返す。
    fn init_from_recovery_info(
        &mut self,
        raw: RawSchedule,
        dispatcher_info: DispatcherInfo,
    ) -> Result<(), ApiError> {
        if self.dispatcher.is_some() {
            return Err(AppError::TrainDispatcherAlreadySet.into());
        }
        let validated = validate_schedule_from_raw(raw)?;
        let dispatcher_info =
            core_dispatcher_info_from_contracts(dispatcher_info).map_err(|e| {
                AppError::InfoInvertFailed {
                    current_state: e.to_string(),
                }
            })?;

        // 復旧に失敗したら最初から
        let dispatcher = match TrainDispatcher::recover(&validated, &dispatcher_info) {
            Ok(recoverd_dispatcher) => {
                println!(
                    "Dispatcher recovered successfully: {:#?}",
                    recoverd_dispatcher.dispatcher_core_info()
                );
                recoverd_dispatcher
            }
            Err(e) => {
                eprintln!("Failed to recover dispatcher: {}", e);
                TrainDispatcher::from(&validated)
            }
        };

        self.dispatcher = Some(dispatcher);
        Ok(())
    }

    fn kill_dispatcher(&mut self) -> Result<(), ApiError> {
        self.dispatcher = None;
        Ok(())
    }

    fn start(&mut self, now: DateTime<Utc>) -> Result<(), ApiError> {
        self.command_dispatcher(|d| d.start(now))
    }
    fn next(&mut self, now: DateTime<Utc>) -> Result<(), ApiError> {
        self.command_dispatcher(|d| d.next(now))
    }

    fn complete_task(&mut self, task_id: Uuid, now: DateTime<Utc>) -> Result<(), ApiError> {
        self.command_dispatcher(|d| d.complete_task(task_id, now))
    }

    // -----------------------
    // API - データ取得系
    // -----------------------

    pub(crate) fn get_current_operation_info(&self) -> Result<OperationInfo, ApiError> {
        if let Some(dispatcher) = self.dispatcher.as_ref() {
            let info = dispatcher
                .dispatcher_core_info()
                .map(operation_info_from_core)
                .map_err(Into::<AppError>::into)?;
            Ok(info)
        } else {
            Ok(operation_info_with_not_initialized())
        }
    }

    pub(crate) fn get_pending_tasks_info(&self) -> Result<Vec<TaskInfo>, ApiError> {
        let Some(dispatcher) = self.dispatcher.as_ref() else {
            return Err(AppError::TrainDispatcherNotSet.into());
        };

        Ok(dispatcher
            .pending_tasks()
            .map(core_task_info_into_contracts)
            .collect())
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
