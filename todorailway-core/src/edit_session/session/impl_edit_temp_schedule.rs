use crate::edit_session::{
    commands::EditCommandForTemplateSchedule,
    models::{
        warnings_for_template_schedule, DraftTemplateScheduleWarning, ValidatedTemplateSchedule,
    },
    DraftTemplateSchedule, DraftTemplateScheduleMapping, TemplateValidationError,
};

use super::*;

impl CoreEditSession {
    pub fn edit_template_schedule(
        &mut self,
        command: EditCommandForTemplateSchedule,
    ) -> Result<
        (
            DraftTemplateScheduleMapping,
            Vec<DraftTemplateScheduleWarning>,
        ),
        CoreError,
    > {
        let draft = match &mut self.draft {
            Draft::TemplateSchedule(draft) => draft,
            _ => return Err(EditError::InvalidDraftType.into()),
        };

        apply_command_to_draft_template_schedule(draft, command)?;
        let warnings = warnings_for_template_schedule(draft);

        Ok((DraftTemplateScheduleMapping::from(&*draft), warnings))
    }

    pub fn finalize_template_schedule(&self) -> Result<ValidatedTemplateSchedule, CoreError> {
        let draft = match &self.draft {
            Draft::TemplateSchedule(draft) => draft,
            _ => return Err(EditError::InvalidDraftType.into()),
        };
        ValidatedTemplateSchedule::from_draft(draft)
            .map_err(Into::<TemplateValidationError>::into)
            .map_err(Into::into)
    }
}

fn apply_command_to_draft_template_schedule(
    draft: &mut DraftTemplateSchedule,
    command: EditCommandForTemplateSchedule,
) -> Result<(), EditError> {
    match command {
        EditCommandForTemplateSchedule::SetName(n) => draft.set_name(n),
        EditCommandForTemplateSchedule::SetNote(n) => draft.set_note(n),
        EditCommandForTemplateSchedule::SetStartTime(t) => draft.set_start_time(t),
        EditCommandForTemplateSchedule::PushTrainPath(path) => draft.push_train_path(path),
        EditCommandForTemplateSchedule::InsertTrainPath { index, path } => {
            draft.insert_train_path(index, path)?
        }
        EditCommandForTemplateSchedule::PushSpaceTime(duration) => draft.push_space_time(duration),
        EditCommandForTemplateSchedule::InsertSpaceTime { index, duration } => {
            draft.insert_space_time(index, duration)?
        }
        EditCommandForTemplateSchedule::ReorderTrainPath {
            from_index,
            to_index,
        } => draft.reorder_train_path(from_index, to_index)?,
        EditCommandForTemplateSchedule::RemoveFromTrainPaths { index } => {
            draft.remove_from_train_paths(index)?
        }
    };
    Ok(())
}
