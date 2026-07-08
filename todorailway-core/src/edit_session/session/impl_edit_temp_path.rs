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
    type C = EditCommandForTemplateTrainPath;
    match command {
        C::SetName(n) => draft.set_name(n),
        C::SetTrainType(t) => draft.set_train_type(t),

        C::PushNewTimelineElement => draft.push_timeline_element(),
        C::InsertNewTimelineElement { index } => draft.insert_timeline_element(index)?,

        C::RemoveTimelineElement { index } => draft.remove_timeline_element(index)?,
        C::ReorderTimelineElement {
            from_index,
            to_index,
        } => draft.reorder_timeline_element(from_index, to_index)?,

        C::EditTimelineElement { index, command } => {
            apply_command_to_draft_template_timeline_element(draft, command, index)?
        }
    };
    Ok(())
}

fn apply_command_to_draft_template_timeline_element(
    draft: &mut DraftTemplateTrainPath,
    command: EditCommandForTemplateTimelineElement,
    index: usize,
) -> Result<(), CoreEditError> {
    let len = draft.timeline_elements_len();
    let elem = draft
        .timeline_elements_mut()
        .nth(index)
        .ok_or(InvalidOperationError::InvalidIndexForTimelineElements { length: len, index })?;

    type C = EditCommandForTemplateTimelineElement;
    match command {
        C::SegmentName(n) => elem.segment_mut().set_name(n),

        C::SegmentNote(n) => elem.segment_mut().set_note(Some(n)),

        C::DeleteSegmentNote => elem.segment_mut().set_note(None),

        C::SegmentDuration(d) => elem.segment_mut().set_duration(d),

        C::BufferName(n) => elem.buffer_mut().set_name(n),

        C::BufferDuration(d) => elem.buffer_mut().set_duration(d),
    }
    Ok(())
}
