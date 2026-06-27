mod error;
mod schedule;
mod train_path;

pub use error::TemplateValidationError;

pub use train_path::ValidatedTemplateTrainPath;

pub(crate) use error::{TemplateScheduleValidationError, TemplateTrainPathValidationError};
