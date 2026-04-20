use std::{str::FromStr, vec};

use chrono::{DateTime, TimeZone, Utc};
use todorailway_contracts::RawSchedule;
use todorailway_types::TrainType;
use uuid::Uuid;

use crate::builders::{
    RawBufferElementBuilder, RawScheduleBuilder, RawSegmentElementBuilder, RawTaskBuilder,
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
    let uuids = [
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    ];
    let path_2 = RawTrainPathBuilder::new()
        .name("昼快急")
        .train_type(TrainType::RapidExpress)
        .timeline_elements(
            RawTimelineElementVecGenerator::new(utc_from(1, 13, 0, 0))
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new()
                        .name("プログラミング")
                        .id(uuids[0]),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new()
                        .name("買い出し")
                        .id(uuids[1]),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new()
                        .name("イラスト")
                        .id(uuids[2]),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new().name("英語").id(uuids[3]),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .finish(),
        );

    let tasks = vec![
        RawTaskBuilder::new()
            .title("パソコンの電源を入れる")
            .segment_id(uuids[0]),
        RawTaskBuilder::new().title("code .").segment_id(uuids[0]),
        RawTaskBuilder::new().title("バグ修正").segment_id(uuids[0]),
        RawTaskBuilder::new()
            .title("トイレットペーパー")
            .segment_id(uuids[1]),
        RawTaskBuilder::new()
            .title("カレーの具")
            .segment_id(uuids[1]),
        RawTaskBuilder::new()
            .title("シャドウイング")
            .segment_id(uuids[3]),
        RawTaskBuilder::new().title("ゴリラ"),
    ];

    RawScheduleBuilder::new()
        .name("テスト１スケジュール")
        .id(Uuid::from_str("e466230f-428e-4305-b370-9f5314af95fb").unwrap())
        .push_train_path_from_builder(path_1)
        .push_train_path_from_builder(path_2)
        .tasks_from_builder(tasks)
        .build()
}

fn utc_from(dd: u32, hh: u32, mm: u32, ss: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, dd, hh, mm, ss).unwrap()
}
