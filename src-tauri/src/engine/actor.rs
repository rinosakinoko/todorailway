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
                EngineRequest::ApplyDispatchCommand {
                    command,
                    command_id,
                    reply_tx,
                } => {
                    let result = self
                        .engine
                        .apply_dispatch_command(command, command_id)
                        .instrument(span)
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
                        .instrument(span)
                        .await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::GetOperationInfo { reply_tx } => {
                    let _guard = span.enter();
                    let result = self.engine.get_operation_info();
                    let _ = reply_tx.send(result);
                }
            }
        }
        tracing::info!(event = "engine.actor.ended", status = "success",);
    }
}
