pub mod common;
pub mod dispatcher;
pub mod editing;
pub mod raw;
pub mod validated;

#[cfg(test)]
mod test {
    use chrono::{TimeZone, Utc};

    use crate::{
        logic::validator::validate_schedule_from_raw,
        models::{dispatcher::TrainDispatcher, raw::RawSchedule},
    };

    use super::*;
    const RAW_JSON_1S: &str = include_str!("mocks/mock_schedule_1.json");

    #[test]
    fn data_initialize() {
        let raw = RawSchedule::from_json(RAW_JSON_1S).expect("JSONどないなってんねん");
        let validated = validate_schedule_from_raw(raw).expect("バリデーション失敗！");
        let dispatcher = TrainDispatcher::from(&validated);

        let active_path_name = "朝特急";
        let active_element_name = "イラスト";

        assert_eq!(
            dispatcher
                .find_active_train_path(Utc.with_ymd_and_hms(2026, 2, 4, 9, 40, 0).unwrap())
                .unwrap()
                .name(),
            active_path_name
        );

        assert_eq!(
            dispatcher
                .find_active_timeline_element(Utc.with_ymd_and_hms(2026, 2, 4, 10, 4, 59).unwrap())
                .unwrap()
                .name()
                .unwrap(),
            active_element_name
        );

        assert!(dispatcher
            .find_active_timeline_element(Utc.with_ymd_and_hms(2026, 2, 4, 10, 5, 0).unwrap())
            .is_none());
    }
}
