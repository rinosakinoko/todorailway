use todorailway_core::dispatch_session::{
    CoreRestoreTriplet,
    dto::{CoreActualData, CoreDispatcherSnapshot, CorePersistOp, CorePersistenceRequest},
};
use todorailway_io::{
    ActualData, ActualDataKind, ActualTaskCompletion, ActualTimelineElement, DispatcherSnapshot,
    PersistOp, PersistenceRequest, RestoreTriplet,
};

use crate::{
    EngineError,
    adapter::{
        core_to_io::try_raw_schedule_into_io,
        helper::{schedule_key_to_parts, try_into_json_string},
    },
};

pub(crate) fn try_core_restore_triplet_into_io(
    core: CoreRestoreTriplet,
) -> Result<RestoreTriplet, EngineError> {
    Ok(RestoreTriplet {
        schedule: try_raw_schedule_into_io(core.schedule)?,
        snapshot: try_core_dispatcher_snapshot_into_io(core.snapshot)?,
        actual: core_actual_data_into_io(core.actual),
    })
}

pub(crate) fn core_actual_data_into_io(core: CoreActualData) -> ActualData {
    let (schedule_key, timeline_elements, tasks_completed_at) = core.into_parts();
    let actuals: Vec<ActualDataKind> = timeline_elements
        .into_iter()
        .map(|(id, range)| {
            ActualTimelineElement {
                timeline_element_id: id.as_uuid().to_string(),
                start_time: range.start().timestamp_millis(),
                end_time: range.end().timestamp_millis(),
            }
            .into()
        })
        .chain(tasks_completed_at.into_iter().map(|(id, completed_at)| {
            ActualTaskCompletion {
                task_id: id.as_uuid().to_string(),
                completed_at: completed_at.timestamp_millis(),
            }
            .into()
        }))
        .collect();

    let (schedule_id, schedule_version) = schedule_key_to_parts(&schedule_key);
    ActualData {
        schedule_id,
        schedule_version,
        actuals,
    }
}

pub(crate) fn try_core_dispatcher_snapshot_into_io(
    core: CoreDispatcherSnapshot,
) -> Result<DispatcherSnapshot, EngineError> {
    let (schedule_id, schedule_version) = schedule_key_to_parts(core.schedule_key());
    Ok(DispatcherSnapshot {
        schedule_id,
        schedule_version,
        state_json: try_into_json_string(&core)?,
    })
}

pub(crate) fn try_core_persistence_request_into_io(
    core: CorePersistenceRequest,
) -> Result<PersistenceRequest, EngineError> {
    let (schedule_key, ops) = core.into_parts();
    let (schedule_id, schedule_version) = schedule_key_to_parts(&schedule_key);
    let ops = ops
        .into_iter()
        .map(try_core_persistence_op_into_io)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(PersistenceRequest {
        schedule_id,
        schedule_version,
        ops,
    })
}

pub(crate) fn try_core_persistence_op_into_io(
    core: CorePersistOp,
) -> Result<PersistOp, EngineError> {
    let persist_op = match core {
        CorePersistOp::InsertCoreDispatcherSnapshot(core_snapshot) => {
            PersistOp::InsertDispatcherSnapshot(try_core_dispatcher_snapshot_into_io(
                core_snapshot,
            )?)
        }

        CorePersistOp::UpsertTimelineElementActual { element_id, range } => ActualTimelineElement {
            timeline_element_id: element_id.as_uuid().to_string(),
            start_time: range.start().timestamp_millis(),
            end_time: range.end().timestamp_millis(),
        }
        .into(),
        CorePersistOp::UpsertTaskCompletion {
            task_id,
            completed_at,
        } => ActualTaskCompletion {
            task_id: task_id.as_uuid().to_string(),
            completed_at: completed_at.timestamp_millis(),
        }
        .into(),
        CorePersistOp::Full { snapshot, actual } => PersistOp::Full {
            actual: core_actual_data_into_io(actual),
            snapshot: try_core_dispatcher_snapshot_into_io(snapshot)?,
        },
    };

    Ok(persist_op)
}
