use super::*;

pub(crate) fn template_schedule_warning_core_to_contract(
    core: core::DraftTemplateScheduleWarning,
) -> cont::DraftTemplateScheduleWarning {
    type C = core::DraftTemplateScheduleWarning;
    type Cont = cont::DraftTemplateScheduleWarning;
    match core {
        C::EmptySchedule => Cont::EmptySchedule,
        C::DeletedTrainPath { id, index } => Cont::DeletedTrainPath {
            id: *id.as_uuid(),
            index,
        },
        C::InvalidScheduleDuration => Cont::InvalidScheduleDuration,
        C::InvalidSpaceTime { id_key } => Cont::InvalidSpaceTime { id_key },
    }
}
