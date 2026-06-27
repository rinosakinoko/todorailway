use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    edit_session::{
        commands::{
            EditCommandForTemplateTrainPath, EditSessionInitOption, TimelineElementSetting,
        },
        models::{Draft, DraftTemplateTrainPathMapping},
        DraftTemplateTrainPathWarning, EditError,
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

impl CoreEditSession {
    pub fn edit_template_train_path(
        &mut self,
        command: EditCommandForTemplateTrainPath,
    ) -> Result<
        (
            DraftTemplateTrainPathMapping,
            Option<DraftTemplateTrainPathWarning>,
        ),
        CoreError,
    > {
        let draft = match &mut self.draft {
            Draft::TemplateTrainPath(draft) => draft,
            _ => return Err(EditError::InvalidDraftType.into()),
        };
        match command {
            EditCommandForTemplateTrainPath::SetName(n) => draft.set_name(n),
            EditCommandForTemplateTrainPath::SetTrainType(t) => draft.set_train_type(t),
            EditCommandForTemplateTrainPath::PushNewTimelineElement => {
                draft.push_timeline_element();
            }
            EditCommandForTemplateTrainPath::InsertNewTimelineElement { index } => {
                draft.insert_timeline_element(index)?
            }
            EditCommandForTemplateTrainPath::RemoveTimelineElement { index } => {
                draft.remove_timeline_element(index)?
            }
            EditCommandForTemplateTrainPath::ReorderTimelineElement {
                from_index,
                to_index,
            } => draft.reorder_timeline_element(from_index, to_index)?,
            EditCommandForTemplateTrainPath::EditTimelineElement { index, setting } => {
                let len = draft.timeline_elements().count();
                let elem = draft
                    .timeline_elements_mut()
                    .nth(index)
                    .ok_or(EditError::InvalidIndex { length: len, index })?;
                match setting {
                    TimelineElementSetting::SegmentName(n) => elem.segment_mut().set_name(n),
                    TimelineElementSetting::SegmentNote(n) => elem.segment_mut().set_note(Some(n)),
                    TimelineElementSetting::SegmentDuration(d) => {
                        elem.segment_mut().set_duration(d)
                    }
                    TimelineElementSetting::BufferName(n) => elem.buffer_mut().set_name(n),
                    TimelineElementSetting::BufferDuration(d) => elem.buffer_mut().set_duration(d),
                }
            }
        };

        let warning = if let Err(error) = ValidatedTemplateTrainPath::from_draft(draft) {
            Some(DraftTemplateTrainPathWarning::from(error))
        } else {
            None
        };

        Ok((DraftTemplateTrainPathMapping::from(&*draft), warning))
    }

    pub fn finalize_template_train_path(&self) -> Result<ValidatedTemplateTrainPath, CoreError> {
        let draft = match &self.draft {
            Draft::TemplateTrainPath(draft) => draft,
            _ => return Err(EditError::InvalidDraftType.into()),
        };
        ValidatedTemplateTrainPath::from_draft(draft)
            .map_err(Into::<TemplateValidationError>::into)
            .map_err(Into::into)
    }
}
