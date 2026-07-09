use nonempty_collections::NonEmptyIterator;
use todorailway_types::TimelineElementId;

use crate::{
    dispatch_session::error::InspectError,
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
) -> Result<Option<&TimelineElement>, InspectError> {
    let mut elems = path.timeline_elements().into_iter();

    elems
        .find(|elem| elem.id() == &id)
        .ok_or(InspectError::TimelineElementRefBroken { element_id: id })?;

    Ok(elems.next())
}
pub(crate) fn find_following_timeline_elements_after_id(
    path: &TrainPath,
    id: TimelineElementId,
) -> Result<impl Iterator<Item = &TimelineElement>, InspectError> {
    let mut elems = path.timeline_elements().into_iter();

    elems
        .find(|elem| elem.id() == &id)
        .ok_or(InspectError::TimelineElementRefBroken { element_id: id })?;

    Ok(elems)
}
