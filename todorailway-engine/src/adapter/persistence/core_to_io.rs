use todorailway_core::dispatch_session::{
    ActualData as CoreData, DispatchPersistOp as CoreOp, DispatchPersistenceRequest as CoreReq,
    DispatcherSnapshot as CoreSnap, RestoreTriplet as CoreTriplet,
    TimelineElementActualState as CoreElemState,
};
use todorailway_io::{
    ActualData as IoData, ActualDataKind as IoDataK, ActualTaskCompletion as IoActTask,
    ActualTimelineElement as IoActElem, ActualTimelineElementState as IoElemState,
    DispatchPersistOp as IoOp, DispatchPersistenceRequest as IoReq, DispatcherSnapshot as IoSnap,
    RestoreTriplet as IoTriplet,
};

use crate::{
    EngineError,
    adapter::{
        helper::{schedule_key_to_parts, try_into_json_string},
        try_schedule_mapping_into_io,
    },
};

pub(crate) fn try_core_restore_triplet_into_io(
    core: CoreTriplet,
) -> Result<IoTriplet, EngineError> {
    Ok(IoTriplet {
        schedule: try_schedule_mapping_into_io(&core.schedule)?,
        snapshot: try_core_dispatcher_snapshot_into_io(core.snapshot)?,
        actual: core_actual_data_into_io(core.actual),
    })
}

pub(crate) fn core_actual_data_into_io(core: CoreData) -> IoData {
    let (schedule_key, timeline_elements, tasks_completed_at) = core.into_parts();
    let actuals: Vec<IoDataK> = timeline_elements
        .into_iter()
        .map(|(id, state)| {
            IoActElem {
                element_id: id.as_uuid().to_string(),
                state: core_elem_state_into_io(state),
            }
            .into()
        })
        .chain(tasks_completed_at.into_iter().map(|(id, completed_at)| {
            IoActTask {
                task_id: id.as_uuid().to_string(),
                completed_at: completed_at.timestamp_millis(),
            }
            .into()
        }))
        .collect();

    let (schedule_id, schedule_version) = schedule_key_to_parts(&schedule_key);
    IoData {
        schedule_id,
        schedule_version,
        actuals,
    }
}

pub(crate) fn try_core_dispatcher_snapshot_into_io(core: CoreSnap) -> Result<IoSnap, EngineError> {
    let (schedule_id, schedule_version) = schedule_key_to_parts(core.schedule_key());
    Ok(IoSnap {
        schedule_id,
        schedule_version,
        state_json: try_into_json_string(&core)?,
    })
}

pub(crate) fn try_core_persistence_request_into_io(core: CoreReq) -> Result<IoReq, EngineError> {
    let (schedule_key, ops) = core.into_parts();
    let (schedule_id, schedule_version) = schedule_key_to_parts(&schedule_key);
    let ops = ops
        .into_iter()
        .map(try_core_persistence_op_into_io)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(IoReq {
        schedule_id,
        schedule_version,
        ops,
    })
}

pub(crate) fn try_core_persistence_op_into_io(core: CoreOp) -> Result<IoOp, EngineError> {
    type O = CoreOp;
    type IoO = IoOp;
    let persist_op = match core {
        O::InsertDispatcherSnapshot(core_snapshot) => {
            IoO::InsertDispatcherSnapshot(try_core_dispatcher_snapshot_into_io(core_snapshot)?)
        }

        O::UpsertTimelineElementActual {
            element_id,
            elem_state,
        } => IoActElem {
            element_id: element_id.as_uuid().to_string(),
            state: core_elem_state_into_io(elem_state),
        }
        .into(),
        O::UpsertTaskCompletion {
            task_id,
            completed_at,
        } => IoActTask {
            task_id: task_id.as_uuid().to_string(),
            completed_at: completed_at.timestamp_millis(),
        }
        .into(),
        O::Full { snapshot, actual } => IoO::Full {
            actual: core_actual_data_into_io(actual),
            snapshot: try_core_dispatcher_snapshot_into_io(snapshot)?,
        },
    };

    Ok(persist_op)
}

fn core_elem_state_into_io(core: CoreElemState) -> IoElemState {
    type S = CoreElemState;
    type IoS = IoElemState;
    match core {
        S::SegmentRunning { segment_started_at } => IoS::SegmentRunning {
            segment_started_at: segment_started_at.timestamp_millis(),
        },
        S::BufferRunning {
            segment_started_at,
            buffer_started_at,
        } => IoS::BufferRunning {
            segment_started_at: segment_started_at.timestamp_millis(),
            buffer_started_at: buffer_started_at.timestamp_millis(),
        },
        S::Finished {
            segment_started_at,
            buffer_started_at,
            ended_at,
        } => IoS::Finished {
            segment_started_at: segment_started_at.timestamp_millis(),
            buffer_started_at: buffer_started_at.timestamp_millis(),
            ended_at: ended_at.timestamp_millis(),
        },
    }
}
