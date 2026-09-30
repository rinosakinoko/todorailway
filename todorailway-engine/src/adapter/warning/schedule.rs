use super::*;

pub(crate) fn schedule_warning_core_to_contract(
    core: core::DraftScheduleWarning,
) -> cont::DraftScheduleWarning {
    type C = core::DraftScheduleWarning;
    type Cont = cont::DraftScheduleWarning;
    match core {
        C::EmptySchedule => Cont::EmptySchedule,
        C::InvalidSpaceTime { behind_path_id } => Cont::InvalidSpaceTime {
            behind_path_id: *behind_path_id.as_uuid(),
        },
        C::TrainPath { id, details } => Cont::TrainPath {
            id: *id.as_uuid(),
            details: details
                .into_iter()
                .map(train_path_warning_core_to_contract)
                .collect(),
        },
        C::Task { id, details } => Cont::Task {
            id: *id.as_uuid(),
            details: details
                .into_iter()
                .map(task_warning_core_to_contract)
                .collect(),
        },
        C::InvalidScheduleDuration => Cont::InvalidScheduleDuration,
    }
}

pub(crate) fn train_path_warning_core_to_contract(
    core: core::DraftTrainPathWarning,
) -> cont::DraftTrainPathWarning {
    type C = core::DraftTrainPathWarning;
    type Cont = cont::DraftTrainPathWarning;
    match core {
        C::InvalidTotalDuration => Cont::InvalidTotalDuration,
        C::EmptyTrainPath => Cont::EmptyTrainPath,
        C::TimelineElement { id, detail } => Cont::TimelineElement {
            id: *id.as_uuid(),
            details: detail
                .into_iter()
                .map(timeline_element_warning_core_to_contract)
                .collect(),
        },
    }
}

pub(crate) fn timeline_element_warning_core_to_contract(
    core: core::DraftTimelineElementWarning,
) -> cont::DraftTimelineElementWarning {
    type C = core::DraftTimelineElementWarning;
    type Cont = cont::DraftTimelineElementWarning;
    match core {
        C::InvalidSegmentDuration => Cont::InvalidSegmentDuration,
        C::InvalidBufferDuration => Cont::InvalidBufferDuration,
    }
}

pub(crate) fn task_warning_core_to_contract(
    core: core::DraftTaskWarning,
) -> cont::DraftTaskWarning {
    type C = core::DraftTaskWarning;
    type Cont = cont::DraftTaskWarning;
    match core {
        C::HasInvalidElementId => Cont::HasInvalidElementId,
    }
}
