use super::*;

pub(crate) fn template_train_path_warning_core_to_contract(
    core: core::DraftTemplateTrainPathWarning,
) -> cont::DraftTemplateTrainPathWarning {
    type C = core::DraftTemplateTrainPathWarning;
    type Cont = cont::DraftTemplateTrainPathWarning;
    match core {
        C::EmptyTrainPath => Cont::EmptyTrainPath,
        C::InvalidTotalDuration => Cont::InvalidTotalDuration,
        C::TimelineElement { id_key, details } => Cont::TimelineElement {
            id_key,
            details: details
                .into_iter()
                .map(template_timeline_element_warning_core_to_contract)
                .collect(),
        },
    }
}

pub(crate) fn template_timeline_element_warning_core_to_contract(
    core: core::DraftTemplateTimelineElementWarning,
) -> cont::DraftTemplateTimelineElementWarning {
    type C = core::DraftTemplateTimelineElementWarning;
    type Cont = cont::DraftTemplateTimelineElementWarning;
    match core {
        C::InvalidSegmentDuration => Cont::InvalidSegmentDuration,
        C::InvalidBufferDuration => Cont::InvalidBufferDuration,
    }
}
