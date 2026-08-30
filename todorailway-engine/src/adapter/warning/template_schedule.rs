use super::*;

pub(crate) fn template_schedule_warning_core_to_contract(
    core: core::DraftTemplateScheduleWarning,
) -> cont::DraftTemplateScheduleWarning {
    type C = core::DraftTemplateScheduleWarning;
    type Cont = cont::DraftTemplateScheduleWarning;
    match core {
        C::EmptySchedule => Cont::EmptySchedule,
        C::DeletedTrainPath { index } => Cont::DeletedTrainPath { index },
        C::InvalidScheduleDuration => Cont::InvalidScheduleDuration,
        C::SpaceTimeNotPositive { index } => Cont::SpaceTimeNotPositive { index },
    }
}
