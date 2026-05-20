use todorailway_contracts::{OperationCommand, OperationInfo};
use todorailway_engine::{EngineError, TodorailwayEngine};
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
        tracing::info!("EngineActor: run_loopを開始します。");
        while let Some(request) = self.rx.recv().await {
            match request {
                EngineRequest::ApplyDispatchCommand { command, reply_tx } => {
                    let result = self.engine.apply_dispatch_command(command).await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::ApplyOperationCommand { command, reply_tx } => {
                    let result = self.apply_operation_command(command).await;
                    let _ = reply_tx.send(result);
                }
                EngineRequest::GetOperationInfo { reply_tx } => {
                    let result = self.engine.get_operation_info();
                    let _ = reply_tx.send(result);
                }
            }
        }
        tracing::info!("EngineActor: rx.recv()がNoneを返したので、ループを終了します。");
    }

    async fn apply_operation_command(
        &mut self,
        command: OperationCommand,
    ) -> Result<OperationInfo, EngineError> {
        match command {
            OperationCommand::InitDispatchSessionLatest { now } => {
                self.engine.init_dispatch_session_latest(now).await
            }
            OperationCommand::KillSession => Ok(self.engine.kill_session()),
        }
    }
}
