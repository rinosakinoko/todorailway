use serde::{Deserialize, Serialize};
use uuid::Uuid;
mod impl_edit_temp_path;
mod impl_edit_temp_schedule;

use crate::{
    edit_session::{
        commands::{
            EditCommandForTemplateTrainPath, EditSessionInitOption, TimelineElementSetting,
        },
        models::{Draft, DraftTemplateTrainPathMapping},
        DraftTemplateTrainPath, DraftTemplateTrainPathWarning, EditError,
    },
    models::{TemplateValidationError, ValidatedTemplateTrainPath},
    CoreError,
};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct EditSessionId(Uuid);
impl EditSessionId {
    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug)]
pub struct CoreEditSession {
    session_id: EditSessionId,
    draft: Draft,
}

impl CoreEditSession {
    pub fn new(option: EditSessionInitOption) -> Self {
        let draft = match option {
            EditSessionInitOption::NewTemplateTrainPath => Draft::new_template_train_path(),
            EditSessionInitOption::NewTemplateSchedule => Draft::new_template_schedule(),
            EditSessionInitOption::RestoreTemplateSchedule {
                schedule_mapping,
                validated_train_paths,
            } => Draft::from_template_schedule_mapping(schedule_mapping, validated_train_paths),
            EditSessionInitOption::NewSchedule => Draft::new_schedule(),
            EditSessionInitOption::RestoreTemplateTrainPath(mapping) => {
                Draft::from_template_train_path_mapping(mapping)
            }
        };
        Self {
            session_id: EditSessionId::new_v4(),
            draft,
        }
    }

    pub fn session_id(&self) -> &EditSessionId {
        &self.session_id
    }
}
