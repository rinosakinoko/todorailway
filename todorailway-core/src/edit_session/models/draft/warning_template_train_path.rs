use chrono::Duration;

use crate::edit_session::DraftTemplateTrainPath;

pub enum DraftTemplateTrainPathWarning {
    NotNamed,
    WithoutTrainType,
    EmptyTrainPath,
    NotNamedSegment { index: usize },
    TooLongTrainPath,
}

pub fn warnings_for_template_train_path(
    draft: &DraftTemplateTrainPath,
) -> Vec<DraftTemplateTrainPathWarning> {
    let mut warnings = Vec::new();
    if draft.name().is_none() {
        warnings.push(DraftTemplateTrainPathWarning::NotNamed);
    }
    if draft.train_type().is_none() {
        warnings.push(DraftTemplateTrainPathWarning::WithoutTrainType);
    }
    if draft.timeline_elements_len() == 0 {
        warnings.push(DraftTemplateTrainPathWarning::EmptyTrainPath);
    }
    for (index, elem) in draft.timeline_elements().enumerate() {
        if elem.segment().name().is_none() {
            warnings.push(DraftTemplateTrainPathWarning::NotNamedSegment { index });
        }
    }

    let is_duration_less_than_or_equal_to_24_hours = draft
        .timeline_elements()
        .map(|elem| elem.segment().duration() + elem.buffer().duration())
        .sum::<Duration>()
        <= Duration::hours(24);

    if !is_duration_less_than_or_equal_to_24_hours {
        warnings.push(DraftTemplateTrainPathWarning::TooLongTrainPath);
    }

    warnings
}
