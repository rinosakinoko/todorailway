mod adapter;
mod engine;
mod error;
mod info;

pub use engine::TodorailwayEngine;
pub use error::{EngineError, EngineErrorKind, EngineOp};

#[allow(dead_code)]
#[cfg(feature = "test_fixture")]
pub mod test_fixture;
