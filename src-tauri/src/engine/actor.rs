use todorailway_engine::TodorailwayEngine;
use tokio::sync::mpsc;
use tracing::Instrument;

use crate::engine::message::{EngineRequest, EngineRequestWithContext};

pub(super) struct EngineActor {
    engine: TodorailwayEngine,
    rx: mpsc::Receiver<EngineRequestWithContext>,
}

impl EngineActor {
    pub(crate) fn new(
        engine: TodorailwayEngine,
        rx: mpsc::Receiver<EngineRequestWithContext>,
    ) -> Self {
        Self { engine, rx }
    }

    pub(crate) async fn run_loop(&mut self) {
        tracing::info!(event = "engine.actor.started");

        while let Some(EngineRequestWithContext { request, span }) = self.rx.recv().await {
            match request {
                EngineRequest::ApplyDispatchCommand { command, reply_tx } => {
                    let result = self
                        .engine
                        .apply_dispatch_command(command)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::ApplyOperationCommand { command, reply_tx } => {
                    let result = self
                        .engine
                        .apply_operation_command(command)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::ApplyEditCommand { command, reply_tx } => {
                    let result = self
                        .engine
                        .apply_edit_command(command)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::GetOperationInfo { reply_tx } => {
                    let _guard = span.enter();
                    let result = self.engine.get_operation_info();
                    let _ = reply_tx.send(result);
                }
                EngineRequest::ApplyScheduleDatabaseCommand { command, reply_tx } => {
                    let result = self
                        .engine
                        .apply_schedule_database_command(command)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::ApplyTemplateScheduleDatabaseCommand { command, reply_tx } => {
                    let result = self
                        .engine
                        .apply_template_schedule_database_command(command)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::ApplyTemplateTrainPathDatabaseCommand { command, reply_tx } => {
                    let result = self
                        .engine
                        .apply_template_train_path_database_command(command)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::ApplyDraftScheduleDatabaseCommand { command, reply_tx } => {
                    let result = self
                        .engine
                        .apply_draft_schedule_database_command(command)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::ApplyDraftTemplateScheduleDatabaseCommand { command, reply_tx } => {
                    let result = self
                        .engine
                        .apply_draft_template_schedule_database_command(command)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::ApplyDraftTemplateTrainPathDatabaseCommand { command, reply_tx } => {
                    let result = self
                        .engine
                        .apply_draft_template_train_path_database_command(command)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::LoadSchedule {
                    schedule_id,
                    reply_tx,
                } => {
                    let result = self
                        .engine
                        .load_schedule(schedule_id)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::LoadDraftSchedule {
                    draft_schedule_id,
                    reply_tx,
                } => {
                    let result = self
                        .engine
                        .load_draft_schedule(draft_schedule_id)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }

                EngineRequest::LoadTemplateTrainPath {
                    template_train_path_id,
                    reply_tx,
                } => {
                    let result = self
                        .engine
                        .load_template_train_path(template_train_path_id)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::LoadDraftTemplateTrainPath {
                    draft_template_train_path_id,
                    reply_tx,
                } => {
                    let result = self
                        .engine
                        .load_draft_template_train_path(draft_template_train_path_id)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::LoadExecutionMetaVec {
                    search_start_unix_ms,
                    search_end_unix_ms,
                    reply_tx,
                } => {
                    let result = self
                        .engine
                        .load_execution_meta_vec(
                            search_start_unix_ms.timestamp_millis(),
                            search_end_unix_ms.timestamp_millis(),
                        )
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::LoadExecutionByExecutionId {
                    execution_id,
                    reply_tx,
                } => {
                    let result = self
                        .engine
                        .load_execution_by_execution_id(execution_id)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::LoadExecutionByScheduleId {
                    schedule_id,
                    schedule_version,
                    reply_tx,
                } => {
                    let result = self
                        .engine
                        .load_execution_by_schedule_id(schedule_id, schedule_version)
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
            }
        }
        tracing::info!(event = "engine.actor.ended", status = "success",);
    }
}
