use crate::{
    actor::actor_supporter::{ActorStatus, AppMsg, IoJobResult},
    app::TodorailwayApp,
    logic::action_handler::{ActionClass, classfy_action},
};
use todorailway_contracts::{
    ActionExecutionStatus, ActionForm, ApiError, PendingTaskCompletionStatus,
};
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

/// todorailway_appに処理を依頼する役割を持つアクター
pub struct AppActor {
    app: TodorailwayApp,
    io_result_tx: mpsc::Sender<AppMsg>, // 自分宛送信用（ジョブが完了したらここへ送る）。Self::run内で感知する
    rx: mpsc::Receiver<AppMsg>,
    comp_notif: Box<dyn Fn(PendingTaskCompletionStatus) + Send>, // ioジョブ完了時の通知方法をプラットフォームごとに指定する。
    status: ActorStatus,
}

impl AppActor {
    pub(crate) fn new(
        app: TodorailwayApp,
        tx: mpsc::Sender<AppMsg>,
        rx: mpsc::Receiver<AppMsg>,
        io_job_completion_notification: impl Fn(PendingTaskCompletionStatus) + Send + 'static,
    ) -> Self {
        Self {
            app,
            rx,
            io_result_tx: tx,
            comp_notif: Box::new(io_job_completion_notification),
            status: ActorStatus::Normal,
        }
    }

    pub async fn run(mut self) {
        // こちらが何らかの処理をしているときに、tx.send()された場合は、tx側はスリープさせて待機してもらう。whileループが回ってきて、rx.recv()で受信するまで待っててねってこと。これによってコマンドの直列化を行っているのだ。
        while let Some(msg) = self.rx.recv().await {
            match msg {
                AppMsg::GetOperationInfo { reply_tx } => {
                    // busyでも、読み取りは常時許可
                    let result = self.app.get_current_operation_info();
                    // 学習メモ： `let _ = return_result()`は、戻り値を無視しますと明示的に示したもの。これにより、コンパイラが「この戻り値は使用されていません」という警告を出さなくなります。エラーなどを無理やり捻り潰すので、「無視しても実害が少ない(あるいは無視せざるを得ない)」ケースなどに使用を限るべき。今回のsendのようなケースは、失敗＝受信元が死んでいるので、どうしようもないので、エラーを捨てるのが妥当と判断している。
                    let _ = reply_tx.send(result);
                }
                AppMsg::Action { form, reply_tx } => {
                    if self.is_busy() {
                        reply_busy_error(reply_tx);
                        continue;
                    }
                    match classfy_action(&form) {
                        ActionClass::NeedsIo => {
                            let job_id = Uuid::new_v4();
                            self.status = ActorStatus::Busy {
                                current_job: job_id,
                            };
                            let _ = reply_tx.send(Ok(ActionExecutionStatus::Pending { job_id }));

                            self.process_io_job(job_id, &form);
                        }
                        ActionClass::Fast => {
                            let result = self
                                .app
                                .fast_action(form.into_command())
                                .map(|r| r.into_ready());
                            let _ = reply_tx.send(result);
                        }
                    }
                }

                AppMsg::IoJobFinished { job_id, io_result } => {
                    match self.status {
                        ActorStatus::Busy { current_job } if current_job == job_id => {
                            let final_result = match io_result {
                                Ok(io_result) => match self.app.action_with_io_result(io_result) {
                                    Ok(operation_info) => PendingTaskCompletionStatus::Ready {
                                        job_id,
                                        operation_info,
                                    },
                                    Err(error) => {
                                        PendingTaskCompletionStatus::Failed { job_id, error }
                                    }
                                },
                                Err(error) => PendingTaskCompletionStatus::Failed {
                                    error: ApiError::Internal {
                                        message: "IOジョブの処理中にエラーが発生しました。"
                                            .to_string(),
                                        details: Some(error.to_string()),
                                    },
                                    job_id,
                                },
                            };
                            (self.comp_notif)(final_result);
                            self.status = ActorStatus::Normal;
                        }
                        _ => {
                            // ここに来るのは、例えば「現在Idleなのにジョブ完了通知が来た」とか「別のジョブを処理中なのに、今処理しているジョブとは別のジョブの完了通知が来た」とか。これらは想定外のケースなので、ログを残すなどして注意喚起する。
                            // 将来的に、ioを同時に実行するようにするならば、ここで完了したジョブIDを確認して、正しいジョブの完了通知かどうかを判断するロジックに変える必要がある。
                            eprintln!(
                                "Warning: Received IoJobFinished for job_id {} while actor is in status {:?}. ロジックエラーが潜んでいる可能性があるので注意してください。",
                                job_id, self.status
                            );
                            continue;
                        }
                    }
                }
            }
        }
    }

    fn process_io_job(&mut self, job_id: Uuid, form: &ActionForm) {
        let store = self.app.store();
        let io_result_tx = self.io_result_tx.clone();
        let form = form.clone();

        // TODO: tokio::spawnしているから表面上はうまく言っているけど、エラーと寿命管理を全部捨てている状態。
        // spawn下タスクが失敗しても追跡できず、actorが停止した後もioタスクが走る可能性がある。
        // したがって、tokio::spawnのJoinHandleを持って、必要なら監視する、sendの失敗時はtracing::error!でログを残すなどのカイゼンをすべき。
        tokio::spawn(async move {
            match form {
                ActionForm::InitFromNow { now } => {
                    let loaded = store.load_schedule_latest(now);
                    if let Ok(loaded_schedule) = loaded.await {
                        let io_result = Ok(IoJobResult::InitialScheduleLoaded {
                            schedule: loaded_schedule,
                        });
                        let _ = io_result_tx
                            .send(AppMsg::IoJobFinished { job_id, io_result })
                            .await;
                    } else {
                        let io_result = Err(ApiError::Internal {
                            message: "スケジュールの読み込みに失敗しました。".to_string(),
                            details: None,
                        });
                        let _ = io_result_tx
                            .send(AppMsg::IoJobFinished { job_id, io_result })
                            .await;
                    }
                }
                _ => {
                    let io_result = Err(ApiError::Internal {
                        message: "このアクションはIOジョブとして処理する方法が定義されていません。"
                            .to_string(),
                        details: None,
                    });
                    let _ = io_result_tx
                        .send(AppMsg::IoJobFinished { job_id, io_result })
                        .await;
                }
            };
        });
    }

    fn is_busy(&self) -> bool {
        matches!(self.status, ActorStatus::Busy { .. })
    }
}

fn reply_busy_error<T>(reply: oneshot::Sender<Result<T, ApiError>>) {
    let _ = reply.send(Err(ApiError::Busy {
        message: "現在、別の操作を処理中です。しばらくしてから再度お試しください。".to_string(),
        details: None,
    }));
}
