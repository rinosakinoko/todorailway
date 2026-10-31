use crate::{EngineError, adapter::try_draft_schedule_io_into_mapping};
use todorailway_contracts as cont;
use todorailway_core::models as core;
use todorailway_io as io;

pub(crate) fn draft_schedule_io_to_contract_view(
    io: io::IoDraftSchedule,
) -> Result<cont::DraftScheduleView, EngineError> {
    let map = try_draft_schedule_io_into_mapping(io)?;
    let view: core::DraftScheduleView = map.into();
    let contract = draft_schedule_view_core_to_contract(view);

    Ok(contract)
}

fn draft_schedule_view_core_to_contract(core: core::DraftScheduleView) -> cont::DraftScheduleView {
    cont::DraftScheduleView {
        schedule_key: (*core.key_source.0.as_uuid(), core.key_source.1.value()),
        draft_id: *core.draft_id.as_uuid(),
        is_archived: core.is_archived,
        start_time: core.start_time.into(),
        name: core.name,
        note: core.note,
        train_paths: core
            .train_paths
            .into_iter()
            .map(draft_train_path_or_space_time_view_core_to_contract)
            .collect(),
        tasks: core
            .tasks
            .into_iter()
            .map(draft_task_view_core_to_contract)
            .collect(),
    }
}

fn draft_train_path_or_space_time_view_core_to_contract(
    core: core::DraftTrainPathOrSpaceTimeView,
) -> cont::DraftTrainPathOrSpaceTimeView {
    match core {
        core::DraftTrainPathOrSpaceTimeView::TrainPath(train_path) => {
            cont::DraftTrainPathOrSpaceTimeView::TrainPath {
                view: draft_train_path_view_core_to_contract(train_path),
            }
        }
        core::DraftTrainPathOrSpaceTimeView::SpaceTime { duration, id_key } => {
            cont::DraftTrainPathOrSpaceTimeView::SpaceTime {
                duration_sec: duration.into(),
                id_key,
            }
        }
    }
}

fn draft_train_path_view_core_to_contract(
    core: core::DraftTrainPathView,
) -> cont::DraftTrainPathView {
    cont::DraftTrainPathView {
        train_path_id: *core.train_path_id.as_uuid(),
        name: core.name,
        train_type: core.train_type,
        timeline_elements: core
            .timeline_elements
            .into_iter()
            .map(draft_timeline_element_view_core_to_contract)
            .collect(),
    }
}

fn draft_timeline_element_view_core_to_contract(
    core: core::DraftTimelineElementView,
) -> cont::DraftTimelineElementView {
    cont::DraftTimelineElementView {
        id: *core.id.as_uuid(),
        name: core.name,
        note: core.note,
        segment_sec: core.segment.into(),
        buffer_sec: core.buffer.into(),
    }
}

fn draft_task_view_core_to_contract(core: core::DraftTaskView) -> cont::DraftTaskView {
    cont::DraftTaskView {
        id: *core.id.as_uuid(),
        title: core.title,
        note: core.note,
        element_id: core.element_id.map(|t| *t.as_uuid()),
    }
}
