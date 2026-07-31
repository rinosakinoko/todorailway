use todorailway_contracts::{DispatchCommand, OperationCommand, OperationInfo};
use todorailway_core::dispatch_session::{
    CoreDispatchError, DispatchSession, DispatchSessionResponse,
};
use todorailway_io::{DispatchSessionInitData, TodorailwayStore};
use todorailway_types::TaskId;
use tracing::instrument;

use crate::{
    EngineError,
    adapter::{
        try_core_persistence_request_into_io, try_io_restore_triplet_into_core,
        try_io_schedule_into_mapping,
    },
    engine::session::Session,
    error::{EngineOp, InvalidSequenceError, MapErrIntoEngine, UnimplementedError},
    info::{
        dispatch_session_info_from_core, operation_info_with_dispatch_session,
        operation_info_with_no_session,
    },
};

mod impl_dispatch;
mod impl_edit;
mod session;

pub struct TodorailwayEngine {
    session: Option<Session>,
    store: Box<dyn TodorailwayStore + Send + Sync + 'static>,
}

impl TodorailwayEngine {
    pub fn new(store: Box<dyn TodorailwayStore + Send + Sync + 'static>) -> Self {
        Self {
            session: None,
            store,
        }
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.get_operation_info.requested", skip(self),fields(layer = "engine"))]
    pub fn get_operation_info(&self) -> Result<OperationInfo, EngineError> {
        let Some(session) = self.session.as_ref() else {
            return Ok(operation_info_with_no_session());
        };

        match session {
            Session::Dispatch(core) => {
                let view = core
                    .view()
                    .map_err_into_engine(EngineOp::GetOperationInfo)?;
                let disp_info = dispatch_session_info_from_core(view);
                Ok(operation_info_with_dispatch_session(disp_info))
            }
            Session::Edit(core) => {
                unimplemented!()
            }
        }
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_operation_command.requested", skip(self), fields(command = %command.kind_str(), layer = "engine"))]
    pub async fn apply_operation_command(
        &mut self,
        command: OperationCommand,
    ) -> Result<OperationInfo, EngineError> {
        type C = OperationCommand;
        match command {
            C::InitDispatchSessionNextAvailable => {
                self.init_dispatch_session_next_available().await
            }
            C::EditNewSchedule(start) => {
                unimplemented!()
            }
        }
    }

    fn session_mut(&mut self) -> Result<&mut Session, InvalidSequenceError> {
        self.session
            .as_mut()
            .ok_or(InvalidSequenceError::SessionDoesNotExist)
    }

    fn take_session(&mut self) -> Result<Session, InvalidSequenceError> {
        std::mem::take(&mut self.session).ok_or(InvalidSequenceError::SessionDoesNotExist)
    }
}
