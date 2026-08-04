use rusqlite::{params, Connection, OptionalExtension};
use todorailway_io::{
    IoDraftTemplateSchedule, IoDraftTemplateScheduleAndTrainPathsMappingTableColumn as MapCol,
    IoDraftTemplateScheduleForRestore, IoError, IoErrorKind, IoOp, IoOpTarget, IoTemplateTrainPath,
    IoTemplateTrainPathOrSpaceTimeForDraftRestore as PathOrSpace,
};

use crate::engine::store::actor::internal_io_error;

pub(in super::super) fn load_draft_template_schedule(
    conn: &mut Connection,
    draft_template_schedule_id: &str,
) -> Result<IoDraftTemplateScheduleForRestore, IoError> {
    let tx = conn
        .transaction()
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::DraftTemplateSchedule)))?;

    let schedule = {
        let s = tx
            .query_row(
                "
            SELECT 
                draft_id,
                template_id,
                template_name,
                note,
                start_time
            FROM 
                draft_template_schedule
            WHERE
                draft_id = ?
        ",
                params![draft_template_schedule_id],
                |row| {
                    Ok(IoDraftTemplateSchedule {
                        draft_id: row.get(0)?,
                        template_schedule_id: row.get(1)?,
                        name: row.get(2)?,
                        note: row.get(3)?,
                        start_time: row.get(4)?,
                    })
                },
            )
            .optional()
            .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::DraftTemplateSchedule)))?;

        if let Some(s) = s {
            s
        } else {
            return Err(IoErrorKind::NotFound {
                source: None,
                details: Some(format!(
                    "Draft template schedule with id {} not found",
                    draft_template_schedule_id
                )),
            }
            .into_error(IoOp::Load(IoOpTarget::DraftTemplateSchedule)));
        }
    };

    let mut stmt = tx
        .prepare(
            "
            SELECT
                m.template_schedule_draft_id, -- 0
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
                draft_template_schedule_and_train_path_mapping m
            LEFT JOIN
                template_train_path t
                ON t.template_id = m.template_train_path_id
            WHERE
                m.template_schedule_draft_id = ? 
            ORDER BY
                m.order_index ASC  -- 順番はここで決定。Rust側で改めてソートしない
        ",
        )
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::DraftTemplateTrainPath)))?;

    let paths = stmt
        .query_map([&schedule.draft_id], |row| {
            let column = MapCol {
                draft_id: row.get(0)?,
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
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::DraftTemplateSchedule)))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| internal_io_error(e, IoOp::Load(IoOpTarget::DraftTemplateSchedule)))?;

    Ok(schedule.into_restore_map(paths))
}
