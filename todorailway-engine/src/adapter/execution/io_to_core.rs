use crate::{
    EngineError,
    adapter::helper::{try_string_into_uuid, try_timestamp_millis_into_datetime},
};

use todorailway_core::dispatch_session::{
    ExecutionEvent as CoreEvent, ExecutionEventType as CoreEventType,
    ExecutionState as CoreExecState, ScheduleExecution as CoreExec,
};

use todorailway_io::{
    ExecutionEvent as IoEvent, ExecutionEventType as IoEventType, ExecutionState as IoExecState,
    ScheduleExecutionRestoreMetaData as IoExecMeta,
};
use todorailway_types::{
    ExecutionEventId, ScheduleExecutionId, ScheduleId, ScheduleKey, ScheduleVersionId, TaskId,
    TimelineElementId, TrainPathId,
};

pub(crate) fn try_io_execution_into_core(
    io: IoExecMeta,
    io_events: Vec<IoEvent>,
) -> Result<CoreExec, EngineError> {
    let exec_id = ScheduleExecutionId::from_uuid(try_string_into_uuid(
        io.execution_id.clone(),
        "execution_id",
    )?);
    let schedule_key = {
        let schedule_id = try_string_into_uuid(io.schedule_id.clone(), "schedule_id")?;
        let schedule_version = io.schedule_version;
        ScheduleKey::from_id_and_version(
            ScheduleId::from_uuid(schedule_id),
            ScheduleVersionId::from_value(schedule_version),
        )
    };
    let state = match io.state {
        IoExecState::Running => CoreExecState::Running,
        IoExecState::Paused => CoreExecState::Paused,
        IoExecState::Cancelled => CoreExecState::Cancelled,
        IoExecState::Completed => CoreExecState::Completed,
    };

    let events = io_events
        .into_iter()
        .map(try_io_event_into_core)
        .collect::<Result<Vec<_>, _>>()?;

    let started_at = try_timestamp_millis_into_datetime(io.started_at_unix_ms, "started_at")?;

    let finished_at = match io.finished_at_unix_ms {
        Some(timestamp) => Some(try_timestamp_millis_into_datetime(
            timestamp,
            "finished_at",
        )?),
        None => None,
    };

    CoreExec::restore(
        exec_id,
        schedule_key,
        state,
        events,
        started_at,
        finished_at,
    )
    .map_err(|e| e)
}

fn try_io_event_into_core(io: IoEvent) -> Result<CoreEvent, EngineError> {
    let event_id =
        ExecutionEventId::from_uuid(try_string_into_uuid(io.event_id.clone(), "event_id")?);
    let occurred_at = try_timestamp_millis_into_datetime(io.occurred_at_unix_ms, "occurred_at")?;
    let event_type = match io.event_type {
        IoEventType::SegmentStart {
            train_path_id,
            timeline_element_id,
        } => {
            let train_path_id =
                TrainPathId::from_uuid(try_string_into_uuid(train_path_id, "train_path_id")?);
            let timeline_element_id = TimelineElementId::from_uuid(try_string_into_uuid(
                timeline_element_id,
                "timeline_element_id",
            )?);
            CoreEventType::SegmentStart {
                train_path_id,
                timeline_element_id,
            }
        }
        IoEventType::BufferStart {
            train_path_id,
            timeline_element_id,
        } => {
            let train_path_id =
                TrainPathId::from_uuid(try_string_into_uuid(train_path_id, "train_path_id")?);
            let timeline_element_id = TimelineElementId::from_uuid(try_string_into_uuid(
                timeline_element_id,
                "timeline_element_id",
            )?);
            CoreEventType::BufferStart {
                train_path_id,
                timeline_element_id,
            }
        }
        IoEventType::TimelineElementComplete {
            train_path_id,
            timeline_element_id,
        } => {
            let train_path_id =
                TrainPathId::from_uuid(try_string_into_uuid(train_path_id, "train_path_id")?);
            let timeline_element_id = TimelineElementId::from_uuid(try_string_into_uuid(
                timeline_element_id,
                "timeline_element_id",
            )?);
            CoreEventType::TimelineElementComplete {
                train_path_id,
                timeline_element_id,
            }
        }
        IoEventType::TaskComplete {
            train_path_id,
            timeline_element_id,
            task_id,
        } => {
            let train_path_id =
                TrainPathId::from_uuid(try_string_into_uuid(train_path_id, "train_path_id")?);
            let timeline_element_id = TimelineElementId::from_uuid(try_string_into_uuid(
                timeline_element_id,
                "timeline_element_id",
            )?);
            let task_id = TaskId::from_uuid(try_string_into_uuid(task_id, "task_id")?);

            CoreEventType::TaskComplete {
                train_path_id,
                timeline_element_id,
                task_id,
            }
        }
        IoEventType::Pause => CoreEventType::Pause {},
        IoEventType::Cancel => CoreEventType::Cancel {},
        IoEventType::Resume => CoreEventType::Resume {},
        IoEventType::Finish => CoreEventType::Finish {},
    };
    Ok(CoreEvent::restore(event_id, occurred_at, event_type))
}
