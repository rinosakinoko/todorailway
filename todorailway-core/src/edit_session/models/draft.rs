mod mapping_template_train_path;
mod template_train_path;
mod warning_template_train_path;
pub(crate) use template_train_path::{
    DraftTemplateBuffer, DraftTemplateSegment, DraftTemplateTimelineElement, DraftTemplateTrainPath,
};

pub use mapping_template_train_path::DraftTemplateTrainPathMapping;
pub use warning_template_train_path::{
    warnings_for_template_train_path, DraftTemplateTrainPathWarning,
};

#[derive(Debug)]
pub(crate) enum Draft {
    Schedule(),
    TemplateSchedule(),
    TemplateTrainPath(DraftTemplateTrainPath),
}
impl Draft {
    pub(crate) fn new_schedule() -> Self {
        unimplemented!()
    }
    pub(crate) fn new_template_schedule() -> Self {
        unimplemented!()
    }

    pub(crate) fn new_template_train_path() -> Self {
        Self::TemplateTrainPath(DraftTemplateTrainPath::new())
    }

    pub(crate) fn from_template_train_path_mapping(
        mapping: mapping_template_train_path::DraftTemplateTrainPathMapping,
    ) -> Self {
        Self::TemplateTrainPath(DraftTemplateTrainPath::from_mapping(mapping))
    }
}
