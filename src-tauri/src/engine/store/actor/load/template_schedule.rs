use rusqlite::{params, Connection, OptionalExtension};
use todorailway_io::{
    IoError, IoErrorKind, IoOp, IoOpTarget, IoTemplateSchedule,
    IoTemplateScheduleAndTrainPathsMappingTableColumn as MapCol, IoTemplateScheduleForRestore,
    IoTemplateTrainPath, IoTemplateTrainPathOrSpaceTimeForRestore as PathOrSpace,
};

use crate::engine::store::actor::internal_io_error;

pub(in super::super) fn load_template_schedule(
    conn: &mut Connection,
    id: &str,
) -> Result<IoTemplateScheduleForRestore, IoError> {
    let tx = conn
        .transaction()
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateSchedule)))?;

    let schedule = {
        let s = tx
            .query_row(
                "
            SELECT 
                template_id,
                template_name,
                note,
                start_time,
                cached_duration_ms
            FROM 
                template_schedule
            WHERE
                template_id = ?
        ",
                params![id],
                |row| {
                    Ok(IoTemplateSchedule {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        note: row.get(2)?,
                        start_time: row.get(3)?,
                        cached_duration_ms: row.get(4)?,
                    })
                },
            )
            .optional()
            .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateSchedule)))?;

        if let Some(s) = s {
            s
        } else {
            return Err(IoErrorKind::NotFound {
                source: None,
                details: Some(format!("template schedule with id {} not found", id)),
            }
            .into_error(IoOp::Load(IoOpTarget::TemplateSchedule)));
        }
    };

    let mut stmt = tx
        .prepare(
            "
            SELECT
                m.template_schedule_template_id, -- 0
                m.order_index, -- 1
                m.kind, -- 2
                m.template_train_path_id, -- 3
                m.space_time_ms, -- 4

                -- t.*** は、m.kind が train_path の場合のみ有効
                t.template_id, -- 5
                t.template_name, -- 6
                t.train_type, -- 7
                t.timeline_elements_json, -- 8
                t.cached_duration_ms -- 9
            FROM
                template_schedule_and_train_path_mapping m
            LEFT JOIN
                template_train_path t
                ON t.template_id = m.template_train_path_id
            WHERE
                m.template_schedule_template_id = ? 
            ORDER BY
                m.order_index ASC  -- 順番はここで決定。Rust側で改めてソートしない
        ",
        )
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateTrainPath)))?;

    let paths = stmt
        .query_map([&schedule.id], |row| {
            let column = MapCol {
                template_schedule_id: row.get(0)?,
                order_index: row.get::<_, i64>(1)? as usize,
                kind: row.get(2)?,
                train_path_id: row.get(3)?,
                space_time_ms: row.get(4)?,
            };
            let maybe_path_id: Option<String> = row.get(5)?;
            let path_or_space = match (column.is_train_path(), maybe_path_id) {
                (true, Some(id)) => {
                    let p = IoTemplateTrainPath {
                        id,
                        name: row.get(6)?,
                        train_type: row.get(7)?,
                        timeline_elements_json: row.get(8)?,
                        cached_duration_ms: row.get(9)?,
                    };
                    PathOrSpace::TrainPath(p)
                }
                (true, None) => PathOrSpace::DeletedTrainPath(row.get(3)?),
                (false, _) => PathOrSpace::SpaceTime(row.get(4)?),
            };

            Ok(path_or_space)
        })
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateSchedule)))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::TemplateSchedule)))?;

    Ok(schedule.into_restore_map(paths))
}
