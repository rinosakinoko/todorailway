use todorailway_contracts as cont;
use todorailway_core::models as core;
use todorailway_io as io;

use crate::{
    EngineError, EngineOp, adapter::try_io_schedule_into_mapping, error::MapErrIntoEngine,
};

pub(crate) fn schedule_io_to_contract_view(
    io: io::IoSchedule,
) -> Result<cont::ScheduleView, EngineError> {
    let map = try_io_schedule_into_mapping(io)?;

    let view: core::ScheduleView =
        TryInto::<core::ScheduleView>::try_into(map).map_err_into_engine(EngineOp::LoadSchedule)?;

    Ok(cont::ScheduleView {
        schedule_id: *view.key.id().as_uuid(),
        version: view.key.version().value(),
        name: view.name,
        note: view.note,
        is_archived: view.is_archived,
        start_time: view.start_time.into(),
        cached_duration_sec: view.cached_duration.into(),
        train_paths: view
            .train_paths
            .into_iter()
            .map(train_path_view_core_to_contract)
            .collect(),
        tasks: view
            .tasks
            .into_iter()
            .map(task_view_core_to_contract)
            .collect(),
    })
}

fn train_path_view_core_to_contract(core: core::TrainPathView) -> cont::TrainPathView {
    cont::TrainPathView {
        id: *core.id.as_uuid(),
        name: core.name,
        train_type: core.train_type,
        timeline_elements: core
            .timeline_elements
            .into_iter()
            .map(timeline_element_view_core_to_contract)
            .collect(),
        cached_duration_sec: core.cached_duration.into(),
        cached_start_time: core.cached_start_time.into(),
        interval_from_previous: core.interval_from_previous.map(|i| i.into()),
    }
}
fn timeline_element_view_core_to_contract(
    core: core::TimelineElementView,
) -> cont::TimelineElementView {
    cont::TimelineElementView {
        id: *core.id.as_uuid(),
        name: core.name,
        note: core.note,
        segment_sec: core.segment.into(),
        buffer_sec: core.buffer.into(),
    }
}
fn task_view_core_to_contract(core: core::TaskView) -> cont::TaskView {
    cont::TaskView {
        id: *core.id.as_uuid(),
        title: core.title,
        note: core.note,
        element_id: core.element_id.map(|i| *i.as_uuid()),
    }
}
