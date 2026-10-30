mod template_timeline_element;
mod template_train_path;

pub(crate) use template_timeline_element::{
    DraftTemplateTimelineElementWarning, ValidatedTemplateTimelineElement,
};
pub(crate) use template_train_path::{
    warnings_for_template_train_path, DraftTemplateTrainPathWarning, ValidatedTemplateTrainPath,
};

#[cfg(test)]
mod _test_template_timeline_element;
#[cfg(test)]
mod _test_template_train_path;
