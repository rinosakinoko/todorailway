use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use todorailway_types::{ScheduleKey, TimelineElementId, TrainPathId};
use uuid::Uuid;

use crate::{
    edit_session::{DraftSchedule, DraftScheduleMapping, ValidatedSchedule},
    models::{Schedule, ScheduleMapping, TimelineElementMapping, TrainPathMapping},
};

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap()
}
fn set_up_schedule_mapping() -> ScheduleMapping {
    ScheduleMapping {
        key: ScheduleKey::from_raw_parts(Uuid::new_v4(), 1),
        name: "Test Schedule".to_string(),
        note: Some("This is a test schedule.".to_string()),
        is_archived: false,
        start_time: base_time(),
        train_paths: vec![TrainPathMapping {
            id: TrainPathId::new_v4(),
            name: "Test Train Path".to_string(),
            train_type: todorailway_types::TrainType::Local,
            timeline_elements: vec![TimelineElementMapping {
                id: TimelineElementId::new_v4(),
                name: "Test Timeline Element".to_string(),
                note: Some("This is a test timeline element.".to_string()),
                segment: TimeDelta::seconds(600),
                buffer: TimeDelta::seconds(300),
            }],
            interval_from_previous: None,
            cached_duration: TimeDelta::seconds(900),
            cached_start_time: base_time(),
        }],
        tasks: vec![],
        cached_duration: TimeDelta::seconds(900),
    }
}

#[test]
fn instance_converted_is_equal_to_original() {
    // given
    let schedule_mapping = set_up_schedule_mapping();
    let original: Schedule = schedule_mapping.try_into().unwrap();

    // when
    let converted = {
        let c: ScheduleMapping = original.clone().into();
        let c = DraftScheduleMapping::from_domain_with_version_incremention(c);
        let c = DraftSchedule::restore(c);
        let c = ValidatedSchedule::from_draft(&c).unwrap();
        Schedule::from(c)
    };
    let mut converted_mapping: ScheduleMapping = converted.into();

    // then
    let original_mapping: ScheduleMapping = original.into();

    converted_mapping.key = original_mapping.key; // バーションkeyのインクリメントを無視するため。

    assert_eq!(original_mapping, converted_mapping);
}

#[test]
fn create_draft_from_instance_incrimenting_version() {
    // given
    let schedule_mapping = set_up_schedule_mapping();
    let original: Schedule = schedule_mapping.try_into().unwrap();

    // when
    let converted = {
        let c: ScheduleMapping = original.clone().into();
        let c = DraftScheduleMapping::from_domain_with_version_incremention(c);
        let c = DraftSchedule::restore(c);
        let c = ValidatedSchedule::from_draft(&c).unwrap();
        Schedule::from(c)
    };
    let converted_mapping: ScheduleMapping = converted.into();

    // then
    let original_mapping: ScheduleMapping = original.into();

    assert_eq!(original_mapping.key.id(), converted_mapping.key.id());
    assert_eq!(
        original_mapping.key.version().increment(),
        *converted_mapping.key.version()
    );
}
