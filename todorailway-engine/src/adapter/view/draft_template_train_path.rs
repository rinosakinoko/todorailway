use crate::{EngineError, adapter::try_draft_template_train_path_io_into_mapping};
use todorailway_contracts as cont;
use todorailway_core::models as core;
use todorailway_io as io;

pub(crate) fn draft_template_train_path_io_to_contract_view(
    io: io::IoDraftTemplateTrainPath,
) -> Result<cont::DraftTemplateTrainPathView, EngineError> {
    let map = try_draft_template_train_path_io_into_mapping(io)?;
    let view: core::DraftTemplateTrainPathView =
        Into::<core::DraftTemplateTrainPathView>::into(map);
    let contract = draft_template_train_path_view_core_to_contract(view);
    Ok(contract)
}

fn draft_template_train_path_view_core_to_contract(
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

fn draft_template_timeline_element_view_core_to_contract(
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
