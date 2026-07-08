use crate::{
    edit_session::{
        commands::{EditCommandForSchedule, EditCommandForTemplateSchedule},
        error::InvalidOperationError,
        models::{
            warnings_for_template_schedule, DraftTemplateScheduleWarning, ValidatedTemplateSchedule,
        },
        warnings_for_schedule, DraftSchedule, DraftScheduleMapping, DraftScheduleView,
        DraftScheduleWarning, DraftTemplateSchedule, DraftTemplateSchedulePersistMap,
        DraftTemplateScheduleView, IntoMEReult, TemplateSchedule, TemplateSchedulePersistMap,
        ValidatedSchedule, ValidationError,
    },
    models::{Schedule, ScheduleMapping},
};

use super::*;

impl CoreEditSession {
    pub fn edit_schedule(
        &mut self,
        command: EditCommandForSchedule,
    ) -> Result<
        (
            DraftScheduleView,
            Vec<DraftScheduleWarning>,
            DraftScheduleMapping,
        ),
        CoreEditError,
    > {
        let draft = match &mut self.draft {
            Draft::Schedule(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        apply_command_to_draft_schedule(draft, command)?;

        Ok((
            DraftScheduleView::from(&*draft),
            warnings_for_schedule(draft),
            DraftScheduleMapping::from(&*draft),
        ))
    }

    pub fn finalize_schedule(&self) -> Result<ScheduleMapping, CoreEditError> {
        let draft = match &self.draft {
            Draft::Schedule(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        ValidatedSchedule::from_draft(draft)
            .into_meresult()
            .map(Into::<Schedule>::into)
            .map(Into::into)
            .map_err(Into::<ValidationError>::into)
            .map_err(Into::into)
    }
}

fn apply_command_to_draft_schedule(
    draft: &mut DraftSchedule,
    command: EditCommandForSchedule,
) -> Result<(), CoreEditError> {
    type C = EditCommandForSchedule;

    match command {
        C::SetName(n) => draft.set_name(n),

        C::SetNote(n) => draft.set_note(Some(n)),

        C::DeleteNote => draft.set_note(None),

        C::SetStartTime(t) => draft.set_start_time(t),

        C::PushTrainPath => draft.push_train_path(),

        C::InsertTrainPath { index } => draft.insert_train_path(index)?,

        C::PushTrainPathFromTemplate(template) => draft.push_train_path_from_template(template),

        C::InsertTrainPathFromTemplate { index, template } => {
            draft.insert_train_path_from_template(index, template)?
        }

        C::PushSpaceTime(d) => draft.push_space_time(d),

        C::InsertSpaceTime { index, duration } => draft.insert_space_time(index, duration)?,

        C::ReorderTrainPath {
            from_index,
            to_index,
        } => draft.reorder_train_path(from_index, to_index)?,

        C::RemoveFromTrainPaths { index } => draft.remove_from_train_paths(index)?,

        C::EditTrainPath { index, command } => draft.edit_train_pathi(index, command)?,

        C::EditTask { index, command } => draft.edit_task(index, command)?,

        C::PushTask => draft.push_task(),

        C::InsertTask { index } => draft.insert_task(index)?,

        C::ReorderTask {
            from_index,
            to_index,
        } => draft.reorder_task(from_index, to_index)?,

        C::RemoveTask { index } => draft.remove_task(index)?,

        C::EditTask { index, command } => draft.edit_task(index, command)?,
    };
    Ok(())
}
