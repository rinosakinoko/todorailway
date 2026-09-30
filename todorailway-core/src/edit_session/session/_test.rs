use chrono::{DateTime, NaiveTime, TimeZone, Utc};
use todorailway_types::TrainType;

use super::*;

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

#[test]
fn session_with_schedule_inspection() {
    // given
    let option = EditSessionInitOption::NewSchedule {
        name: "test_schedule".to_string(),
        start_time: base_time(),
    };
    let (session, _req) = CoreEditSession::new(option).unwrap();

    // when
    let inspection = session.inspect();
    // then
    assert!(matches!(inspection, DraftInspection::Schedule { .. }));
}

#[test]
fn session_with_template_schedule_inspection() {
    // given
    let option = EditSessionInitOption::NewTemplateSchedule {
        start_time: NaiveTime::from_hms_opt(0, 0, 0).unwrap(),
        name: "test_template_schedule".to_string(),
    };
    let (session, _req) = CoreEditSession::new(option).unwrap();

    // when
    let inspection = session.inspect();
    // then
    assert!(matches!(
        inspection,
        DraftInspection::TemplateSchedule { .. }
    ));
}

#[test]
fn session_with_template_train_path_inspection() {
    // given
    let option = EditSessionInitOption::NewTemplateTrainPath {
        name: "test_template_train_path".to_string(),
        train_type: TrainType::LimitedExpress,
    };
    let (session, _req) = CoreEditSession::new(option).unwrap();

    // when
    let inspection = session.inspect();
    // then
    assert!(matches!(
        inspection,
        DraftInspection::TemplateTrainPath { .. }
    ));
}
