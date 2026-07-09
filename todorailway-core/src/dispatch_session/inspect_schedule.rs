use nonempty_collections::NonEmptyIterator;
use todorailway_types::{TaskId, TimelineElementId, TrainPathId};

use crate::{
    dispatch_session::error::InspectError,
    models::{Buffer, Schedule, Segment, Task, TimelineElement, TrainPath},
};

pub(crate) fn find_train_path_from_id(schedule: &Schedule, id: TrainPathId) -> Option<&TrainPath> {
    schedule.train_paths().find(|path| path.id() == &id)
}

pub(crate) fn find_task_from_id(schedule: &Schedule, id: TaskId) -> Option<&Task> {
    schedule.tasks().find(|task| task.id() == &id)
}

pub(crate) fn find_segment_from_id(path: &TrainPath, id: TimelineElementId) -> Option<&Segment> {
    path.timeline_elements()
        .map(|elem| elem.segment())
        .find(|elem| elem.id() == &id)
}
pub(crate) fn find_buffer_from_id(path: &TrainPath, id: TimelineElementId) -> Option<&Buffer> {
    path.timeline_elements()
        .map(|elem| elem.buffer())
        .find(|elem| elem.id() == &id)
}

pub(crate) fn find_timeline_element_from_id(
    path: &TrainPath,
    id: TimelineElementId,
) -> Option<&TimelineElement> {
    path.timeline_elements()
        .find(|elem| elem.buffer().id() == &id || elem.segment().id() == &id)
}

pub(crate) fn find_next_timeline_element_based_on_id(
    path: &TrainPath,
    id: TimelineElementId,
) -> Result<Option<&TimelineElement>, InspectError> {
    let mut elems = path.timeline_elements().into_iter();

    elems
        .find(|elem| elem.buffer().id() == &id || elem.segment().id() == &id)
        .ok_or(InspectError::TimelineElementRefBroken { element_id: id })?;

    Ok(elems.next())
}
pub(crate) fn find_next_train_path_based_on_id(
    schedule: &Schedule,
    id: TrainPathId,
) -> Result<Option<&TrainPath>, InspectError> {
    let mut paths = schedule.train_paths().into_iter();

    paths
        .find(|path| path.id() == &id)
        .ok_or(InspectError::TrainPathRefBroken { path_id: id })?;

    Ok(paths.next())
}

pub(crate) fn find_timeline_element_from_id_in_schedule(
    schedule: &Schedule,
    id: TimelineElementId,
) -> Option<&TimelineElement> {
    for path in schedule.train_paths() {
        if let Some(elem) = find_timeline_element_from_id(path, id) {
            return Some(elem);
        }
    }
    None
}

pub(crate) fn find_following_train_paths_after_id(
    schedule: &Schedule,
    id: TrainPathId,
) -> Result<impl Iterator<Item = &TrainPath>, InspectError> {
    let mut paths = schedule.train_paths().into_iter();

    paths
        .find(|path| path.id() == &id)
        .ok_or(InspectError::TrainPathRefBroken { path_id: id })?;

    Ok(paths)
}

pub(crate) fn find_following_timeline_elements_after_id(
    path: &TrainPath,
    id: TimelineElementId,
) -> Result<impl Iterator<Item = &TimelineElement>, InspectError> {
    let mut elems = path.timeline_elements().into_iter();

    elems
        .find(|elem| elem.buffer().id() == &id || elem.segment().id() == &id)
        .ok_or(InspectError::TimelineElementRefBroken { element_id: id })?;

    Ok(elems)
}
