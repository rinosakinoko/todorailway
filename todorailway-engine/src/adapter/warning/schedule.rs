use super::*;

pub(crate) fn schedule_warning_core_to_contract(
    core: core::DraftScheduleWarning,
) -> cont::DraftScheduleWarning {
    type C = core::DraftScheduleWarning;
    type Cont = cont::DraftScheduleWarning;
    match core {
        C::NotNamed => Cont::NotNamed,
        C::WithoutStartTime => Cont::WithoutStartTime,
        C::EmptySchedule => Cont::EmptySchedule,
        C::SpaceTimeNotPositive { index } => Cont::SpaceTimeNotPositive { index },
        C::TrainPath { index, details } => Cont::TrainPath {
            index,
            details: details
                .into_iter()
                .map(|d| train_path_warning_core_to_contract(d))
                .collect(),
        },
        C::Task { index, details } => Cont::Task {
            index,
            details: details
                .into_iter()
                .map(|d| task_warning_core_to_contract(d))
                .collect(),
        },
        C::TaskHasInvalidSegmentId { index } => Cont::TaskHasInvalidSegmentId { index },
        C::InvalidScheduleDuration => Cont::InvalidScheduleDuration,
    }
}

pub(crate) fn train_path_warning_core_to_contract(
    core: core::DraftTrainPathWarning,
) -> cont::DraftTrainPathWarning {
    type C = core::DraftTrainPathWarning;
    type Cont = cont::DraftTrainPathWarning;
    match core {
        C::NotNamed => Cont::NotNamed,
        C::InvalidTotalDuration => Cont::InvalidTotalDuration,
        C::WithoutTrainType => Cont::WithoutTrainType,
        C::EmptyTrainPath => Cont::EmptyTrainPath,
        C::TimelineElement { index, detail } => Cont::TimelineElement {
            index,
            detail: detail
                .into_iter()
                .map(|d| timeline_element_warning_core_to_contract(d))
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
        C::NotNamed => Cont::NotNamed,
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
        C::NotTitled => Cont::NotTitled,
    }
}
