mod mapping;
mod template;
mod warning;

pub(crate) use template::{DraftTemplateTimelineElement, DraftTemplateTrainPath};
pub(crate) use warning::warnings_for_template_train_path;

pub use mapping::DraftTemplateTrainPathMapping;
pub use warning::DraftTemplateTrainPathWarning;
