use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use todorailway_types::{DraftId, DraftVersionId, ScheduleId, ScheduleVersionId};

use crate::edit_session::{models::ValidatedTemplateTrainPath, ValidatedTemplateSchedule};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftSchedule {
    schedule_key: Option<(ScheduleId, ScheduleVersionId)>,
    draft_id: DraftId,
    draft_version: DraftVersionId,
    name: Option<String>,
    note: Option<String>,
    is_archived: Option<bool>,
    start_time: Option<DateTime<Utc>>,
    train_paths: Vec<DraftTrainPath>,
    tasks: Vec<DraftTask>,
}
impl Default for DraftSchedule {
    fn default() -> Self {
        Self {
            schedule_key: None,
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: None,
            note: None,
            is_archived: None,
            start_time: None,
            train_paths: Vec::new(),
            tasks: Vec::new(),
        }
    }
}

impl DraftSchedule {
    fn from_template(
        schedule: ValidatedTemplateSchedule,
        train_paths: Vec<ValidatedTemplateTrainPath>,
        target_date: NaiveDate,
    ) -> Self {
        let start_naive_datetime = target_date.and_time(schedule.start_time());
        let start_datetime = Utc.from_utc_datetime(&start_naive_datetime);
        Self {
            schedule_key: None,
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: schedule.name().to_string().into(),
            note: schedule.note().map(Into::into),
            is_archived: None,
            start_time: Some(start_datetime),
            train_paths: unimplemented!(),
            tasks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTrainPath {}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTask {}


- Draft(domain, view, persist_map, restore_map)
- Validated(Draft->確定版への検証用)
- 確定版(domain, view, persist_map, restore_map)