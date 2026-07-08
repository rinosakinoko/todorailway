use crate::edit_session::{
    commands::EditCommandForTemplateSchedule,
    error::InvalidOperationError,
    models::{
        warnings_for_template_schedule, DraftTemplateScheduleWarning, ValidatedTemplateSchedule,
    },
    DraftTemplateSchedule, DraftTemplateSchedulePersistMap, DraftTemplateScheduleView, IntoMEReult,
    TemplateSchedule, TemplateSchedulePersistMap, ValidationError,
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
            DraftTemplateSchedulePersistMap,
        ),
        CoreEditError,
    > {
        let draft = match &mut self.draft {
            Draft::TemplateSchedule(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        apply_command_to_draft_template_schedule(draft, command)?;

        Ok((
            DraftTemplateScheduleView::from(&*draft),
            warnings_for_template_schedule(draft),
            DraftTemplateSchedulePersistMap::from(&*draft),
        ))
    }

    pub fn finalize_template_schedule(&self) -> Result<TemplateSchedulePersistMap, CoreEditError> {
        let draft = match &self.draft {
            Draft::TemplateSchedule(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        ValidatedTemplateSchedule::from_draft(draft)
            .into_meresult()
            .map(Into::<TemplateSchedule>::into)
            .map(Into::into)
            .map_err(Into::<ValidationError>::into)
            .map_err(Into::into)
    }
}

fn apply_command_to_draft_template_schedule(
    draft: &mut DraftTemplateSchedule,
    command: EditCommandForTemplateSchedule,
) -> Result<(), CoreEditError> {
    match command {
        EditCommandForTemplateSchedule::SetName(n) => draft.set_name(n),
        EditCommandForTemplateSchedule::SetNote(n) => draft.set_note(Some(n)),
        EditCommandForTemplateSchedule::DeleteNote => draft.set_note(None),
        EditCommandForTemplateSchedule::SetStartTime(t) => draft.set_start_time(t),
        EditCommandForTemplateSchedule::PushTrainPath(path) => {
            draft.push_train_path(path.try_into()?)
        }
        EditCommandForTemplateSchedule::InsertTrainPath { index, path } => {
            draft.insert_train_path(index, path.try_into()?)?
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
