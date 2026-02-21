use chrono::{DateTime, TimeZone, Utc};
use todorailway_core::{
    error::{CoreError, ScheduleError},
    models::{
        builders::{
            RawBufferElementBuilder, RawScheduleBuilder, RawSegmentElementBuilder,
            RawTrainPathBuilder,
        },
        common::TrainType,
        raw::RawSchedule,
    },
};
use uuid::Uuid;

/// とりあえずモックデータぶち込んどきます
#[tauri::command]
pub async fn fetch_schedule_for_today(now: DateTime<Utc>) -> Result<RawSchedule, CoreError> {
    Ok(create_mock_data())
    // Err(CoreError::ScheduleError(ScheduleError::TrainPathNotFound {
    //     path_id: Uuid::new_v4(),
    // }))
}

fn create_mock_data() -> RawSchedule {
    let schedule = RawScheduleBuilder::new()
        .name("テストスケジュール")
        .note("朝のスマホに気をつけよう");

    let path_1 = RawTrainPathBuilder::new()
        .name("朝快急")
        .train_type(TrainType::LimitedExpress)
        .push_segment_element_from_builder(
            RawSegmentElementBuilder::new()
                .name("プログラミング")
                .planned_start_time(utc_from(1, 8, 10, 0))
                .planned_end_time(utc_from(1, 9, 0, 0)),
        )
        .push_buffer_element_from_builder(
            RawBufferElementBuilder::new()
                .planned_start_time(utc_from(1, 9, 0, 0))
                .planned_end_time(utc_from(1, 9, 10, 0)),
        )
        .push_segment_element_from_builder(
            RawSegmentElementBuilder::new()
                .name("英語")
                .planned_start_time(utc_from(1, 9, 10, 0))
                .planned_end_time(utc_from(1, 10, 0, 0)),
        )
        .push_buffer_element_from_builder(
            RawBufferElementBuilder::new()
                .planned_start_time(utc_from(1, 10, 0, 0))
                .planned_end_time(utc_from(1, 10, 10, 0)),
        );

    let path_2 = RawTrainPathBuilder::new()
        .name("午前特急")
        .train_type(TrainType::LimitedExpress)
        .push_segment_element_from_builder(
            RawSegmentElementBuilder::new()
                .name("買い物")
                .planned_start_time(utc_from(1, 10, 30, 0))
                .planned_end_time(utc_from(1, 11, 45, 0)),
        )
        .push_buffer_element_from_builder(
            RawBufferElementBuilder::new()
                .planned_start_time(utc_from(1, 11, 45, 0))
                .planned_end_time(utc_from(1, 12, 0, 0)),
        )
        .push_segment_element_from_builder(
            RawSegmentElementBuilder::new()
                .name("自炊")
                .planned_start_time(utc_from(1, 12, 0, 0))
                .planned_end_time(utc_from(1, 13, 15, 0)),
        )
        .push_buffer_element_from_builder(
            RawBufferElementBuilder::new()
                .planned_start_time(utc_from(1, 13, 15, 0))
                .planned_end_time(utc_from(1, 13, 30, 0)),
        );

    schedule
        .push_train_path_from_builder(path_1)
        .push_train_path_from_builder(path_2)
        .build()
}

fn utc_from(dd: u32, hh: u32, mm: u32, ss: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, dd, hh, mm, ss).unwrap()
}
