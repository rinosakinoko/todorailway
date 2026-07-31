use todorailway_contracts as cont;
use todorailway_core::edit_session::{self as core, CoreEditSession};

use crate::{
    adapter::schedule_edit_command_contracts_into_core,
    info::{edit_session_info_from_inspection, operation_info_with_edit_session},
};

use super::*;

impl TodorailwayEngine {
    pub(crate) fn init_edit_session(
        &mut self,
        init_opt: core::EditSessionInitOption,
    ) -> Result<OperationInfo, EngineError> {
        let op = EngineOp::EditInit;
        if self.session.is_some() {
            return Err(InvalidSequenceError::AnotherSessionAlreadyExists.into_engine_error(op));
        };

        let (session, inspection) = {
            let s = CoreEditSession::new(init_opt).map_err_into_engine(op)?;
            let inspection = s.inspect();
            (Session::Edit(s.into()), inspection)
        };

        self.session = Some(session);
        let info = {
            let info = edit_session_info_from_inspection(inspection);
            operation_info_with_edit_session(info)
        };

        Ok(info)
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_edit_command.requested", skip(self), fields( command = %command.kind_str(), layer = "engine"))]
    pub(crate) async fn apply_edit_command(
        &mut self,
        command: cont::EditCommand,
    ) -> Result<OperationInfo, EngineError> {
        type C = cont::EditCommand;
        let op = EngineOp::EditCommand;
        let mut session = require_edit_session(&mut self.session, op)?;

        let inspection = match command {
            C::Finalize => {
                unimplemented!()
            }
            C::TemporarilyClose => {
                unimplemented!()
            }
            C::Schedule(c) => {
                let cmd = schedule_edit_command_contracts_into_core(c, &self.store).await?;

                session.edit_schedule(cmd)
            }
            _ => unimplemented!(),
        };

        unimplemented!();

        // let info = {
        //     let info = edit_session_info_from_inspection(inspection);
        //     operation_info_with_edit_session(info)
        // };

        Ok(info)
    }
}

fn require_edit_session(
    session: &mut Option<Session>,
    op: EngineOp,
) -> Result<&mut CoreEditSession, EngineError> {
    match session {
        Some(Session::Edit(s)) => Ok(s),
        Some(Session::Dispatch(s)) => Err(InvalidSequenceError::UnexpectedSession {
            expected: "edit",
            found: "dispatch",
        }
        .into_engine_error(op)),
        None => Err(InvalidSequenceError::UnexpectedSession {
            expected: "edit",
            found: "none",
        }
        .into_engine_error(op)),
    }
}
