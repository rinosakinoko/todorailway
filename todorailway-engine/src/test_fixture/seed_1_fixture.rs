use chrono::{DateTime, Duration, Utc};
use todorailway_core::{
    models::{RawTask, RawTrainPath},
    test_fixture::raw::builders::{
        RawBufferElementBuilder, RawScheduleBuilder, RawSegmentElementBuilder, RawTaskBuilder,
        RawTrainPathBuilder,
    },
};
use todorailway_io::IoSchedule;
use todorailway_types::{TimelineElementId, TrainType};
use uuid::Uuid;

use crate::adapter::core_to_io::try_raw_schedule_into_io;

pub fn seed_1_fixture(base_time: DateTime<Utc>) -> IoSchedule {
    let mut time = TimeCalculator::new(base_time);
    let (train_path_1, tasks_1) = train_path_60min(&mut time);
    let (train_path_2, tasks_2) = train_path_120min(&mut time);
    let mut tasks = Vec::new();
    tasks.extend(tasks_1);
    tasks.extend(tasks_2);

    let schedule = RawScheduleBuilder::new()
        .name("seed1 スケジュール")
        .push_train_path(train_path_1)
        .push_train_path(train_path_2)
        .tasks(tasks)
        .build();

    try_raw_schedule_into_io(schedule).unwrap()
}

fn train_path_60min(time: &mut TimeCalculator) -> (RawTrainPath, Vec<RawTask>) {
    let (seg_1_id, seg_2_id) = (
        TimelineElementId::new(Uuid::new_v4()),
        TimelineElementId::new(Uuid::new_v4()),
    );
    let seg_1 = RawSegmentElementBuilder::new()
        .name("英会話")
        .id(seg_1_id)
        .start_time(time.get_time())
        .end_time(time.add_minutes(25))
        .build();
    let buf_1 = RawBufferElementBuilder::new()
        .name("休憩")
        .start_time(time.get_time())
        .end_time(time.add_minutes(5))
        .build();
    let seg_2 = RawSegmentElementBuilder::new()
        .name("筋トレ")
        .id(seg_2_id)
        .start_time(time.get_time())
        .end_time(time.add_minutes(25))
        .build();
    let buf_2 = RawBufferElementBuilder::new()
        .name("休憩")
        .start_time(time.get_time())
        .end_time(time.add_minutes(5))
        .build();

    let timeline_elements = vec![seg_1, buf_1, seg_2, buf_2];

    let tasks = vec![
        // 1つ目のセグメントに紐づくタスク
        RawTaskBuilder::new()
            .title("英会話のタスク1")
            .segment_id(seg_1_id)
            .build(),
        RawTaskBuilder::new()
            .title("英会話のタスク2")
            .segment_id(seg_1_id)
            .build(),
        // 2つ目のセグメントに紐づくタスク
        RawTaskBuilder::new()
            .title("筋トレのタスク1")
            .segment_id(seg_2_id)
            .build(),
        RawTaskBuilder::new()
            .title("筋トレのタスク2")
            .segment_id(seg_2_id)
            .build(),
    ];

    let train_path = RawTrainPathBuilder::new()
        .name("朝活")
        .train_type(TrainType::Express)
        .timeline_elements(timeline_elements)
        .build();

    (train_path, tasks)
}

fn train_path_120min(time: &mut TimeCalculator) -> (RawTrainPath, Vec<RawTask>) {
    let (seg_1_id, seg_2_id) = (
        TimelineElementId::new(Uuid::new_v4()),
        TimelineElementId::new(Uuid::new_v4()),
    );
    let seg_1 = RawSegmentElementBuilder::new()
        .name("読書")
        .id(seg_1_id)
        .start_time(time.get_time())
        .end_time(time.add_minutes(50))
        .build();
    let buf_1 = RawBufferElementBuilder::new()
        .name("休憩")
        .start_time(time.get_time())
        .end_time(time.add_minutes(10))
        .build();
    let seg_2 = RawSegmentElementBuilder::new()
        .name("プログラミング")
        .id(seg_2_id)
        .start_time(time.get_time())
        .end_time(time.add_minutes(50))
        .build();
    let buf_2 = RawBufferElementBuilder::new()
        .name("休憩")
        .start_time(time.get_time())
        .end_time(time.add_minutes(10))
        .build();

    let timeline_elements = vec![seg_1, buf_1, seg_2, buf_2];

    let tasks = vec![
        // 1つ目のセグメントに紐づくタスク
        RawTaskBuilder::new()
            .title("読書のタスク1")
            .segment_id(seg_1_id)
            .build(),
        RawTaskBuilder::new()
            .title("読書のタスク2")
            .segment_id(seg_1_id)
            .build(),
        // 2つ目のセグメントに紐づくタスク
        RawTaskBuilder::new()
            .title("プログラミングのタスク1")
            .segment_id(seg_2_id)
            .build(),
        RawTaskBuilder::new()
            .title("プログラミングのタスク2")
            .segment_id(seg_2_id)
            .build(),
    ];

    let train_path = RawTrainPathBuilder::new()
        .name("メインワーク")
        .train_type(TrainType::RapidExpress)
        .timeline_elements(timeline_elements)
        .build();

    (train_path, tasks)
}

struct TimeCalculator {
    base_time: DateTime<Utc>,
}

impl TimeCalculator {
    fn new(base_time: DateTime<Utc>) -> Self {
        Self { base_time }
    }
    fn get_time(&self) -> DateTime<Utc> {
        self.base_time
    }
    fn add_minutes(&mut self, minutes: i64) -> DateTime<Utc> {
        let new_time = self.base_time + Duration::minutes(minutes);
        self.base_time = new_time;
        new_time
    }
}
