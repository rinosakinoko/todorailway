pub(crate) use contracts_to_core::*;
pub(crate) use core_to_contracts::*;

use todorailway_contracts as cont;
use todorailway_core::edit_session as core;
mod core_to_contracts {
    use super::*;
    pub(crate) fn draft_schedule_view_core_to_contract(
        core: core::DraftScheduleView,
    ) -> cont::DraftScheduleView {
        let schedule_key = (*core.key_source.0.as_uuid(), core.key_source.1.value());

        cont::DraftScheduleView {
            schedule_key,
            draft_id: *core.draft_id.as_uuid(),
            name: core.name,
            note: core.note,
            is_archived: core.is_archived,
            start_time: core.start_time.into(),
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

    pub(crate) fn draft_train_path_or_space_time_view_core_to_contract(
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

    pub(crate) fn draft_train_path_view_core_to_contract(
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

    pub(crate) fn draft_timeline_element_view_core_to_contract(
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

    pub(crate) fn draft_task_view_core_to_contract(
        core: core::DraftTaskView,
    ) -> cont::DraftTaskView {
        cont::DraftTaskView {
            id: *core.id.as_uuid(),
            title: core.title,
            note: core.note,
            element_id: core.element_id.map(|id| *id.as_uuid()),
        }
    }
}

mod contracts_to_core {

    use todorailway_types::{
        DraftScheduleId, ScheduleId, ScheduleVersionId, TaskId, TimelineElementId, TrainPathId,
    };

    use super::*;

    pub(crate) fn draft_schedule_view_contract_to_core(
        contract: cont::DraftScheduleView,
    ) -> core::DraftScheduleView {
        let schedule_key = (
            ScheduleId::from_uuid(contract.schedule_key.0),
            ScheduleVersionId::from_value(contract.schedule_key.1),
        );

        core::DraftScheduleView {
            key_source: schedule_key,
            draft_id: DraftScheduleId::from_uuid(contract.draft_id),
            name: contract.name,
            note: contract.note,
            is_archived: contract.is_archived,
            start_time: *contract.start_time,
            train_paths: contract
                .train_paths
                .into_iter()
                .map(draft_train_path_or_space_time_view_contract_to_core)
                .collect(),
            tasks: contract
                .tasks
                .into_iter()
                .map(draft_task_view_contract_to_core)
                .collect(),
        }
    }

    pub(crate) fn draft_train_path_or_space_time_view_contract_to_core(
        contract: cont::DraftTrainPathOrSpaceTimeView,
    ) -> core::DraftTrainPathOrSpaceTimeView {
        match contract {
            cont::DraftTrainPathOrSpaceTimeView::TrainPath { view: train_path } => {
                core::DraftTrainPathOrSpaceTimeView::TrainPath(
                    draft_train_path_view_contract_to_core(train_path),
                )
            }
            cont::DraftTrainPathOrSpaceTimeView::SpaceTime {
                duration_sec,
                id_key,
            } => core::DraftTrainPathOrSpaceTimeView::SpaceTime {
                duration: *duration_sec,
                id_key,
            },
        }
    }

    pub(crate) fn draft_train_path_view_contract_to_core(
        contract: cont::DraftTrainPathView,
    ) -> core::DraftTrainPathView {
        core::DraftTrainPathView {
            train_path_id: TrainPathId::from_uuid(contract.train_path_id),
            name: contract.name,
            train_type: contract.train_type,
            timeline_elements: contract
                .timeline_elements
                .into_iter()
                .map(draft_timeline_element_view_contract_to_core)
                .collect(),
        }
    }

    pub(crate) fn draft_timeline_element_view_contract_to_core(
        contract: cont::DraftTimelineElementView,
    ) -> core::DraftTimelineElementView {
        core::DraftTimelineElementView {
            id: TimelineElementId::from_uuid(contract.id),
            name: contract.name,
            note: contract.note,
            segment: *contract.segment_sec,
            buffer: *contract.buffer_sec,
        }
    }

    pub(crate) fn draft_task_view_contract_to_core(
        contract: cont::DraftTaskView,
    ) -> core::DraftTaskView {
        core::DraftTaskView {
            id: TaskId::from_uuid(contract.id),
            title: contract.title,
            note: contract.note,
            element_id: contract.element_id.map(TimelineElementId::from_uuid),
        }
    }
}
