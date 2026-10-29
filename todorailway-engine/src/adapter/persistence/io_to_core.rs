use crate::{
    EngineError,
    adapter::{
        helper::{try_from_json_string, try_string_into_uuid, try_timestamp_millis_into_datetime},
        try_io_schedule_into_mapping,
    },
};
#[cfg(test)]
use todorailway_core::dispatch_session::DispatchPersistOp as CoreOp;
use todorailway_core::dispatch_session::{
    ActualData as CoreData, DispatcherSnapshot as CoreSnap, RestoreTriplet as CoreTriplet,
};
use todorailway_io::{
    ActualData as IoData, ActualDataKind as IoDataK, ActualTaskCompletion as IoActTask,
    DispatcherSnapshot as IoSnap, RestoreTriplet as IoTriplet,
};
#[cfg(test)]
use todorailway_io::{ActualTimelineElement as IoActElem, DispatchPersistOp as IoOp};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId};

pub(crate) fn try_io_restore_triplet_into_core(io: IoTriplet) -> Result<CoreTriplet, EngineError> {
    Ok(CoreTriplet {
        schedule: try_io_schedule_into_mapping(io.schedule)?,
        snapshot: try_io_dispatcher_snapshot_into_core(io.snapshot)?,
        actual: try_io_actual_data_into_core(io.actual)?,
    })
}

pub(crate) fn try_io_actual_data_into_core(io: IoData) -> Result<CoreData, EngineError> {
    let schedule_key = ScheduleKey::from_raw_parts(
        try_string_into_uuid(io.schedule_id, "actual_data.schedule_id")?,
        io.schedule_version,
    );
    let mut core_actual = CoreData::new(schedule_key);

    for actual in io.actuals {
        match actual {
            IoDataK::TimelineElement(elem) => {
                let status = try_from_json_string(&elem.state_json)?;
                let elem_id = TimelineElementId::from_uuid(try_string_into_uuid(
                    elem.element_id,
                    "actual.timelineelement.element_id",
                )?);
                core_actual.upsert_timeline_element_actual(elem_id, status);
            }
            IoDataK::TaskCompletion(IoActTask {
                task_id,
                completed_at,
            }) => {
                core_actual.upsert_task_completed_at(
                    TaskId::from_uuid(try_string_into_uuid(
                        task_id,
                        "actual.taskcompletion.task_id",
                    )?),
                    try_timestamp_millis_into_datetime(
                        completed_at,
                        "actual.taskcompletion.completed_at",
                    )?,
                );
            }
        }
    }

    Ok(core_actual)
}

pub(crate) fn try_io_dispatcher_snapshot_into_core(io: IoSnap) -> Result<CoreSnap, EngineError> {
    try_from_json_string(&io.state_json)
}

#[cfg(test)]
pub(crate) fn try_io_persistence_op_into_core(io: IoOp) -> Result<CoreOp, EngineError> {
    type O = IoOp;
    match io {
        O::InsertDispatcherSnapshot(snapshot) => Ok(CoreOp::InsertDispatcherSnapshot(
            try_io_dispatcher_snapshot_into_core(snapshot)?,
        )),
        O::UpsertTimelineElementActual(IoActElem {
            element_id,
            state_json,
        }) => Ok(CoreOp::UpsertTimelineElementActual {
            element_id: TimelineElementId::from_uuid(try_string_into_uuid(
                element_id,
                "actual.timelineelement.timeline_element_id",
            )?),
            elem_state: try_from_json_string(&state_json)?,
        }),
        O::UpsertTaskCompletion(IoActTask {
            task_id,
            completed_at,
        }) => Ok(CoreOp::UpsertTaskCompletion {
            task_id: TaskId::from_uuid(try_string_into_uuid(
                task_id,
                "actual.taskcompletion.task_id",
            )?),
            completed_at: try_timestamp_millis_into_datetime(
                completed_at,
                "actual.taskcompletion.completed_at",
            )?,
        }),
        O::Full { snapshot, actual } => Ok(CoreOp::Full {
            snapshot: try_io_dispatcher_snapshot_into_core(snapshot)?,
            actual: try_io_actual_data_into_core(actual)?,
        }),
    }
}
