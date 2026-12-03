use todorailway_core::dispatch_session::{
    ExecutionEvent as CoreEvent, ExecutionEventType as CoreEventType,
    ExecutionState as CoreExecState, ScheduleExecution as CoreExec,
};

use todorailway_io::{
    DispatchPersistOp, ExecutionEvent as IoEvent, ExecutionEventType as IoEventType,
    ExecutionState as IoExecState, ScheduleExecutionPersistMetaData as IoExecMeta,
};

pub(crate) fn persist_execution_full(core: CoreExec) -> (IoExecMeta, Vec<IoEvent>) {
    let exec_id = core.id().to_string();
    let schedule_key = core.schedule_key();
    let state = match core.state() {
        CoreExecState::Running => IoExecState::Running,
        CoreExecState::Paused => IoExecState::Paused,
        CoreExecState::Cancelled => IoExecState::Cancelled,
        CoreExecState::Completed => IoExecState::Completed,
    };

    let events = core
        .events()
        .cloned()
        .map(execution_event_core_to_io)
        .collect::<Vec<_>>();

    let started_at_unix_ms = core.started_at().timestamp_millis();

    let finished_at_unix_ms =
        if core.state() == CoreExecState::Completed || core.state() == CoreExecState::Cancelled {
            events.last().map(|e| e.occurred_at_unix_ms)
        } else {
            None
        };
    (
        IoExecMeta {
            execution_id: exec_id,
            schedule_id: schedule_key.id().to_string(),
            schedule_version: schedule_key.version_value(),
            state,
            started_at_unix_ms,
            finished_at_unix_ms,
            operation: DispatchPersistOp::OverwriteAllEvents,
        },
        events,
    )
}

pub(crate) fn persist_execution_delta(
    core: Vec<CoreEvent>,
    exec: &CoreExec,
) -> (IoExecMeta, Vec<IoEvent>) {
    let state = match exec.state() {
        CoreExecState::Running => IoExecState::Running,
        CoreExecState::Paused => IoExecState::Paused,
        CoreExecState::Cancelled => IoExecState::Cancelled,
        CoreExecState::Completed => IoExecState::Completed,
    };

    let events = core
        .into_iter()
        .map(execution_event_core_to_io)
        .collect::<Vec<_>>();

    let execution_id = exec.id();
    let schedule_key = exec.schedule_key();
    let started_at_unix_ms = exec.started_at().timestamp_millis();

    let finished_at_unix_ms =
        if exec.state() == CoreExecState::Completed || exec.state() == CoreExecState::Cancelled {
            events.last().map(|e| e.occurred_at_unix_ms)
        } else {
            None
        };

    (
        IoExecMeta {
            execution_id: execution_id.to_string(),
            schedule_id: schedule_key.id().to_string(),
            schedule_version: schedule_key.version_value(),
            state,
            started_at_unix_ms,
            finished_at_unix_ms,
            operation: DispatchPersistOp::UpsertEvents,
        },
        events,
    )
}

fn execution_event_core_to_io(core: CoreEvent) -> IoEvent {
    let event_id = core.id().to_string();
    let occurred_at_unix_ms = core.occurred_at().timestamp_millis();
    let event_type = match core.event_type() {
        CoreEventType::SegmentStart {
            train_path_id,
            timeline_element_id,
        } => IoEventType::SegmentStart {
            train_path_id: train_path_id.to_string(),
            timeline_element_id: timeline_element_id.to_string(),
        },
        CoreEventType::BufferStart {
            train_path_id,
            timeline_element_id,
        } => IoEventType::BufferStart {
            train_path_id: train_path_id.to_string(),
            timeline_element_id: timeline_element_id.to_string(),
        },
        CoreEventType::TimelineElementComplete {
            train_path_id,
            timeline_element_id,
        } => IoEventType::TimelineElementComplete {
            train_path_id: train_path_id.to_string(),
            timeline_element_id: timeline_element_id.to_string(),
        },
        CoreEventType::TaskComplete {
            train_path_id,
            timeline_element_id,
            task_id,
        } => IoEventType::TaskComplete {
            train_path_id: train_path_id.to_string(),
            timeline_element_id: timeline_element_id.to_string(),
            task_id: task_id.to_string(),
        },
        CoreEventType::Cancel {} => IoEventType::Cancel {},
        CoreEventType::Pause {} => IoEventType::Pause {},
        CoreEventType::Resume {} => IoEventType::Resume {},
        CoreEventType::Finish {} => IoEventType::Finish {},
    };
    IoEvent {
        event_id,
        occurred_at_unix_ms,
        event_type,
    }
}
