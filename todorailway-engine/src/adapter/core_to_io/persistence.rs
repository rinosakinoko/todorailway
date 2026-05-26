use todorailway_core::dispatch_session::{
    CoreRestoreTriplet,
    dto::{CoreActualData, CoreDispatcherSnapshot, CorePersistOp, CorePersistenceRequest},
};
use todorailway_io::{
    ActualData, DispatcherSnapshot, DispatcherState, PersistOp, PersistenceRequest, RestoreTriplet,
    TimeRange,
};

use crate::adapter::core_to_io::raw_schedule_into_io;

pub(crate) fn core_restore_triplet_into_io(core: CoreRestoreTriplet) -> RestoreTriplet {
    RestoreTriplet {
        schedule: raw_schedule_into_io(core.schedule),
        snapshot: core_dispatcher_snapshot_into_io(core.snapshot),
        actual: core_actual_data_into_io(core.actual),
    }
}

pub(crate) fn core_actual_data_into_io(core: CoreActualData) -> ActualData {
    let (schedule_key, timeline_elements, tasks_completed_at) = core.into_parts();
    let timeline_elements = timeline_elements
        .into_iter()
        .map(|(id, range)| {
            (
                id,
                TimeRange {
                    start: range.start(),
                    end: range.end(),
                },
            )
        })
        .collect();
    ActualData {
        schedule_key,
        timeline_elements,
        tasks_completed_at,
    }
}

pub(crate) fn core_dispatcher_snapshot_into_io(core: CoreDispatcherSnapshot) -> DispatcherSnapshot {
    match core {
        CoreDispatcherSnapshot::BeforeDeparture {
            schedule_key,
            prev_path_id,
        } => DispatcherSnapshot {
            schedule_key,
            state: DispatcherState::BeforeDeparture { prev_path_id },
        },
        CoreDispatcherSnapshot::Running {
            schedule_key,
            path_id,
            elem_id,
            elem_start,
        } => DispatcherSnapshot {
            schedule_key,
            state: DispatcherState::Running {
                path_id,
                elem_id,
                elem_start,
            },
        },
        CoreDispatcherSnapshot::Finished { schedule_key } => DispatcherSnapshot {
            schedule_key,
            state: DispatcherState::Finished,
        },
    }
}

pub(crate) fn core_persistence_request_into_io(core: CorePersistenceRequest) -> PersistenceRequest {
    let (schedule_key, ops) = core.into_parts();
    let ops = ops.into_iter().map(core_persistence_op_into_io).collect();
    PersistenceRequest { schedule_key, ops }
}

pub(crate) fn core_persistence_op_into_io(core: CorePersistOp) -> PersistOp {
    match core {
        CorePersistOp::InsertCoreDispatcherSnapshot(core_snapshot) => {
            PersistOp::InsertDispatcherSnapshot(core_dispatcher_snapshot_into_io(core_snapshot))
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
        CorePersistOp::Full { snapshot, actual } => PersistOp::Full {
            actual: core_actual_data_into_io(actual),
            snapshot: core_dispatcher_snapshot_into_io(snapshot),
        },
    }
}
