use rusqlite::Connection;
use todorailway_io::{
    IoDraftTemplateScheduleList, IoDraftTemplateScheduleSummary, IoError, IoOp, IoOpTarget,
};

use crate::engine::store::actor::internal_io_error;

pub(in super::super) fn load_draft_template_schedule_list(
    conn: &Connection,
) -> Result<IoDraftTemplateScheduleList, IoError> {
    let op = IoOp::Load(IoOpTarget::DraftTemplateScheduleList);
    let mut stmt = conn
        .prepare(
            "
        SELECT 
            draft_id,
            template_id,
            template_name,
            start_time
        FROM 
            draft_template_schedule
        ",
        )
        .map_err(|e| internal_io_error(e, op))?;

    let summary_list = stmt
        .query_map([], |row| {
            Ok(IoDraftTemplateScheduleSummary {
                draft_template_schedule_id: row.get(0)?,
                template_schedule_id_source: row.get(1)?,
                name: row.get(2)?,
                start_time: row.get(3)?,
            })
        })
        .map_err(|e| internal_io_error(e, op))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| internal_io_error(e, op))?;

    Ok(IoDraftTemplateScheduleList {
        draft_template_schedules: summary_list,
    })
}
