use rusqlite::Connection;
use todorailway_io::{IoError, IoOp, IoOpTarget, IoScheduleList, IoScheduleSummary};

use crate::engine::store::actor::internal_io_error;

pub(in super::super) fn load_schedule_list(conn: &Connection) -> Result<IoScheduleList, IoError> {
    let mut stmt = conn
        .prepare(
            "
        WITH
            latest_schedule 
                AS (
                    SELECT 
                        *,
                        ROW_NUMBER()
                            OVER (
                                PARTITION BY
                                    schedule_id
                                ORDER BY
                                    schedule_version DESC
                            )
                            AS
                                version_rank
                    FROM 
                        instance_schedule
                )
        SELECT 
            schedule_id,
            schedule_version,
            schedule_name,
            start_time,
            is_archived,
            cached_duration_ms
        FROM 
            latest_schedule
        WHERE
            is_archived = 0
            AND version_rank = 1
        ",
        )
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::ScheduleList)))?;

    let summary_list = stmt
        .query_map([], |row| {
            Ok(IoScheduleSummary {
                schedule_id: row.get(0)?,
                version: row.get::<_, i64>(1).map(|v| v as u64)?,
                name: row.get(2)?,
                start_time_unix_ms: row.get(3)?,
                is_archived: row.get(4)?,
                cashed_duration_ms: row.get(5)?,
            })
        })
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::ScheduleList)))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::ScheduleList)))?;

    Ok(IoScheduleList {
        schedules: summary_list,
    })
}
