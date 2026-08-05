use rusqlite::{params, Connection};
use todorailway_io::{
    template_schedule_persists_into_item_map_columns, IoError, IoOp, IoOpTarget,
    IoTemplateScheduleForPersistence,
};

use crate::engine::store::actor::{internal_io_error, now_timestamp_millis};

pub(super) fn upsert_template_schedule(
    conn: &mut Connection,
    schedule: IoTemplateScheduleForPersistence,
) -> Result<(), IoError> {
    let tx = conn
        .transaction()
        .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::TemplateSchedule)))?;

    let (schedule, paths) = schedule.devide_schedule_and_train_paths();

    {
        tx.execute(
            "
            INSERT OR REPLACE INTO template_schedule (
                template_id,
                template_name,
                note,
                start_time,
                cached_duration_ms,
                updated_at_unix_ms
            ) VALUES (?, ?, ?, ?, ?, ?)
            ",
            params![
                schedule.id,
                schedule.name,
                schedule.note,
                schedule.start_time,
                schedule.cached_duration_ms,
                now_timestamp_millis(),
            ],
        )
        .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::TemplateSchedule)))?;
    }
    {
        tx.execute(
            "
            DELETE FROM 
                template_schedule_and_train_path_mapping
            WHERE
                template_schedule_id = ?
            ",
            params![schedule.id,],
        )
        .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::TemplateSchedule)))?;

        let columns = template_schedule_persists_into_item_map_columns(paths, &schedule.id);
        columns
            .into_iter()
            .try_for_each(|c| {
                tx.execute(
                    "
                INSERT OR REPLACE INTO template_schedule_and_train_path_mapping (
                    template_schedule_id,
                    order_index,
                    kind,
                    template_train_path_id,
                    space_time_ms,
                    updated_at_unix_ms
                ) VALUES (?, ?, ?, ?, ?, ?)
                ",
                    params![
                        c.template_schedule_id,
                        c.order_index as i64,
                        c.kind,
                        c.train_path_id,
                        c.space_time_ms as Option<i64>,
                        now_timestamp_millis(),
                    ],
                )
                .map(|_| ())
            })
            .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::TemplateSchedule)))?;
    }

    tx.commit()
        .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::TemplateSchedule)))?;
    Ok(())
}
