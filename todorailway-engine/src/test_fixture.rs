use chrono::{DateTime, TimeDelta, Utc};
use todorailway_core::models::{
    ScheduleMapping, TaskMapping, TimelineElementMapping, TrainPathMapping,
};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId, TrainType};

pub fn schedule_2path_each_1elem_set_2tasks_each_seg(base_time: DateTime<Utc>) -> ScheduleMapping {
    let elem_ids = [TimelineElementId::new_v4(), TimelineElementId::new_v4()];

    let train_paths = vec![
        train_path(base_time, &[elem_ids[0]]),
        train_path(base_time + TimeDelta::minutes(30), &[elem_ids[1]]),
    ];

    let tasks = vec![
        task(elem_ids[0]),
        task(elem_ids[0]),
        task(elem_ids[1]),
        task(elem_ids[1]),
    ];

    ScheduleMapping {
        key: ScheduleKey::default(),
        name: "Test Schedule".into(),
        note: None,
        is_archived: false,
        start_time: base_time,
        train_paths,
        tasks,
        cached_duration: TimeDelta::hours(1),
    }
}
pub fn schedule_1path_2elem_set_2tasks_each_seg(base_time: DateTime<Utc>) -> ScheduleMapping {
    let elem_ids = [TimelineElementId::new_v4(), TimelineElementId::new_v4()];

    let train_paths = vec![train_path(base_time, &elem_ids)];

    let tasks = vec![
        task(elem_ids[0]),
        task(elem_ids[0]),
        task(elem_ids[1]),
        task(elem_ids[1]),
    ];

    ScheduleMapping {
        key: ScheduleKey::default(),
        name: "Test Schedule".into(),
        note: None,
        is_archived: false,
        start_time: base_time,
        train_paths,
        tasks,
        cached_duration: TimeDelta::hours(1),
    }
}

fn train_path(start_time: DateTime<Utc>, elems: &[TimelineElementId]) -> TrainPathMapping {
    let timeline_elements: Vec<_> = elems
        .iter()
        .enumerate()
        .map(|(i, id)| TimelineElementMapping {
            id: *id,
            name: format!("Test Element {}", i),
            note: None,
            segment: TimeDelta::minutes(25),
            buffer: TimeDelta::minutes(5),
        })
        .collect();

    let cached_duration = timeline_elements
        .iter()
        .map(|elem| elem.segment + elem.buffer)
        .fold(TimeDelta::zero(), |acc, dur| acc + dur);

    TrainPathMapping {
        id: TrainPathId::new_v4(),
        name: "Test Path".into(),
        train_type: TrainType::RapidExpress,
        timeline_elements,
        interval_from_previous: None,
        cached_duration,
        cached_start_time: start_time,
    }
}

fn task(elem_id: TimelineElementId) -> TaskMapping {
    TaskMapping {
        id: TaskId::new_v4(),
        title: "Test Task".into(),
        note: None,
        element_id: Some(elem_id),
    }
}
