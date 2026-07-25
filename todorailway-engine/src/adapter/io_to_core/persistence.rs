use todorailway_core::dispatch_session::{
    ActualData as CoreActualData, DispatchPersistOp as CoreDispatchPersistOp,
    DispatcherSnapshot as CoreDispatcherSnapshot, RestoreTriplet as CoreRestoreTriplet,
    TimelineElementActualState,
};
use todorailway_io::{
    ActualData, ActualDataKind, ActualTaskCompletion, ActualTimelineElement,
    ActualTimelineElementStatus, DispatchPersistOp, DispatcherSnapshot, RestoreTriplet,
};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId};

use crate::{
    EngineError,
    EngineOp::{self, DataParsing},
    adapter::{
        helper::{try_from_json_string, try_string_into_uuid, try_timestamp_millis_into_datetime},
        io_to_core::try_io_schedule_into_raw,
    },
    error::InvariantViolatedError,
};

pub(crate) fn try_io_restore_triplet_into_core(
    io: RestoreTriplet,
) -> Result<CoreRestoreTriplet, EngineError> {
    Ok(CoreRestoreTriplet {
        schedule: try_io_schedule_into_raw(io.schedule)?,
        snapshot: try_io_dispatcher_snapshot_into_core(io.snapshot)?,
        actual: try_io_actual_data_into_core(io.actual)?,
    })
}

pub(crate) fn try_io_actual_data_into_core(io: ActualData) -> Result<CoreActualData, EngineError> {
    let schedule_key = ScheduleKey::from_raw_parts(
        try_string_into_uuid(io.schedule_id, "actual_data.schedule_id")?,
        io.schedule_version,
    );
    let mut core_actual = CoreActualData::new(schedule_key);

    for actual in io.actuals {
        match actual {
            ActualDataKind::TimelineElement(elem) => {
                let status = match elem.status {
                    ActualTimelineElementStatus::SegmentRunning { segment_started_at } => {
                        TimelineElementActualState::SegmentRunning {
                            segment_started_at: try_timestamp_millis_into_datetime(
                                segment_started_at,
                                "actual.timelineelement.segment_started_at",
                            )?,
                        }
                    }
                    ActualTimelineElementStatus::BufferRunning {
                        segment_started_at,
                        buffer_started_at,
                    } => TimelineElementActualState::BufferRunning {
                        segment_started_at: try_timestamp_millis_into_datetime(
                            segment_started_at,
                            "actual.timelineelement.segment_started_at",
                        )?,
                        buffer_started_at: try_timestamp_millis_into_datetime(
                            buffer_started_at,
                            "actual.timelineelement.buffer_started_at",
                        )?,
                    },
                    ActualTimelineElementStatus::Finished {
                        segment_started_at,
                        buffer_started_at,
                        ended_at,
                    } => TimelineElementActualState::Finished {
                        segment_started_at: try_timestamp_millis_into_datetime(
                            segment_started_at,
                            "actual.timelineelement.segment_started_at",
                        )?,
                        buffer_started_at: try_timestamp_millis_into_datetime(
                            buffer_started_at,
                            "actual.timelineelement.buffer_started_at",
                        )?,
                        ended_at: try_timestamp_millis_into_datetime(
                            ended_at,
                            "actual.timelineelement.ended_at",
                        )?,
                    },
                };
                let elem_id = TimelineElementId::from_uuid(try_string_into_uuid(
                    elem.element_id,
                    "actual.timelineelement.element_id",
                )?);
                core_actual.upsert_timeline_element_actual(elem_id, status);
            }
            ActualDataKind::TaskCompletion(ActualTaskCompletion {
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

pub(crate) fn try_io_dispatcher_snapshot_into_core(
    io: DispatcherSnapshot,
) -> Result<CoreDispatcherSnapshot, EngineError> {
    try_from_json_string(&io.state_json)
}

pub(crate) fn try_io_persistence_op_into_core(
    io: DispatchPersistOp,
) -> Result<CoreDispatchPersistOp, EngineError> {
    match io {
        DispatchPersistOp::InsertDispatcherSnapshot(snapshot) => {
            Ok(CoreDispatchPersistOp::InsertDispatcherSnapshot(
                try_io_dispatcher_snapshot_into_core(snapshot)?,
            ))
        }
        DispatchPersistOp::UpsertTimelineElementActual(ActualTimelineElement {
            timeline_element_id,
            start_time,
            end_time,
        }) => Ok(CoreDispatchPersistOp::UpsertTimelineElementActual {
            element_id: TimelineElementId::from_uuid(try_string_into_uuid(
                timeline_element_id,
                "actual.timelineelement.timeline_element_id",
            )?),
            range: ValidatedTimeRange::new(
                try_timestamp_millis_into_datetime(
                    start_time,
                    "actual.timelineelement.start_time",
                )?,
                try_timestamp_millis_into_datetime(end_time, "actual.timelineelement.end_time")?,
            )
            .map_err(|e| {
                InvariantViolatedError {
                    source: Some(Box::new(e)),
                    details: "actual.timelineelementのstart_timeがend_timeより後になっています。"
                        .to_string(),
                }
                .into_engine_error(EngineOp::DataParsing)
            })?,
        }),
        PersistOp::UpsertTaskCompletion(ActualTaskCompletion {
            task_id,
            completed_at,
        }) => Ok(CorePersistOp::UpsertTaskCompletion {
            task_id: TaskId::from_uuid(try_string_into_uuid(
                task_id,
                "actual.taskcompletion.task_id",
            )?),
            completed_at: try_timestamp_millis_into_datetime(
                completed_at,
                "actual.taskcompletion.completed_at",
            )?,
        }),
        PersistOp::Full { snapshot, actual } => Ok(CorePersistOp::Full {
            snapshot: try_io_dispatcher_snapshot_into_core(snapshot)?,
            actual: try_io_actual_data_into_core(actual)?,
        }),
    }
}
