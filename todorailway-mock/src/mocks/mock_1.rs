use std::str::FromStr;

use chrono::{DateTime, TimeZone, Utc};
use todorailway_contracts::RawSchedule;
use todorailway_types::TrainType;
use uuid::Uuid;

use crate::builders::{
    RawBufferElementBuilder, RawScheduleBuilder, RawSegmentElementBuilder,
    RawTimelineElementVecGenerator, RawTrainPathBuilder,
};

pub fn mock_1() -> RawSchedule {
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
            RawTimelineElementVecGenerator::new(utc_from(1, 13, 0, 0))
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
        .id(Uuid::from_str("e466230f-428e-4305-b370-9f5314af95fb").unwrap())
        .push_train_path_from_builder(path_1)
        .push_train_path_from_builder(path_2)
        .build()
}

fn utc_from(dd: u32, hh: u32, mm: u32, ss: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, dd, hh, mm, ss).unwrap()
}
