use todorailway_engine::TodorailwayEngine;
use tokio::sync::mpsc;

use crate::engine::message::EngineRequest;

pub(super) struct EngineActor {
    engine: TodorailwayEngine,
    rx: mpsc::Receiver<EngineRequest>,
}

impl EngineActor {
    pub(crate) fn new(engine: TodorailwayEngine, rx: mpsc::Receiver<EngineRequest>) -> Self {
        Self { engine, rx }
    }

    pub(crate) async fn run_loop(&mut self) {
        tracing::info!(event = "engine.actor.started");
        while let Some(request) = self.rx.recv().await {
            match request {
                EngineRequest::ApplyDispatchCommand {
                    command,
                    command_id,
                    reply_tx,
                } => {
                    let result = self
                        .engine
                        .apply_dispatch_command(command, command_id)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::ApplyOperationCommand {
                    command,
                    command_id,
                    reply_tx,
                } => {
                    let result = self
                        .engine
                        .apply_operation_command(command, command_id)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::GetOperationInfo { reply_tx } => {
                    let result = self.engine.get_operation_info();
                    let _ = reply_tx.send(result);
                }
            }
        }
        tracing::info!(event = "engine.actor.ended", status = "success",);
    }
}
