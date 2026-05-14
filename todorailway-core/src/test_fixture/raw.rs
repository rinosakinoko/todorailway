#![cfg(test)]

mod builders;

use chrono::{DateTime, Duration, Utc};
use todorailway_types::{TimelineElementId, TrainType};
use uuid::Uuid;

use crate::{
    models::{raw::RawSchedule, RawTrainPath},
    test_fixture::raw::builders::{
        RawBufferElementBuilder, RawScheduleBuilder, RawSegmentElementBuilder, RawTaskBuilder,
        RawTimelineElementVecGenerator, RawTrainPathBuilder,
    },
};

pub fn path_2elem_set(base_time: DateTime<Utc>) -> RawTrainPath {
    RawTrainPathBuilder::new()
        .timeline_elements(
            RawTimelineElementVecGenerator::new(base_time)
                .push_segment_builder_with_duration(25, RawSegmentElementBuilder::new())
                .push_buffer_builder_with_duration(5, RawBufferElementBuilder::new())
                .push_segment_builder_with_duration(25, RawSegmentElementBuilder::new())
                .push_buffer_builder_with_duration(5, RawBufferElementBuilder::new())
                .finish(),
        )
        .build()
}

pub fn path_25min_seg_5min_buf(base_time: DateTime<Utc>) -> RawTrainPath {
    RawTrainPathBuilder::new()
        .timeline_elements(
            RawTimelineElementVecGenerator::new(base_time)
                .push_segment_builder_with_duration(25, RawSegmentElementBuilder::new())
                .push_buffer_builder_with_duration(5, RawBufferElementBuilder::new())
                .finish(),
        )
        .build()
}

pub fn schedule_from_paths(paths: Vec<RawTrainPath>) -> RawSchedule {
    let mut builder = RawScheduleBuilder::new();

    for path in paths {
        builder = builder.push_train_path(path);
    }
    builder.build()
}

pub fn schedule_1path_2elem_set(base_time: DateTime<Utc>) -> RawSchedule {
    let path = RawTrainPathBuilder::new().timeline_elements(
        RawTimelineElementVecGenerator::new(base_time)
            .generate_element_vec_from_train_type(TrainType::LimitedExpress, 2)
            .finish(),
    );

    RawScheduleBuilder::new()
        .push_train_path_from_builder(path)
        .build()
}

pub fn schedule_1path_2elem_set_2tasks_each_seg(base_time: DateTime<Utc>) -> RawSchedule {
    let seg_1_id = TimelineElementId::new(Uuid::new_v4());
    let seg_2_id = TimelineElementId::new(Uuid::new_v4());
    let path = RawTrainPathBuilder::new().timeline_elements(
        RawTimelineElementVecGenerator::new(base_time)
            .push_segment_builder_with_duration(25, RawSegmentElementBuilder::new().id(seg_1_id))
            .push_buffer_builder_with_duration(5, RawBufferElementBuilder::new())
            .push_segment_builder_with_duration(25, RawSegmentElementBuilder::new().id(seg_2_id))
            .push_buffer_builder_with_duration(5, RawBufferElementBuilder::new())
            .finish(),
    );

    let tasks = vec![
        RawTaskBuilder::new().segment_id(seg_1_id),
        RawTaskBuilder::new().segment_id(seg_1_id),
        RawTaskBuilder::new().segment_id(seg_2_id),
        RawTaskBuilder::new().segment_id(seg_2_id),
    ];

    RawScheduleBuilder::new()
        .push_train_path_from_builder(path)
        .tasks_from_builder(tasks)
        .build()
}

pub fn schedule_2path_each_1elem_set(base_time: DateTime<Utc>) -> RawSchedule {
    let path_1 = RawTrainPathBuilder::new().timeline_elements(
        RawTimelineElementVecGenerator::new(base_time)
            .generate_element_vec_from_train_type(TrainType::LimitedExpress, 1)
            .finish(),
    );

    let path_2 = RawTrainPathBuilder::new().timeline_elements(
        RawTimelineElementVecGenerator::new(base_time + Duration::hours(5))
            .generate_element_vec_from_train_type(TrainType::LimitedExpress, 1)
            .finish(),
    );

    RawScheduleBuilder::new()
        .push_train_path_from_builder(path_1)
        .push_train_path_from_builder(path_2)
        .build()
}

pub fn schedule_2path_each_1elem_set_2tasks_each_seg(base_time: DateTime<Utc>) -> RawSchedule {
    let path_1_seg_id = TimelineElementId::new(Uuid::new_v4());
    let path_2_seg_id = TimelineElementId::new(Uuid::new_v4());

    let path_1 = RawTrainPathBuilder::new().timeline_elements(
        RawTimelineElementVecGenerator::new(base_time)
            .push_segment_builder_with_duration(
                25,
                RawSegmentElementBuilder::new().id(path_1_seg_id),
            )
            .push_buffer_builder_with_duration(5, RawBufferElementBuilder::new())
            .finish(),
    );

    let path_2 = RawTrainPathBuilder::new().timeline_elements(
        RawTimelineElementVecGenerator::new(base_time + Duration::hours(5))
            .push_segment_builder_with_duration(
                25,
                RawSegmentElementBuilder::new().id(path_2_seg_id),
            )
            .push_buffer_builder_with_duration(5, RawBufferElementBuilder::new())
            .finish(),
    );

    let tasks = vec![
        RawTaskBuilder::new().segment_id(path_1_seg_id),
        RawTaskBuilder::new().segment_id(path_1_seg_id),
        RawTaskBuilder::new().segment_id(path_2_seg_id),
        RawTaskBuilder::new().segment_id(path_2_seg_id),
    ];

    RawScheduleBuilder::new()
        .push_train_path_from_builder(path_1)
        .push_train_path_from_builder(path_2)
        .tasks_from_builder(tasks)
        .build()
}
