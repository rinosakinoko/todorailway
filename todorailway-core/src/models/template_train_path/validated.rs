mod template_timeline_element;
mod template_train_path;

pub(crate) use template_timeline_element::ValidatedTemplateTimelineElement;
pub(crate) use template_train_path::{
    warnings_for_template_train_path, ValidatedTemplateTrainPath,
};

pub use template_timeline_element::DraftTemplateTimelineElementWarning;
pub use template_train_path::DraftTemplateTrainPathWarning;

#[cfg(test)]
mod _test_template_timeline_element;
#[cfg(test)]
mod _test_template_train_path;
