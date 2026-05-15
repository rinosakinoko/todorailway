use std::{collections::HashMap, sync::Arc};

use crate::{
    app_actor::{
        app::TodorailwayApp,
        supporter::{ActorStatus, AppMsg, IoJobResult},
    },
    logic::{ActionClass, classfy_action},
};
use chrono::{DateTime, Utc};
use todorailway_contracts::{
    ActionExecutionStatus, ActionForm, ApiError, OperationInfo, PendingTaskCompletionStatus,
    TaskView,
};

use todorailway_io::TodorailwayStore;
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

// I/Oジョブの完了は、イベント通知とフロントからのポーリングの二段構え！！
// 真実(job乗っ状態)はバックが保存し、フロントはいつでも確認できる

/// todorailway_appに処理を依頼する役割を持つアクター
pub struct AppActor {
    app: TodorailwayApp,
    io_result_tx: mpsc::Sender<AppMsg>, // 自分宛送信用（ジョブが完了したらここへ送る）。Self::run内で感知する
    rx: mpsc::Receiver<AppMsg>,
    comp_notif: Box<dyn Fn(PendingTaskCompletionStatus) + Send + Sync>, // ioジョブ完了時の通知方法をプラットフォームごとに指定する。
    status: ActorStatus,
    finished_job: HashMap<Uuid, (PendingTaskCompletionStatus, DateTime<Utc>)>,
}

impl AppActor {
    pub(crate) fn new(
        app: TodorailwayApp,
        tx: mpsc::Sender<AppMsg>,
        rx: mpsc::Receiver<AppMsg>,
        io_job_completion_notification: impl Fn(PendingTaskCompletionStatus) + Send + Sync + 'static,
    ) -> Self {
        Self {
            app,
            rx,
            io_result_tx: tx,
            comp_notif: Box::new(io_job_completion_notification),
            status: ActorStatus::Normal,
            finished_job: HashMap::new(),
        }
    }

    pub async fn run(mut self) {
        tracing::info!("AppActor started running.");
        // こちらが何らかの処理をしているときに、tx.send()された場合は、tx側はスリープさせて待機してもらう。whileループが回ってきて、rx.recv()で受信するまで待っててねってこと。これによってコマンドの直列化を行っているのだ。
        while let Some(msg) = self.rx.recv().await {
            match msg {
                // get系(読み取りのみ)は常時可
                AppMsg::GetOperationInfo { reply_tx } => {
                    self.handle_get_operation_info(reply_tx);
                }
                AppMsg::GetPendingTasksInfo { reply_tx } => {
                    self.handle_get_pending_tasks_info(reply_tx);
                }
                AppMsg::Action { form, reply_tx } => {
                    if self.is_busy() {
                        Self::reply_busy_error(reply_tx);
                        continue;
                    }
                    self.handle_action(form, reply_tx).await;
                }

                AppMsg::CheckJobCompletion { job_id, reply_tx } => {
                    self.handle_check_job_completion(job_id, reply_tx);
                }

                AppMsg::IoJobFinished { job_id, io_result } => {
                    let ActorStatus::Busy { current_job } = self.status else {
                        tracing::warn!(
                            "Received IO job completion message while in Normal state. Ignoring. job_id: {:?}",
                            job_id
                        );
                        continue;
                    };
                    if current_job != job_id {
                        tracing::warn!(
                            "Received IO job completion message for a different job. Ignoring. job_id: {:?}",
                            job_id
                        );
                        // 将来複数のIOジョブを同時に処理するようにするならばここは改善の余地がある。
                        continue;
                    }
                    self.handle_io_job_finished(job_id, io_result);
                }
            }
        }
    }

    fn handle_get_operation_info(
        &self,
        reply_tx: oneshot::Sender<Result<OperationInfo, ApiError>>,
    ) {
        let result = self.app.get_current_operation_info();
        let _ = reply_tx.send(result);
        // 学習メモ： `let _ = return_result()`は、戻り値を無視しますと明示的に示したもの。これにより、コンパイラが「この戻り値は使用されていません」という警告を出さなくなります。エラーなどを無理やり捻り潰すので、「無視しても実害が少ない(あるいは無視せざるを得ない)」ケースなどに使用を限るべき。今回のsendのようなケースは、失敗＝受信元が死んでいるので、どうしようもないので、エラーを捨てるのが妥当と判断している。
    }

    async fn handle_action(
        &mut self,
        form: ActionForm,
        reply_tx: oneshot::Sender<Result<ActionExecutionStatus, ApiError>>,
    ) {
        match classfy_action(&form) {
            ActionClass::NeedsIo => {
                let job_id = Uuid::new_v4();
                self.status = ActorStatus::Busy {
                    current_job: job_id,
                };
                let _ = reply_tx.send(Ok(ActionExecutionStatus::Pending { job_id }));

                self.process_io_job(job_id, form);
            }
            ActionClass::Fast => {
                let result = self
                    .app
                    .fast_action(form.into_command())
                    .map(|r| r.into_ready());

                if result.is_ok() {
                    let result = self.save_snapshot().await;
                    if let Err(e) = result {
                        tracing::error!("スナップショットの保存に失敗しました: {:?}", e);
                    } else {
                        tracing::info!("スナップショットの保存に成功しました");
                    }
                }
                let _ = reply_tx.send(result);
            }
            ActionClass::FastWithoutSnapshot => {
                let result = self
                    .app
                    .fast_action(form.into_command())
                    .map(|r| r.into_ready());
                let _ = reply_tx.send(result);
            }
        }
    }

