use todorailway_core::{
    CoreError,
    dispatch_session::{
        CoreRestoreTriplet,
        dto::{CoreActualData, CoreDispatcherSnapshot, CorePersistOp},
    },
    models::ValidatedTimeRange,
};
use todorailway_io::{ActualData, DispatcherSnapshot, DispatcherState, PersistOp, RestoreTriplet};

use crate::adapter::io_to_core::io_schedule_into_raw;

pub(crate) fn try_io_restore_triplet_into_core(
    io: RestoreTriplet,
) -> Result<CoreRestoreTriplet, CoreError> {
    Ok(CoreRestoreTriplet {
        schedule: io_schedule_into_raw(io.schedule),
        snapshot: io_dispatcher_snapshot_into_core(io.snapshot),
        actual: try_io_actual_data_into_core(io.actual)?,
    })
}

pub(crate) fn try_io_actual_data_into_core(io: ActualData) -> Result<CoreActualData, CoreError> {
    let mut actual = CoreActualData::new(io.schedule_key);

    for (timeline_element_id, range) in io.timeline_elements.into_iter() {
        actual.upsert_timeline_element_actual(
            timeline_element_id,
            ValidatedTimeRange::new(range.start, range.end)?,
        );
    }

    io.tasks_completed_at
        .into_iter()
        .for_each(|(task_id, completed_at)| actual.upsert_task_completed_at(task_id, completed_at));

    Ok(actual)
}

pub(crate) fn io_dispatcher_snapshot_into_core(io: DispatcherSnapshot) -> CoreDispatcherSnapshot {
    let schedule_key = io.schedule_key;
    let state = io.state;
    match state {
        DispatcherState::BeforeDeparture { prev_path_id } => {
            CoreDispatcherSnapshot::BeforeDeparture {
                schedule_key,
                prev_path_id,
            }
        }
        DispatcherState::Running {
            path_id,
            elem_id,
            elem_start,
        } => CoreDispatcherSnapshot::Running {
            schedule_key,
            path_id,
            elem_id,
            elem_start,
        },
        DispatcherState::Finished => CoreDispatcherSnapshot::Finished { schedule_key },
    }
}

pub(crate) fn try_io_persistence_op_into_core(io: PersistOp) -> Result<CorePersistOp, CoreError> {
    match io {
        PersistOp::InsertDispatcherSnapshot(snapshot) => Ok(
            CorePersistOp::InsertCoreDispatcherSnapshot(io_dispatcher_snapshot_into_core(snapshot)),
        ),
        PersistOp::UpsertTimelineElementActual {
            element_id,
            start,
            end,
        } => Ok(CorePersistOp::UpsertTimelineElementActual {
            element_id,
            range: ValidatedTimeRange::new(start, end)?,
        }),
        PersistOp::UpsertTaskCompletion {
            task_id,
            completed_at,
        } => Ok(CorePersistOp::UpsertTaskCompletion {
            task_id,
            completed_at,
        }),
        PersistOp::Full { snapshot, actual } => Ok(CorePersistOp::Full {
            snapshot: io_dispatcher_snapshot_into_core(snapshot),
            actual: try_io_actual_data_into_core(actual)?,
        }),
    }
}
