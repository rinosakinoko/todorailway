use todorailway_core::dispatch_session::dto::{
    CoreDispatcherSnapshot, CorePersistOp, CorePersistenceRequest,
};
use todorailway_io::{DispatcherSnapshot, PersistOp, PersistenceRequest};

pub(crate) fn core_persistence_into_io(core: CorePersistenceRequest) -> PersistenceRequest {
    let (schedule_key, ops) = core.into_parts();
    let ops = ops.into_iter().map(core_persistence_op_into_io).collect();
    PersistenceRequest { schedule_key, ops }
}

pub(crate) fn core_persistence_op_into_io(core: CorePersistOp) -> PersistOp {
    match core {
        CorePersistOp::UpsertCoreDispatcherSnapshot(core_snapshot) => {
            PersistOp::UpsertDispatcherSnapshot(core_dispatcher_snapshot_into_io(core_snapshot))
        }
        CorePersistOp::UpsertTimelineElementActual { element_id, range } => {
            PersistOp::UpsertTimelineElementActual {
                element_id,
                start: range.start(),
                end: range.end(),
            }
        }
        CorePersistOp::UpsertTaskCompletion {
            task_id,
            completed_at,
        } => PersistOp::UpsertTaskCompletion {
            task_id,
            completed_at,
        },
        CorePersistOp::DeleteTaskCompletion { task_id } => {
            PersistOp::DeleteTaskCompletion { task_id }
        }
    }
}

pub(crate) fn core_dispatcher_snapshot_into_io(core: CoreDispatcherSnapshot) -> DispatcherSnapshot {
    match core {
        CoreDispatcherSnapshot::BeforeDeparture {
            schedule_key,
            prev_path_id,
        } => DispatcherSnapshot::BeforeDeparture {
            schedule_key,
            prev_path_id,
        },
        CoreDispatcherSnapshot::Running {
            schedule_key,
            path_id,
            elem_id,
            elem_start,
        } => DispatcherSnapshot::Running {
            schedule_key,
            path_id,
            elem_id,
            elem_start,
        },
        CoreDispatcherSnapshot::Finished { schedule_key } => {
            DispatcherSnapshot::Finished { schedule_key }
        }
    }
}
