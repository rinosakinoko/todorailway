use nonempty_collections::NonEmptyIterator;
use todorailway_types::{TaskId, TimelineElementId, TrainPathId};

use crate::{
    dispatch_session::{error::InspectionBrokenRefError, inspector::find_timeline_element_from_id},
    models::{Schedule, Task, TimelineElement, TrainPath},
};

pub(crate) fn find_train_path_from_id(schedule: &Schedule, id: TrainPathId) -> Option<&TrainPath> {
    schedule.train_paths().find(|path| path.id() == &id)
}

pub(crate) fn find_task_from_id(schedule: &Schedule, id: TaskId) -> Option<&Task> {
    schedule.tasks().find(|task| task.id() == &id)
}

pub(crate) fn find_next_train_path_based_on_id(
    schedule: &Schedule,
    id: TrainPathId,
) -> Result<Option<&TrainPath>, InspectionBrokenRefError> {
    let mut paths = schedule.train_paths().into_iter();

    paths
        .find(|path| path.id() == &id)
        .ok_or(InspectionBrokenRefError::TrainPath { path_id: id })?;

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
) -> Result<impl Iterator<Item = &TrainPath>, InspectionBrokenRefError> {
    let mut paths = schedule.train_paths().into_iter();

    paths
        .find(|path| path.id() == &id)
        .ok_or(InspectionBrokenRefError::TrainPath { path_id: id })?;

    Ok(paths)
}
