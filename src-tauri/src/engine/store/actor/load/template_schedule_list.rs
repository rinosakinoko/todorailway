use rusqlite::Connection;
use todorailway_io::{
    IoError, IoOp, IoOpTarget, IoTemplateScheduleList, IoTemplateScheduleSummary,
};

use crate::engine::store::actor::internal_io_error;

pub(in super::super) fn load_template_schedule_list(
    conn: &Connection,
) -> Result<IoTemplateScheduleList, IoError> {
    let mut stmt = conn
        .prepare(
            "
        SELECT 
            template_id,
            template_name,
            start_time
        FROM 
            template_schedule
        ",
        )
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateScheduleList)))?;

    let summary_list = stmt
        .query_map([], |row| {
            Ok(IoTemplateScheduleSummary {
                template_schedule_id: row.get(0)?,
                name: row.get(1)?,
                start_time: row.get(2)?,
            })
        })
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateScheduleList)))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateScheduleList)))?;

    Ok(IoTemplateScheduleList {
        template_schedules: summary_list,
    })
}
