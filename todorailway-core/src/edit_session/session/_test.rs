use chrono::{DateTime, TimeZone, Utc};

use super::*;

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

#[test]
fn session_with_schedule_inspection() {
    // given
    let option = EditSessionInitOption::NewSchedule(base_time());
    let session = CoreEditSession::new(option).unwrap();

    // when
    let inspection = session.inspect();
    // then
    assert!(matches!(inspection.draft, DraftDetails::Schedule { .. }));
}

#[test]
fn session_with_template_schedule_inspection() {
    // given
    let option = EditSessionInitOption::NewTemplateSchedule;
    let session = CoreEditSession::new(option).unwrap();

    // when
    let inspection = session.inspect();
    // then
    assert!(matches!(
        inspection.draft,
        DraftDetails::TemplateSchedule { .. }
    ));
}

#[test]
fn session_with_template_train_path_inspection() {
    // given
    let option = EditSessionInitOption::NewTemplateTrainPath;
    let session = CoreEditSession::new(option).unwrap();

    // when
    let inspection = session.inspect();
    // then
    assert!(matches!(
        inspection.draft,
        DraftDetails::TemplateTrainPath { .. }
    ));
}
