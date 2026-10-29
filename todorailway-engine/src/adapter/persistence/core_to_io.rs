use todorailway_core::dispatch_session::{
    ActualData as CoreData, DispatchPersistOp as CoreOp, DispatchPersistenceRequest as CoreReq,
    DispatcherSnapshot as CoreSnap,
};
use todorailway_io::{
    ActualData as IoData, ActualDataKind as IoDataK, ActualTaskCompletion as IoActTask,
    ActualTimelineElement as IoActElem, DispatchPersistOp as IoOp,
    DispatchPersistenceRequest as IoReq, DispatcherSnapshot as IoSnap,
};

use crate::{
    EngineError,
    adapter::helper::{schedule_key_to_parts, try_into_json_string},
};

#[cfg(test)]
use crate::adapter::try_schedule_mapping_into_io;
#[cfg(test)]
use todorailway_core::dispatch_session::RestoreTriplet as CoreTriplet;
#[cfg(test)]
use todorailway_io::RestoreTriplet as IoTriplet;

#[cfg(test)]
pub(crate) fn try_core_restore_triplet_into_io(
    core: CoreTriplet,
) -> Result<IoTriplet, EngineError> {
    Ok(IoTriplet {
        schedule: try_schedule_mapping_into_io(&core.schedule)?,
        snapshot: try_core_dispatcher_snapshot_into_io(core.snapshot)?,
        actual: try_core_actual_data_into_io(core.actual)?,
    })
}

pub(crate) fn try_core_actual_data_into_io(core: CoreData) -> Result<IoData, EngineError> {
    let (schedule_key, timeline_elements, tasks_completed_at) = core.into_parts();
    let actuals: Vec<IoDataK> = timeline_elements
        .into_iter()
        .map(|(id, state)| {
            let state_json: String = try_into_json_string(&state)?;
            Ok(IoActElem {
                element_id: id.as_uuid().to_string(),
                state_json,
            }
            .into())
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .chain(tasks_completed_at.into_iter().map(|(id, completed_at)| {
            IoActTask {
                task_id: id.as_uuid().to_string(),
                completed_at: completed_at.timestamp_millis(),
            }
            .into()
        }))
        .collect();

    let (schedule_id, schedule_version) = schedule_key_to_parts(&schedule_key);
    Ok(IoData {
        schedule_id,
        schedule_version,
        actuals,
    })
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
            state_json: try_into_json_string(&elem_state)?,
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
            actual: try_core_actual_data_into_io(actual)?,
            snapshot: try_core_dispatcher_snapshot_into_io(snapshot)?,
        },
    };

    Ok(persist_op)
}
