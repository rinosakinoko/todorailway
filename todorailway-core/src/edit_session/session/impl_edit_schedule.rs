use crate::{
    edit_session::{
        commands::{
            EditCommandForSchedule, EditCommandForTask, EditCommandForTemplateSchedule,
            EditCommandForTimelineElement, EditCommandForTrainPath,
        },
        error::InvalidOperationError,
        models::{
            warnings_for_template_schedule, DraftTemplateScheduleWarning, ValidatedTemplateSchedule,
        },
        warnings_for_schedule, DraftSchedule, DraftScheduleMapping, DraftScheduleView,
        DraftScheduleWarning, DraftTemplateSchedule, DraftTemplateSchedulePersistMap,
        DraftTemplateScheduleView, DraftTrainPath, DraftTrainPathOrSpaceTime, IntoMEReult,
        TemplateSchedule, TemplateSchedulePersistMap, ValidatedSchedule, ValidationError,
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

        C::PushTrainPathFromTemplate(template) => {
            draft.push_train_path_from_template(&template.try_into()?)
        }
        C::InsertTrainPathFromTemplate { index, template } => {
            draft.insert_train_path_from_template(index, &template.try_into()?)?
        }

        C::PushSpaceTime(d) => draft.push_space_time(d),
        C::InsertSpaceTime { index, duration } => draft.insert_space_time(index, duration)?,

        C::ReorderTrainPath {
            from_index,
            to_index,
        } => draft.reorder_train_path_or_space_time(from_index, to_index)?,
        C::RemoveFromTrainPaths { index } => draft.remove_train_path_or_space_time(index)?,
        C::EditTrainPath { index, command } => {
            apply_command_to_draft_train_path(draft, index, command)?
        }

        C::PushTask => draft.push_task(),
        C::InsertTask { index } => draft.insert_task(index)?,
        C::ReorderTask {
            from_index,
            to_index,
        } => draft.reorder_task(from_index, to_index)?,
        C::RemoveTask { index } => draft.remove_task(index)?,
        C::EditTask { index, command } => apply_command_to_draft_task(draft, index, command)?,
    };
    Ok(())
}

fn apply_command_to_draft_train_path(
    draft: &mut DraftSchedule,
    index: usize,
    command: EditCommandForTrainPath,
) -> Result<(), CoreEditError> {
    let path = {
        let length = draft.train_paths_len();
        let path = draft
            .train_paths_mut()
            .nth(index)
            .ok_or(InvalidOperationError::InvalidIndexForTrainPaths { length, index })?;
        let DraftTrainPathOrSpaceTime::TrainPath(path) = path else {
            return Err(
                InvalidOperationError::AttemptToEditTimeSpaceWithCommandForTrainPath.into(),
            );
        };
        path
    };
    type C = EditCommandForTrainPath;
    match command {
        C::SetName(n) => path.set_name(n),
        C::SetTrainType(t) => path.set_train_type(t),
        C::PushNewTimelineElement => path.push_timeline_element(),
        C::InsertNewTimelineElement { index } => path.insert_timeline_element(index)?,
        C::RemoveTimelineElement { index } => path.remove_timeline_element(index)?,
        C::ReorderTimelineElement {
            from_index,
            to_index,
        } => path.reorder_timeline_element(from_index, to_index)?,
        C::EditTimelineElement { index, command } => {
            apply_command_to_draft_timeline_element(path, index, command)?
        }
    };
    Ok(())
}

fn apply_command_to_draft_timeline_element(
    draft: &mut DraftTrainPath,
    index: usize,
    command: EditCommandForTimelineElement,
) -> Result<(), CoreEditError> {
    let len = draft.timeline_elements_len();
    let elem = draft
        .timeline_elements_mut()
        .nth(index)
        .ok_or(InvalidOperationError::InvalidIndexForTimelineElements { length: len, index })?;

    type C = EditCommandForTimelineElement;
    match command {
        C::SegmentName(n) => elem.segment_mut().set_name(n),
        C::SegmentDuration(d) => elem.segment_mut().set_duration(d),
        C::SegmentNote(n) => elem.segment_mut().set_note(Some(n)),
        C::DeleteSegmentNote => elem.segment_mut().set_note(None),
        C::BufferName(n) => elem.buffer_mut().set_name(n),
        C::BufferDuration(d) => elem.buffer_mut().set_duration(d),
    }
    Ok(())
}

fn apply_command_to_draft_task(
    draft: &mut DraftSchedule,
    index: usize,
    command: EditCommandForTask,
) -> Result<(), CoreEditError> {
    let length = draft.tasks_len();
    let task = draft
        .tasks_mut()
        .nth(index)
        .ok_or(InvalidOperationError::InvalidIndexForTasks { length, index })?;
    type C = EditCommandForTask;
    match command {
        C::SetTitle(n) => task.set_title(n),
        C::SetNote(n) => task.set_note(Some(n)),
        C::DeleteNote => task.set_note(None),
        C::SetSegment(id) => task.set_segment_id(Some(id)),
        C::DeleteSegment => task.set_segment_id(None),
    }
    Ok(())
}
