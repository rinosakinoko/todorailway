use crate::{
    EngineError,
    adapter::helper::{try_string_into_uuid, try_timestamp_millis_into_datetime},
};

use todorailway_contracts::{
    ExecutionState as ContExecState, ScheduleExecutionEvent as ContExecEvent,
    ScheduleExecutionEventType as ContExecEventType, ScheduleExecutionView as ContExecView,
};
use todorailway_io::{
    ExecutionState as IoExecState, ScheduleExecutionRestoreMetaData as IoExecMeta,
};

pub(crate) fn try_execution_meta_io_into_contracts(
    io: IoExecMeta,
) -> Result<ContExecView, EngineError> {
    Ok(ContExecView {
        execution_id: try_string_into_uuid(io.execution_id, "execution_id")?,
        schedule_id: try_string_into_uuid(io.schedule_id, "schedule_id")?,
        schedule_version: io.schedule_version,
        state: match io.state {
            IoExecState::Running => ContExecState::Running,
            IoExecState::Paused => ContExecState::Paused,
            IoExecState::Cancelled => ContExecState::Cancelled,
            IoExecState::Completed => ContExecState::Completed,
        },
        started_unix_ms: try_timestamp_millis_into_datetime(io.started_at_unix_ms, "started_at")?
            .into(),
        finished_unix_ms: match io.finished_at_unix_ms {
            Some(timestamp) => {
                Some(try_timestamp_millis_into_datetime(timestamp, "finished_at")?.into())
            }
            None => None,
        },
    })
}

pub(crate) fn try_event_vec_io_into_contracts(
    io: Vec<todorailway_io::ExecutionEvent>,
) -> Result<Vec<ContExecEvent>, EngineError> {
    let mut events = Vec::new();
    for io_event in io {
        events.push(try_event_io_into_contracts(io_event)?);
    }
    Ok(events)
}

fn try_event_io_into_contracts(
    io: todorailway_io::ExecutionEvent,
) -> Result<ContExecEvent, EngineError> {
    Ok(ContExecEvent {
        event_id: try_string_into_uuid(io.event_id, "event_id")?,
        occurred_unix_ms: try_timestamp_millis_into_datetime(
            io.occurred_at_unix_ms,
            "occurred_at",
        )?
        .into(),
        event_type: match io.event_type {
            todorailway_io::ExecutionEventType::SegmentStart {
                train_path_id,
                timeline_element_id,
            } => ContExecEventType::SegmentStart {
                train_path_id: try_string_into_uuid(train_path_id, "train_path_id")?,
                timeline_element_id: try_string_into_uuid(
                    timeline_element_id,
                    "timeline_element_id",
                )?,
            },
            todorailway_io::ExecutionEventType::BufferStart {
                train_path_id,
                timeline_element_id,
            } => ContExecEventType::BufferStart {
                train_path_id: try_string_into_uuid(train_path_id, "train_path_id")?,
                timeline_element_id: try_string_into_uuid(
                    timeline_element_id,
                    "timeline_element_id",
                )?,
            },
            todorailway_io::ExecutionEventType::TimelineElementComplete {
                train_path_id,
                timeline_element_id,
            } => ContExecEventType::TimelineElementComplete {
                train_path_id: try_string_into_uuid(train_path_id, "train_path_id")?,
                timeline_element_id: try_string_into_uuid(
                    timeline_element_id,
                    "timeline_element_id",
                )?,
            },
            todorailway_io::ExecutionEventType::TaskComplete {
                train_path_id,
                timeline_element_id,
                task_id,
            } => ContExecEventType::TaskComplete {
                train_path_id: try_string_into_uuid(train_path_id, "train_path_id")?,
                timeline_element_id: try_string_into_uuid(
                    timeline_element_id,
                    "timeline_element_id",
                )?,
                task_id: try_string_into_uuid(task_id, "task_id")?,
            },
            todorailway_io::ExecutionEventType::Pause => ContExecEventType::Pause,
            todorailway_io::ExecutionEventType::Resume => ContExecEventType::Resume,
            todorailway_io::ExecutionEventType::Cancel => ContExecEventType::Cancel,
            todorailway_io::ExecutionEventType::Finish => ContExecEventType::Finish,
        },
    })
}
