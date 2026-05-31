use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use todorailway_io::{ActualData, IoError, TimeRange};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId};

use crate::engine::store::db_models::{try_string_into_uuid, try_timestamp_millis_into_datetime};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DbActualTimelineElementColumns {
    pub timeline_element_id: String,
    pub start_time: i64,
    pub end_time: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DbActualTaskColumns {
    pub task_id: String,
    pub completed_at: i64,
}

pub(crate) fn try_db_actual_data_into_io(
    schedule_key: ScheduleKey,
    timeline_elements: Vec<DbActualTimelineElementColumns>,
    tasks: Vec<DbActualTaskColumns>,
) -> Result<ActualData, IoError> {
    let mut elem_map = HashMap::new();
    for elem in timeline_elements.into_iter() {
        let elem_id = TimelineElementId::new(try_string_into_uuid(
            "actual_data.timeline_element_id",
            elem.timeline_element_id,
        )?);
        if elem_map.contains_key(&elem_id) {
            return Err(IoError::BrokenDataDetected {
                details: format!(
                    "Duplicate timeline_element_id found in actual_timeline_element: {}",
                    elem_id
                ),
                source: None,
            });
        }
        elem_map.insert(
            elem_id,
            TimeRange {
                start: try_timestamp_millis_into_datetime(
                    "actual_data.start_time",
                    elem.start_time,
                )?,
                end: try_timestamp_millis_into_datetime("actual_data.end_time", elem.end_time)?,
            },
        );
    }

    let mut task_map = HashMap::new();
    for task in tasks.into_iter() {
        let task_id = TaskId::new(try_string_into_uuid("actual_data.task_id", task.task_id)?);
        if task_map.contains_key(&task_id) {
            return Err(IoError::BrokenDataDetected {
                details: format!("Duplicate task_id found in actual_task: {}", task_id),
                source: None,
            });
        }
        task_map.insert(
            task_id,
            try_timestamp_millis_into_datetime("actual_data.completed_at", task.completed_at)?,
        );
    }

    Ok(ActualData {
        schedule_key,
        timeline_elements: elem_map,
        tasks_completed_at: task_map,
    })
}