    fn handle_check_job_completion(
        &mut self,
        job_id: Uuid,
        reply_tx: oneshot::Sender<Result<PendingTaskCompletionStatus, ApiError>>,
    ) {
        // 完了していた場合、removeで完了ジョブのHashMapからは削除される。
        let job_status = match self.finished_job.remove(&job_id) {
            // 👇️完了している場合
            Some((status, _)) => status.clone(),

            None => self
                .job_id_of_currently_processing()
                // 👇️未完了かつ現在遂行中の場合
                .filter(|id| *id == job_id)
                .map(|id| PendingTaskCompletionStatus::Pending { job_id: id })
                // 👇️未完了かつ見つからない場合。完了後、まだHashMapへ未登録である場合か、TTL切れか、バグかのいずれか。
                .unwrap_or(PendingTaskCompletionStatus::NotFound { job_id }),
        };

        let _ = reply_tx.send(Ok(job_status));

        self.finished_job.retain(|_, (_, timestamp)| {
            // ジョブ完了記録は、1分経過したら削除する。これによって、finished_jobが無限に大きくなるのを防ぐ。
            Utc::now().signed_duration_since(*timestamp).num_minutes() < 1
        });
    }

    fn handle_get_pending_tasks_info(
        &self,
        reply_tx: oneshot::Sender<Result<Vec<TaskView>, ApiError>>,
    ) {
        let result = self.app.get_pending_tasks_info();
        let _ = reply_tx.send(result);
    }

    fn handle_io_job_finished(&mut self, job_id: Uuid, io_result: Result<IoJobResult, ApiError>) {
        let final_result = match io_result {
            Ok(io_result) => match self.app.action_with_io_result(io_result) {
                Ok(operation_info) => PendingTaskCompletionStatus::Ready {
                    job_id,
                    operation_info: Box::new(operation_info),
                },
                Err(error) => PendingTaskCompletionStatus::Failed { job_id, error },
            },
            Err(error) => PendingTaskCompletionStatus::Failed {
                error: Self::create_internal_error(
                    "IOジョブ処理中にエラーが発生しました。",
                    Some(error.to_string()),
                ),
                job_id,
            },
        };

        // ジョブ完了記録を残す
        self.finished_job
            .insert(final_result.job_id(), (final_result.clone(), Utc::now()));

        // フロントに通知す
        (self.comp_notif)(final_result);
        self.status = ActorStatus::Normal;
    }

    async fn save_snapshot(&self) -> Result<(), ApiError> {
        let store = self.app.store();
        let Ok(dispatcher_info) = self
            .app
            .get_current_operation_info()
            .map(|op| op.dispatcher_view)
        else {
            return Err(ApiError::Internal {
                message: "現在の操作情報の取得に失敗しました。スナップショットの保存を中止します。"
                    .to_string(),
                details: None,
            });
        };

        let Some(schedule_key) = dispatcher_info.schedule_key() else {
            return Err(ApiError::Internal {
                message: "現在の状態ではスナップショットを保存できません。".to_string(),
                details: None,
            });
        };

        store
            .save_snapshot_latest(*schedule_key.schedule_uuid(), dispatcher_info)
            .await
            .map_err(|e| ApiError::Internal {
                message: "スナップショットの保存に失敗しました。".to_string(),
                details: Some(e.to_string()),
            })
    }
    fn process_io_job(&mut self, job_id: Uuid, form: ActionForm) {
        let store = self.app.store();
        let io_result_tx = self.io_result_tx.clone();

        // TODO: tokio::spawnしているから表面上はうまく言っているけど、エラーと寿命管理を全部捨てている状態。
        // spawn下タスクが失敗しても追跡できず、actorが停止した後もioタスクが走る可能性がある。
        // したがって、tokio::spawnのJoinHandleを持って、必要なら監視する、sendの失敗時はtracing::error!でログを残すなどのカイゼンをすべき。
        tokio::spawn(async move {
            let io_result = match form {
                ActionForm::InitFromNow { now } => Self::process_init_from_now(store, now).await,
                _ => Err(Self::create_internal_error(
                    "このアクションはIOジョブとして処理する方法が定義されていません。",
                    None::<String>,
                )),
            };

            // sleep(Duration::from_secs(1)).await;

            let _ = io_result_tx
                .send(AppMsg::IoJobFinished { job_id, io_result })
                .await;
        });
    }

    async fn process_init_from_now(
        store: Arc<dyn TodorailwayStore>,
        now: DateTime<Utc>,
    ) -> Result<IoJobResult, ApiError> {
        match store.load_instance_schedule_latest(now).await {
            Ok((schedule, None)) => Ok(IoJobResult::InitialScheduleLoaded { schedule }),
            Ok((schedule, Some(dispatcher_info))) => {
                Ok(IoJobResult::ScheduleWithRecoveryInfoLoaded {
                    schedule,
                    dispatcher_info: Box::new(dispatcher_info),
                })
            }
            Err(err) => Err(Self::create_internal_error(
                "スケジュールの読み込みに失敗しました。",
                Some(err.to_string()),
            )),
        }
    }

    fn is_busy(&self) -> bool {
        matches!(self.status, ActorStatus::Busy { .. })
    }

    fn job_id_of_currently_processing(&self) -> Option<Uuid> {
        match self.status {
            ActorStatus::Busy { current_job } => Some(current_job),
            ActorStatus::Normal => None,
        }
    }

    fn reply_busy_error<T>(reply: oneshot::Sender<Result<T, ApiError>>) {
        let _ = reply.send(Err(ApiError::Busy {
            message: "現在、別の操作を処理中です。しばらくしてから再度お試しください。".to_string(),
            details: None,
        }));
    }

    fn create_internal_error(
        message: impl Into<String>,
        details: Option<impl Into<String>>,
    ) -> ApiError {
        ApiError::Internal {
            message: message.into(),
            details: details.map(|d| d.into()),
        }
    }
}
