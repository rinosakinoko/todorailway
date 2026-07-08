use crate::edit_session::{
    error::InvalidOperationError,
    models::{warnings_for_template_train_path, DraftTemplateTrainPathWarning},
    DraftTemplateTrainPathMapping, DraftTemplateTrainPathView, IntoMEReult, TemplateTrainPath,
    TemplateTrainPathPersistMap, ValidatedTemplateTrainPath, ValidationError,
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
            DraftTemplateTrainPathMapping,
        ),
        CoreEditError,
    > {
        let draft = match &mut self.draft {
            Draft::TemplateTrainPath(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        apply_command_to_draft_template_train_path(draft, command)?;

        Ok((
            DraftTemplateTrainPathView::from(&*draft),
            warnings_for_template_train_path(draft),
            DraftTemplateTrainPathMapping::from(&*draft),
        ))
    }

    pub fn finalize_template_train_path(
        &self,
    ) -> Result<TemplateTrainPathPersistMap, CoreEditError> {
        let draft = match &self.draft {
            Draft::TemplateTrainPath(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        ValidatedTemplateTrainPath::from_draft(draft)
            .into_meresult()
            .map(Into::<TemplateTrainPath>::into)
            .map(Into::into)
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
                EditCommandForTemplateTimelineElement::SegmentName(n) => {
                    elem.segment_mut().set_name(n)
                }
                EditCommandForTemplateTimelineElement::SegmentNote(n) => {
                    elem.segment_mut().set_note(Some(n))
                }
                EditCommandForTemplateTimelineElement::DeleteSegmentNote => {
                    elem.segment_mut().set_note(None)
                }
                EditCommandForTemplateTimelineElement::SegmentDuration(d) => {
                    elem.segment_mut().set_duration(d)
                }
                EditCommandForTemplateTimelineElement::BufferName(n) => {
                    elem.buffer_mut().set_name(n)
                }
                EditCommandForTemplateTimelineElement::BufferDuration(d) => {
                    elem.buffer_mut().set_duration(d)
                }
            }
        }
    };
    Ok(())
}
