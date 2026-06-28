use chrono::Duration;

use crate::edit_session::models::draft::template_schedule::template::{
    DraftTemplateSchedule, TemplateTrainPathOrSpaceTime,
};

pub enum DraftTemplateScheduleWarning {
    NotNamed,
    EmptySchedule,
    DeletedTrainPath,
    TooLongSchedule,
}

pub fn warnings_for_template_schedule(
    draft: &DraftTemplateSchedule,
) -> Vec<DraftTemplateScheduleWarning> {
    let mut warnings = Vec::new();
    if draft.name().is_none() {
        warnings.push(DraftTemplateScheduleWarning::NotNamed);
    }
    if draft.count_train_paths_without_space_times_and_deleted() == 0 {
        warnings.push(DraftTemplateScheduleWarning::EmptySchedule);
    }
    if draft.has_deleted_train_paths() {
        warnings.push(DraftTemplateScheduleWarning::DeletedTrainPath);
    }

    let is_duration_less_than_or_equal_to_24_hours = draft
        .train_paths()
        .filter_map(|p| match p {
            TemplateTrainPathOrSpaceTime::TrainPath(p) => Some(p.duration()),
            TemplateTrainPathOrSpaceTime::SpaceTime(d) => Some(*d),
            TemplateTrainPathOrSpaceTime::DeletedTrainPath(_) => None,
        })
        .sum::<Duration>()
        <= Duration::hours(24);
    if !is_duration_less_than_or_equal_to_24_hours {
        warnings.push(DraftTemplateScheduleWarning::TooLongSchedule);
    }

    warnings
}
