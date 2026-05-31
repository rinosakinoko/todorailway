use todorailway_core::{
    CoreError,
    dispatch_session::{CoreDispatchSession, CoreRestoreTriplet},
    models::RawSchedule,
};

use crate::{EngineError, error::InvalidSequenceError};

pub enum Session {
    Dispatch(Box<CoreDispatchSession>),
    Edit(),
}

// コンストラクタ系impl
impl Session {
    pub(crate) fn new_dispatch(schedule: RawSchedule) -> Result<Self, CoreError> {
        let session = CoreDispatchSession::new(schedule)?;
        Ok(Session::Dispatch(Box::new(session)))
    }

    pub(crate) fn restore_dispatch(triplet: CoreRestoreTriplet) -> Result<Self, CoreError> {
        let session = CoreDispatchSession::restore(triplet)?;
        Ok(Session::Dispatch(Box::new(session)))
    }

    pub(crate) fn dispatch_core_mut(&mut self) -> Result<&mut CoreDispatchSession, EngineError> {
        match self {
            Session::Dispatch(core) => Ok(core),
            _ => Err(InvalidSequenceError::UnexpectedSession {
                expected: "Dispatch",
                found: self.current_session_kind(),
            }
            .into()),
        }
    }

    pub(crate) fn into_dispatch_core(self) -> Result<CoreDispatchSession, EngineError> {
        match self {
            Session::Dispatch(core) => Ok(*core),
            _ => Err(InvalidSequenceError::UnexpectedSession {
                expected: "Dispatch",
                found: self.current_session_kind(),
            }
            .into()),
        }
    }

    fn current_session_kind(&self) -> &'static str {
        match self {
            Session::Dispatch(_) => "Dispatch",
            Session::Edit() => "Edit",
        }
    }
}
