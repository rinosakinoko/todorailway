use crate::edit_session::{
    commands::{
        EditCommandForSchedule, EditCommandForTask, EditCommandForTimelineElement,
        EditCommandForTrainPath,
    },
    error::InvalidOperationError,
    persistence_request::PersistenceRequestBuilder,
    warnings_for_schedule, DraftSchedule, DraftScheduleMapping, DraftScheduleView, DraftTrainPath,
    DraftTrainPathOrSpaceTime, EditPersistOp,
};

use super::*;

impl CoreEditSession {
    pub fn edit_schedule(
        &mut self,
        command: EditCommandForSchedule,
    ) -> Result<EditResponse, CoreEditError> {
        let draft = match &mut self.draft {
            Draft::Schedule(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        apply_command_to_draft_schedule(draft, command)?;

        let request = {
            let mut b = PersistenceRequestBuilder::new();
            b.add_op(EditPersistOp::UpsertDraftSchedule {
                draft: DraftScheduleMapping::from(&*draft),
            });
            b.build()
        };

        Ok(EditResponse {
            draft: DraftInspection::Schedule {
                view: DraftScheduleView::from(&*draft),
                warnings: warnings_for_schedule(draft),
            },
            persistence_request: request,
        })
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

        C::PushTrainPath { name, train_type } => draft.push_train_path(name, train_type),
        C::InsertTrainPath {
            index,
            name,
            train_type,
        } => draft.insert_train_path(index, name, train_type)?,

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

        C::PushTask { title, element_id } => draft.push_task(title, element_id),
        C::InsertTask {
            index,
            title,
            element_id,
        } => draft.insert_task(index, title, element_id)?,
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
    type C = EditCommandForTrainPath;
    type P = DraftTrainPathOrSpaceTime;

    if let C::SetSpaceTime {
        duration: new_duration,
    } = command
    {
        let len = draft.train_paths_len();
        let path = draft
            .train_paths_mut()
            .nth(index)
            .ok_or(InvalidOperationError::InvalidIndexForTrainPaths { length: len, index })?;
        let P::SpaceTime(ref mut duration) = path else {
            return Err(
                InvalidOperationError::AttemptToEditTrainPathWithCommandForTimeSpace.into(),
            );
        };
        *duration = new_duration;
        return Ok(());
    }

    let path = {
        let length = draft.train_paths_len();
        let path = draft
            .train_paths_mut()
            .nth(index)
            .ok_or(InvalidOperationError::InvalidIndexForTrainPaths { length, index })?;
        let P::TrainPath(path) = path else {
            return Err(
                InvalidOperationError::AttemptToEditTimeSpaceWithCommandForTrainPath.into(),
            );
        };
        path
    };

    match command {
        C::SetName(n) => path.set_name(n),
        C::SetTrainType(t) => path.set_train_type(t),
        C::PushTimelineElement {
            name,
            segment,
            buffer,
        } => path.push_timeline_element(name, segment, buffer),
        C::InsertTimelineElement {
            index,
            name,
            segment,
            buffer,
        } => path.insert_timeline_element(index, name, segment, buffer)?,
        C::RemoveTimelineElement { index } => path.remove_timeline_element(index)?,
        C::ReorderTimelineElement {
            from_index,
            to_index,
        } => path.reorder_timeline_element(from_index, to_index)?,
        C::EditTimelineElement { index, command } => {
            apply_command_to_draft_timeline_element(path, index, command)?
        }
        C::SetSpaceTime { .. } => {
            return Err(
                InvalidOperationError::AttemptToEditTimeSpaceWithCommandForTrainPath.into(),
            );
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
        C::SetName(n) => elem.set_name(n),
        C::SetNote(n) => elem.set_note(Some(n)),
        C::DeleteNote => elem.set_note(None),
        C::SegmentDuration(d) => elem.set_segment(d),
        C::BufferDuration(d) => elem.set_buffer(d),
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
        C::SetElement(id) => task.set_element_id(Some(id)),
        C::DeleteElement => task.set_element_id(None),
    }
    Ok(())
}
