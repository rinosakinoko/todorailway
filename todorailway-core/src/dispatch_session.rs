mod error;
mod inspect_schedule;
mod session;
pub(crate) mod train_dispatcher;

// --- public exports ---

pub mod dto;
pub use error::CoreDispatchError;
pub use session::{
    CoreDispatchSession, CoreDispatchSessionResponse, CoreRestoreTriplet, DispatchSessionId,
};
