use crate::edit_session::{
    commands::EditCommandForTemplateSchedule,
    error::InvalidOperationError,
    models::{
        warnings_for_template_schedule, DraftTemplateScheduleWarning, ValidatedTemplateSchedule,
    },
    persistence_request::PersistenceRequestBuilder,
    DraftTemplateSchedule, DraftTemplateSchedulePersistMap, DraftTemplateScheduleView,
    EditPersistOp, EditPersistenceRequest, IntoMEReult, TemplateSchedule, ValidationError,
};

use super::*;

impl CoreEditSession {
    pub fn edit_template_schedule(
        &mut self,
        command: EditCommandForTemplateSchedule,
    ) -> Result<
        (
            DraftTemplateScheduleView,
            Vec<DraftTemplateScheduleWarning>,
            EditPersistenceRequest,
        ),
        CoreEditError,
    > {
        let draft = match &mut self.draft {
            Draft::TemplateSchedule(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        apply_command_to_draft_template_schedule(draft, command)?;

        let request = {
            let mut b = PersistenceRequestBuilder::new();
            b.add_op(EditPersistOp::UpsertDraftTemplateSchedule {
                draft: DraftTemplateSchedulePersistMap::from(&*draft),
            });
            b.build()
        };

        Ok((
            DraftTemplateScheduleView::from(&*draft),
            warnings_for_template_schedule(draft),
            request,
        ))
    }

    pub fn finalize_template_schedule(&self) -> Result<EditPersistenceRequest, CoreEditError> {
        let draft = match &self.draft {
            Draft::TemplateSchedule(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        let schedule = ValidatedTemplateSchedule::from_draft(draft)
            .into_meresult()
            .map(Into::<TemplateSchedule>::into)
            .map(Into::into)
            .map_err(Into::<ValidationError>::into)?;

        let request = {
            let mut b = PersistenceRequestBuilder::new();
            b.add_op(EditPersistOp::SaveTemplateSchedule { schedule });
            b.add_op(EditPersistOp::DeleteDraft {
                draft_id: draft.draft_id(),
            });
            b.build()
        };

        Ok(request)
    }
}

fn apply_command_to_draft_template_schedule(
    draft: &mut DraftTemplateSchedule,
    command: EditCommandForTemplateSchedule,
) -> Result<(), CoreEditError> {
    type C = EditCommandForTemplateSchedule;
    match command {
        C::SetName(n) => draft.set_name(n),

        C::SetNote(n) => draft.set_note(Some(n)),

        C::DeleteNote => draft.set_note(None),

        C::SetStartTime(t) => draft.set_start_time(t),

        C::PushTrainPath(path) => draft.push_train_path(path.try_into()?),

        C::InsertTrainPath { index, path } => draft.insert_train_path(index, path.try_into()?)?,

        C::PushSpaceTime(duration) => draft.push_space_time(duration),

        C::InsertSpaceTime { index, duration } => draft.insert_space_time(index, duration)?,

        C::ReorderTrainPath {
            from_index,
            to_index,
        } => draft.reorder_train_path(from_index, to_index)?,

        C::RemoveFromTrainPaths { index } => draft.remove_from_train_paths(index)?,
    };
    Ok(())
}
