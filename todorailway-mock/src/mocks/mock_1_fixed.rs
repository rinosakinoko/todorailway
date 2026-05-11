use todorailway_core::models::raw::RawSchedule;

pub fn mock_1_fixed() -> RawSchedule {
    serde_json::from_str(include_str!("../json/mock_1.json")).unwrap()
}
