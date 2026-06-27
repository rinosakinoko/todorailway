use serde::{Deserialize, Serialize};
use uuid::Uuid;

mod mapping_template_train_path;
mod template_train_path;
use template_train_path::{DraftTemplateTimelineElement, DraftTemplateTrainPath};

pub(crate) enum Draft {
    RawSchedule(),
    TemplateSchedule(),
    TemplateTrainPath(DraftTemplateTrainPath),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct DraftId(Uuid);
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct DraftVersionId(u64);
