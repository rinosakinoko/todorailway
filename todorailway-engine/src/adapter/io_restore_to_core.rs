use todorailway_core::{
    CoreError,
    dispatch_session::{
        CoreRestoreTriplet,
        dto::{CoreActualData, CoreDispatcherSnapshot},
    },
    models::ValidatedTimeRange,
};
use todorailway_io::{ActualData, DispatcherSnapshot, RestoreTriplet};

use crate::adapter::io_schedule_to_core::io_schedule_into_raw;

pub(crate) fn try_io_restore_triplet_into_core(
    io: RestoreTriplet,
) -> Result<CoreRestoreTriplet, CoreError> {
    Ok(CoreRestoreTriplet {
        schedule: io_schedule_into_raw(io.schedule),
        snapshot: io_dispatcher_snapshot_into_core(io.dispatcher_snapshot),
        actual: try_io_actual_data_into_core(io.actual_data)?,
    })
}

pub(crate) fn io_dispatcher_snapshot_into_core(io: DispatcherSnapshot) -> CoreDispatcherSnapshot {
    match io {
        DispatcherSnapshot::BeforeDeparture {
            schedule_key,
            prev_path_id,
        } => CoreDispatcherSnapshot::BeforeDeparture {
            schedule_key,
            prev_path_id,
        },
        DispatcherSnapshot::Running {
            schedule_key,
            path_id,
            elem_id,
            elem_start,
        } => CoreDispatcherSnapshot::Running {
            schedule_key,
            path_id,
            elem_id,
            elem_start,
        },
        DispatcherSnapshot::Finished { schedule_key } => {
            CoreDispatcherSnapshot::Finished { schedule_key }
        }
    }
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
