use crate::edit_session::{
    error::InvalidOperationError, models::warnings_for_template_train_path,
    persistence_request::PersistenceRequestBuilder, DraftTemplateTrainPathMapping,
    DraftTemplateTrainPathView, EditPersistOp,
};

use super::*;

impl CoreEditSession {
    pub fn edit_template_train_path(
        &mut self,
        command: EditCommandForTemplateTrainPath,
    ) -> Result<EditResponse, CoreEditError> {
        let draft = match &mut self.draft {
            Draft::TemplateTrainPath(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        apply_command_to_draft_template_train_path(draft, command)?;

        let request = {
            let mut b = PersistenceRequestBuilder::new();
            b.add_op(EditPersistOp::UpsertDraftTemplateTrainPath {
                draft: DraftTemplateTrainPathMapping::from(&*draft),
            });
            b.build()
        };

        Ok(EditResponse {
            draft: DraftInspection::TemplateTrainPath {
                view: DraftTemplateTrainPathView::from(&*draft),
                warnings: warnings_for_template_train_path(draft),
            },
            persistence_request: request,
        })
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

        C::PushTimelineElement {
            name,
            segment,
            buffer,
        } => draft.push_timeline_element(name, segment, buffer),
        C::InsertTimelineElement {
            index,
            name,
            segment,
            buffer,
        } => draft.insert_timeline_element(index, name, segment, buffer)?,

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
        C::SetName(n) => elem.set_name(n),
        C::SetNote(n) => elem.set_note(Some(n)),
        C::DeleteNote => elem.set_note(None),
        C::SegmentDuration(d) => elem.set_segment(d),
        C::BufferDuration(d) => elem.set_buffer(d),
    }
    Ok(())
}
