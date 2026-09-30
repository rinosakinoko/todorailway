pub(crate) use core_to_contracts::*;

use todorailway_contracts as cont;
use todorailway_core::edit_session as core;
mod core_to_contracts {
    use super::*;

    pub(crate) fn draft_template_train_path_view_core_to_contract(
        core: core::DraftTemplateTrainPathView,
    ) -> cont::DraftTemplateTrainPathView {
        cont::DraftTemplateTrainPathView {
            train_path_id: *core.id_source.as_uuid(),
            draft_id: *core.draft_id.as_uuid(),
            name: core.name,
            train_type: core.train_type,
            timeline_elements: core
                .timeline_elements
                .into_iter()
                .map(draft_template_timeline_element_view_core_to_contract)
                .collect(),
        }
    }

    pub(crate) fn draft_template_timeline_element_view_core_to_contract(
        core: core::DraftTemplateTimelineElementView,
    ) -> cont::DraftTemplateTimelineElementView {
        cont::DraftTemplateTimelineElementView {
            id_key: core.id_key,
            name: core.name,
            note: core.note,
            segment_sec: core.segment.into(),
            buffer_sec: core.buffer.into(),
        }
    }
}
