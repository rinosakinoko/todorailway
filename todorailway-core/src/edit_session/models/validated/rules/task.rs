pub(crate) mod domain {
    use todorailway_types::TimelineElementId;

    use crate::edit_session::TaskValidationError;

    pub(crate) fn element_id_is_valid(
        elem_id: Option<TimelineElementId>,
        valid_elem_ids: &[TimelineElementId],
    ) -> Result<Option<TimelineElementId>, TaskValidationError> {
        let Some(id) = elem_id else {
            return Ok(None);
        };

        if valid_elem_ids.contains(&id) {
            Ok(Some(id))
        } else {
            Err(TaskValidationError::HasInvalidElementId { elem_id: id })
        }
    }
}
