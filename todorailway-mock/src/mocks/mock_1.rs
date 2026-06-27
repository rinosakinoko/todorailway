use std::{str::FromStr, vec};

use chrono::{DateTime, Duration, Utc};
use todorailway_core::models::RawSchedule;
use todorailway_types::{ScheduleId, TimelineElementId, TrainPathId, TrainType};
use uuid::Uuid;

use crate::{
    builders::{
        RawBufferElementBuilder, RawScheduleBuilder, RawSegmentElementBuilder, RawTaskBuilder,
        RawTimelineElementVecGenerator, RawTrainPathBuilder,
    },
    uuids::pick_uuid,
};

pub fn mock_1() -> RawSchedule {
    let base_time = Utc::now();
    let path_1 = RawTrainPathBuilder::new()
        .name("朝特急")
        .id(TrainPathId::from_uuid(pick_uuid(0)))
        .train_type(TrainType::LimitedExpress)
        .timeline_elements(
            RawTimelineElementVecGenerator::new(utc_from_base(base_time, 0, 0, 0))
                .generate_element_vec_from_train_type(TrainType::LimitedExpress, 3)
                .finish(),
        );
    let uuids = [pick_uuid(49), pick_uuid(48), pick_uuid(47), pick_uuid(46)];
    let path_2 = RawTrainPathBuilder::new()
        .name("昼快急")
        .id(TrainPathId::from_uuid(pick_uuid(1)))
        .train_type(TrainType::RapidExpress)
        .timeline_elements(
            RawTimelineElementVecGenerator::new(utc_from_base(base_time, 6, 0, 0))
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new()
                        .name("プログラミング")
                        .id(TimelineElementId::from_uuid(uuids[0])),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new()
                        .name("買い出し")
                        .id(TimelineElementId::from_uuid(uuids[1])),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new()
                        .name("イラスト")
                        .id(TimelineElementId::from_uuid(uuids[2])),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    50,
                    RawSegmentElementBuilder::new()
                        .name("英語")
                        .id(TimelineElementId::from_uuid(uuids[3])),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .finish(),
        );

    let tasks = vec![
        RawTaskBuilder::new()
            .title("パソコンの電源を入れる")
            .segment_id(TimelineElementId::from_uuid(uuids[0])),
        RawTaskBuilder::new()
            .title("code .")
            .segment_id(TimelineElementId::from_uuid(uuids[0])),
        RawTaskBuilder::new()
            .title("バグ修正")
            .segment_id(TimelineElementId::from_uuid(uuids[0])),
        RawTaskBuilder::new()
            .title("トイレットペーパー")
            .segment_id(TimelineElementId::from_uuid(uuids[1])),
        RawTaskBuilder::new()
            .title("カレーの具")
            .segment_id(TimelineElementId::from_uuid(uuids[1])),
        RawTaskBuilder::new()
            .title("シャドウイング")
            .segment_id(TimelineElementId::from_uuid(uuids[3])),
        RawTaskBuilder::new().title("ゴリラ"),
    ];

    let path_3 = RawTrainPathBuilder::new()
        .name("ぼくがかんがえたさいきょうの準急")
        .id(TrainPathId::from_uuid(pick_uuid(2)))
        .train_type(TrainType::SemiExpress)
        .timeline_elements(
            RawTimelineElementVecGenerator::new(utc_from_base(base_time, 12, 0, 0))
                .push_segment_builder_with_duration(
                    5,
                    RawSegmentElementBuilder::new().name("プログラミング"),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    5,
                    RawSegmentElementBuilder::new().name("買い出し"),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .finish(),
        );
    let path_4 = RawTrainPathBuilder::new()
        .name("夜の急行")
        .train_type(TrainType::Express)
        .id(TrainPathId::from_uuid(pick_uuid(3)))
        .timeline_elements(
            RawTimelineElementVecGenerator::new(utc_from_base(base_time, 12, 30, 0))
                .push_segment_builder_with_duration(
                    5,
                    RawSegmentElementBuilder::new().name("プログラミング"),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    5,
                    RawSegmentElementBuilder::new().name("買い出し"),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .finish(),
        );
    let path_5 = RawTrainPathBuilder::new()
        .name("終電は普通")
        .id(TrainPathId::from_uuid(pick_uuid(4)))
        .train_type(TrainType::Local)
        .timeline_elements(
            RawTimelineElementVecGenerator::new(utc_from_base(base_time, 13, 0, 0))
                .push_segment_builder_with_duration(
                    5,
                    RawSegmentElementBuilder::new().name("プログラミング"),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    5,
                    RawSegmentElementBuilder::new().name("買い出し"),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .finish(),
        );
    let path_6 = RawTrainPathBuilder::new()
        .name("追い打ちの臨時")
        .id(TrainPathId::from_uuid(pick_uuid(5)))
        .train_type(TrainType::Extra)
        .timeline_elements(
            RawTimelineElementVecGenerator::new(utc_from_base(base_time, 13, 30, 0))
                .push_segment_builder_with_duration(
                    5,
                    RawSegmentElementBuilder::new()
                        .name("プログラミング")
                        .id(TimelineElementId::from_uuid(uuids[0])),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(
                    5,
                    RawSegmentElementBuilder::new()
                        .name("買い出し")
                        .id(TimelineElementId::from_uuid(uuids[1])),
                )
                .push_buffer_builder_with_duration(10, RawBufferElementBuilder::new())
                .finish(),
        );

    RawScheduleBuilder::new()
        .name("テスト１スケジュール")
        .id(ScheduleId::from_uuid(
            Uuid::from_str("e466230f-428e-4305-b370-9f5314af95fb").unwrap(),
        ))
        .push_train_path_from_builder(path_1)
        .push_train_path_from_builder(path_2)
        .push_train_path_from_builder(path_3)
        .push_train_path_from_builder(path_4)
        .push_train_path_from_builder(path_5)
        .push_train_path_from_builder(path_6)
        .tasks_from_builder(tasks)
        .build()
}

fn utc_from_base(base: DateTime<Utc>, hh: i64, mm: i64, ss: i64) -> DateTime<Utc> {
    base + Duration::hours(hh) + Duration::minutes(mm) + Duration::seconds(ss)
}
