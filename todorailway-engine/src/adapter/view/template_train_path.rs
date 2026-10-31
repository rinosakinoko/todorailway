use crate::{
    EngineError, EngineOp, adapter::try_template_train_path_io_into_mapping,
    error::MapErrIntoEngine,
};
use todorailway_contracts as cont;
use todorailway_core::models as core;
use todorailway_io as io;

pub(crate) fn template_train_path_io_to_contract_view(
    io: io::IoTemplateTrainPath,
) -> Result<cont::TemplateTrainPathView, EngineError> {
    let map = try_template_train_path_io_into_mapping(io)?;
    let view: core::TemplateTrainPathView = TryInto::<core::TemplateTrainPathView>::try_into(map)
        .map_err_into_engine(EngineOp::LoadTemplateTrainPath)?;
    let contract = template_train_path_view_core_to_contract(view);
    Ok(contract)
}

fn template_train_path_view_core_to_contract(
    core: core::TemplateTrainPathView,
) -> cont::TemplateTrainPathView {
    cont::TemplateTrainPathView {
        id: *core.id.as_uuid(),
        name: core.name,
        train_type: core.train_type,
        timeline_elements: core
            .timeline_elements
            .into_iter()
            .map(template_timeline_element_view_core_to_contract)
            .collect(),
        cached_duration_sec: core.cached_duration.into(),
    }
}

fn template_timeline_element_view_core_to_contract(
    core: core::TemplateTimelineElementView,
) -> cont::TemplateTimelineElementView {
    cont::TemplateTimelineElementView {
        name: core.name,
        note: core.note,
        segment_sec: core.segment.into(),
        buffer_sec: core.buffer.into(),
    }
}
