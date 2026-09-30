use chrono::{DateTime, TimeDelta, Utc};
use nonempty_collections::NonEmptyIterator;
use todorailway_types::TimelineElementId;

use crate::{
    dispatch_session::error::InspectionBrokenRefError,
    models::{TimelineElement, TrainPath},
};

pub(crate) fn find_timeline_element_from_id(
    path: &TrainPath,
    id: TimelineElementId,
) -> Option<&TimelineElement> {
    path.timeline_elements().find(|elem| elem.id() == &id)
}

pub(crate) fn find_next_timeline_element_based_on_id(
    path: &TrainPath,
    id: TimelineElementId,
) -> Result<Option<&TimelineElement>, InspectionBrokenRefError> {
    let mut elems = path.timeline_elements().into_iter();

    elems
        .find(|elem| elem.id() == &id)
        .ok_or(InspectionBrokenRefError::TimelineElement { element_id: id })?;

    Ok(elems.next())
}
pub(crate) fn find_following_timeline_elements_after_id(
    path: &TrainPath,
    id: TimelineElementId,
) -> Result<impl Iterator<Item = &TimelineElement>, InspectionBrokenRefError> {
    let mut elems = path.timeline_elements().into_iter();

    elems
        .find(|elem| elem.id() == &id)
        .ok_or(InspectionBrokenRefError::TimelineElement { element_id: id })?;

    Ok(elems)
}
pub(crate) fn calc_timeline_element_start_time(
    path: &TrainPath,
    elem_id: TimelineElementId,
) -> Result<DateTime<Utc>, InspectionBrokenRefError> {
    let mut accum_elems_duration = TimeDelta::zero();
    let start_time = path.cached_start_time();

    for elem in path.timeline_elements() {
        if elem.id() == &elem_id {
            return Ok(start_time + accum_elems_duration);
        }
        accum_elems_duration += elem.segment().as_time_delta() + elem.buffer().as_time_delta();
    }

    Err(InspectionBrokenRefError::TimelineElement {
        element_id: elem_id,
    })
}
