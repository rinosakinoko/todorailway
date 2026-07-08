use nonempty_collections::{IntoNonEmptyIterator, NonEmptyIterator};

use crate::edit_session::{
    error::InvalidOperationError,
    models::{warnings_for_template_train_path, DraftTemplateTrainPathWarning},
    DraftTemplateTrainPathView, ValidatedTemplateTrainPath, ValidationError,
};

use super::*;

impl CoreEditSession {
    pub fn edit_template_train_path(
        &mut self,
        command: EditCommandForTemplateTrainPath,
    ) -> Result<
        (
            DraftTemplateTrainPathView,
            Vec<DraftTemplateTrainPathWarning>,
        ),
        CoreEditError,
    > {
        let draft = match &mut self.draft {
            Draft::TemplateTrainPath(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        apply_command_to_draft_template_train_path(draft, command)?;
        let warnings = warnings_for_template_train_path(draft);

        Ok((DraftTemplateTrainPathView::from(&*draft), warnings))
    }

    pub fn finalize_template_train_path(
        &self,
    ) -> Result<ValidatedTemplateTrainPath, CoreEditError> {
        let draft = match &self.draft {
            Draft::TemplateTrainPath(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        ValidatedTemplateTrainPath::from_draft(draft)
            .ok()
            .map_err(|e| e.into_nonempty_iter().next().0)
            .map_err(Into::<ValidationError>::into)
            .map_err(Into::into)
    }
}

fn apply_command_to_draft_template_train_path(
    draft: &mut DraftTemplateTrainPath,
    command: EditCommandForTemplateTrainPath,
) -> Result<(), CoreEditError> {
    match command {
        EditCommandForTemplateTrainPath::SetName(n) => draft.set_name(n),
        EditCommandForTemplateTrainPath::SetTrainType(t) => draft.set_train_type(t),
        EditCommandForTemplateTrainPath::PushNewTimelineElement => draft.push_timeline_element(),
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
            let len = draft.timeline_elements_len();
            let elem = draft.timeline_elements_mut().nth(index).ok_or(
                InvalidOperationError::InvalidIndexForTimelineElements { length: len, index },
            )?;
            match setting {
                TimelineElementSetting::SegmentName(n) => elem.segment_mut().set_name(n),
                TimelineElementSetting::SegmentNote(n) => elem.segment_mut().set_note(n),
                TimelineElementSetting::SegmentDuration(d) => elem.segment_mut().set_duration(d),
                TimelineElementSetting::BufferName(n) => elem.buffer_mut().set_name(n),
                TimelineElementSetting::BufferDuration(d) => elem.buffer_mut().set_duration(d),
            }
        }
    };
    Ok(())
}
