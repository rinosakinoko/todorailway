mod error;
mod inspector;
mod session;
pub(crate) mod train_dispatcher;

// --- public exports ---

pub mod dto;
pub use error::CoreDispatchError;
pub use session::{DispatchSession, DispatchSessionId, DispatchSessionResponse, RestoreTriplet};
