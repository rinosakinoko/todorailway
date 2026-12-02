use todorailway_types::{TaskId, TimelineElementId, TrainPathId};

use crate::{
    edit_session::{
        commands::{
            EditCommandForSchedule, EditCommandForTask, EditCommandForTimelineElement,
            EditCommandForTrainPath,
        },
        error::InvalidOperationError,
        persistence_request::PersistenceRequestBuilder,
        EditPersistOp,
    },
    models::{
        warnings_for_schedule, CoreModelError, DraftSchedule, DraftScheduleMapping,
        DraftScheduleView, DraftTrainPath, DraftTrainPathOrSpaceTime,
    },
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

        C::PushTrainPathFromTemplate(template) => draft.push_train_path_from_template(
            &template.try_into().map_err(Into::<CoreModelError>::into)?,
        ),
        C::InsertTrainPathFromTemplate { index, template } => draft
            .insert_train_path_from_template(
                index,
                &template.try_into().map_err(Into::<CoreModelError>::into)?,
            )?,

        C::PushSpaceTime(d) => draft.push_space_time(d),
        C::InsertSpaceTime { index, duration } => draft.insert_space_time(index, duration)?,

        C::ReorderTrainPath {
            from_index,
            to_index,
        } => draft.reorder_train_path_or_space_time(from_index, to_index)?,
        C::RemoveTrainPath { id } => draft.remove_train_path(id)?,
        C::RemoveSpaceTime { id_key } => draft.remove_space_time(id_key)?,
        C::EditTrainPath { id, command } => apply_command_to_draft_train_path(draft, id, command)?,
        C::SetSpaceTimeDuration { id_key, duration } => {
            draft.set_space_time_duration(id_key, duration)?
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
        C::RemoveTask { id } => draft.remove_task(id)?,
        C::EditTask { id, command } => apply_command_to_draft_task(draft, id, command)?,
    };
    Ok(())
}

fn apply_command_to_draft_train_path(
    draft: &mut DraftSchedule,
    id: TrainPathId,
    command: EditCommandForTrainPath,
) -> Result<(), CoreEditError> {
    type C = EditCommandForTrainPath;
    type P = DraftTrainPathOrSpaceTime;

    let path = draft
        .train_paths_mut()
        .filter_map(|p| match p {
            P::TrainPath(train_path) => Some(train_path),
            _ => None,
        })
        .find(|p| p.train_path_id() == id)
        .ok_or(InvalidOperationError::TrainPathIdNotFound { id })?;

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
        C::RemoveTimelineElement { id } => path.remove_timeline_element(id)?,
        C::ReorderTimelineElement {
            from_index,
            to_index,
        } => path.reorder_timeline_element(from_index, to_index)?,
        C::EditTimelineElement { id, command } => {
            apply_command_to_draft_timeline_element(path, id, command)?
        }
    };
    Ok(())
}

fn apply_command_to_draft_timeline_element(
    draft: &mut DraftTrainPath,
    id: TimelineElementId,
    command: EditCommandForTimelineElement,
) -> Result<(), CoreEditError> {
    let elem = draft
        .timeline_elements_mut()
        .find(|e| e.id() == id)
        .ok_or(InvalidOperationError::TimelineElementIdNotFound { id })?;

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
    id: TaskId,
    command: EditCommandForTask,
) -> Result<(), CoreEditError> {
    let task = draft
        .tasks_mut()
        .find(|t| t.id() == id)
        .ok_or(InvalidOperationError::TaskIdNotFound { id })?;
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
