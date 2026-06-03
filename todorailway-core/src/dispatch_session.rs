mod error;
mod session;
pub(crate) mod train_dispatcher;

// --- public exports ---

pub mod dto;
pub use error::DispatchError;
pub use session::{
    CoreDispatchSession, CoreDispatchSessionResponse, CoreRestoreTriplet, DispatchSessionId,
};
