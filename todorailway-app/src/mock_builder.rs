use std::path;

use chrono::{DateTime, TimeZone, Utc};
use todorailway_core::models::{
    builders::{
        RawBufferElementBuilder, RawScheduleBuilder, RawSegmentElementBuilder,
        RawTimelineElementVecGenerator, RawTrainPathBuilder,
    },
    common::TrainType,
    raw::RawSchedule,
};

pub fn build_mock_schedule() -> RawSchedule {
    let path_1 = RawTrainPathBuilder::new()
        .name("朝特急")
        .train_type(TrainType::LimitedExpress)
        .timeline_elements(
            RawTimelineElementVecGenerator::new(utc_from(1, 8, 0, 0))
                .generate_element_vec_from_train_type(TrainType::LimitedExpress, 3)
                .finish(),
        );
    let path_2 = RawTrainPathBuilder::new()
        .name("昼快急")
        .train_type(TrainType::RapidExpress)
        .timeline_elements(
            RawTimelineElementVecGenerator::new(utc_from(1, 12, 0, 0))
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new().name("プログラミング"),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new().name("買い出し"),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new().name("イラスト"),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new().name("英語"),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .finish(),
        );
    RawScheduleBuilder::new()
        .name("テスト１スケジュール")
        .push_train_path_from_builder(path_1)
        .push_train_path_from_builder(path_2)
        .build()
}

fn utc_from(dd: u32, hh: u32, mm: u32, ss: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, dd, hh, mm, ss).unwrap()
}
