pub mod builders;
pub mod common;
pub mod dispatcher;
pub mod editing;
pub mod raw;
pub mod validated;

#[cfg(test)]
mod test {
    use chrono::{TimeZone, Utc};

    use crate::{
        error::ScheduleError,
        logic::validator::validate_schedule_from_raw,
        models::{
            dispatcher::TrainDispatcher,
            raw::RawSchedule,
            validated::{ValidatedTimelineElement, ValidatedTrainPath},
        },
    };

    const RAW_JSON_1S: &str = include_str!("mocks/mock_schedule_1.json");

    fn find_path_and_elem_from_now(
        dispatcher: &TrainDispatcher,
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        min: u32,
        sec: u32,
    ) -> Result<(&ValidatedTrainPath, &ValidatedTimelineElement), ScheduleError> {
        let now = Utc
            .with_ymd_and_hms(year, month, day, hour, min, sec)
            .unwrap();
        let path = dispatcher
            .schedule()
            .find_train_path_from_now(now)
            .ok_or(ScheduleError::NoTrainPathPlannedForNow)?;
        let elem = path.find_timeline_element_from_now(now).unwrap();
        Ok((path, elem))
    }

    #[test]
    fn data_initialize() {
        let raw = RawSchedule::from_json(RAW_JSON_1S).expect("JSONどないなってんねん");
        let validated = validate_schedule_from_raw(raw).expect("バリデーション失敗！");
        let dispatcher = TrainDispatcher::from(&validated);

        let active_path_name = "朝特急";
        let active_element_name = "イラスト";

        assert_eq!(
            find_path_and_elem_from_now(&dispatcher, 2026, 2, 4, 9, 40, 0)
                .unwrap()
                .0
                .name(),
            active_path_name
        );

        assert_eq!(
            find_path_and_elem_from_now(&dispatcher, 2026, 2, 4, 10, 4, 59)
                .unwrap()
                .1
                .name()
                .unwrap(),
            active_element_name
        );

        matches!(
            find_path_and_elem_from_now(&dispatcher, 2026, 2, 4, 10, 5, 0),
            Err(ScheduleError::NoTrainPathPlannedForNow)
        );
    }
}
