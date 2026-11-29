use todorailway_core::{
    dispatch_session::{
        CoreDispatchError, DispatchSession as CoreDispatchSession, ScheduleExecution,
    },
    edit_session::CoreEditSession,
    models::ScheduleMapping,
};

use crate::error::InvalidSequenceError;

pub enum Session {
    Dispatch(Box<CoreDispatchSession>),
    Edit(Box<CoreEditSession>),
}

// コンストラクタ系impl
impl Session {
    pub(crate) fn new_dispatch(schedule: ScheduleMapping) -> Result<Self, CoreDispatchError> {
        let session = CoreDispatchSession::new(schedule)?;
        Ok(Session::Dispatch(Box::new(session)))
    }

    pub(crate) fn restore_dispatch(
        schedule: ScheduleMapping,
        execution: ScheduleExecution,
    ) -> Result<Self, CoreDispatchError> {
        let session = CoreDispatchSession::restore(schedule, execution)?;
        Ok(Session::Dispatch(Box::new(session)))
    }

    pub(crate) fn dispatch_core_mut(
        &mut self,
    ) -> Result<&mut CoreDispatchSession, InvalidSequenceError> {
        match self {
            Session::Dispatch(core) => Ok(core),
            _ => Err(InvalidSequenceError::UnexpectedSession {
                expected: "Dispatch",
                found: self.current_session_kind(),
            }),
        }
    }

    pub(crate) fn into_dispatch_core(self) -> Result<CoreDispatchSession, InvalidSequenceError> {
        match self {
            Session::Dispatch(core) => Ok(*core),
            _ => Err(InvalidSequenceError::UnexpectedSession {
                expected: "Dispatch",
                found: self.current_session_kind(),
            }),
        }
    }

    pub(crate) fn into_edit_core(self) -> Result<CoreEditSession, InvalidSequenceError> {
        match self {
            Session::Edit(core) => Ok(*core),
            _ => Err(InvalidSequenceError::UnexpectedSession {
                expected: "Edit",
                found: self.current_session_kind(),
            }),
        }
    }

    fn current_session_kind(&self) -> &'static str {
        match self {
            Session::Dispatch(_) => "Dispatch",
            Session::Edit(_) => "Edit",
        }
    }
}
