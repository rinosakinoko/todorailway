use rusqlite::{params, Connection};
use todorailway_io::{
    draft_template_schedule_persists_into_item_map_columns, IoDraftTemplateScheduleForPersistence,
    IoError, IoOp, IoOpTarget,
};

use crate::engine::store::actor::{internal_io_error, now_timestamp_millis};

pub(super) fn upsert_draft_template_schedule(
    conn: &mut Connection,
    schedule: IoDraftTemplateScheduleForPersistence,
) -> Result<(), IoError> {
    let tx = conn
        .transaction()
        .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::DraftTemplateSchedule)))?;

    let (schedule, paths) = schedule.devide_schedule_and_train_paths();

    {
        tx.execute(
            "
            INSERT OR REPLACE INTO draft_template_schedule (
                draft_id,
                template_id,
                template_name,
                note,
                start_time,
                updated_at_unix_ms
            ) VALUES (?, ?, ?, ?, ?, ?)
            ",
            params![
                schedule.draft_id,
                schedule.id_source,
                schedule.name,
                schedule.note,
                schedule.start_time,
                now_timestamp_millis(),
            ],
        )
        .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::DraftTemplateSchedule)))?;
    }
    {
        tx.execute(
            "
            DELETE FROM 
                draft_template_schedule_and_train_path_mapping
            WHERE
                template_schedule_draft_id = ?
            ",
            params![schedule.draft_id,],
        )
        .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::DraftTemplateSchedule)))?;

        let columns =
            draft_template_schedule_persists_into_item_map_columns(paths, &schedule.id_source);

        // 学習メモ：Rusqliteで複数のINSERTを行う場合、execute_batchを使う方法もあるが、ループとtransactionを使う方法もある。今回は、ループとtransactionを使っている。
        columns
            .into_iter()
            .try_for_each(|c| {
                tx.execute(
                    "
                INSERT OR REPLACE INTO draft_template_schedule_and_train_path_mapping (
                    template_schedule_draft_id,
                    order_index,
                    kind,
                    template_train_path_id,
                    space_time_ms,
                    updated_at_unix_ms
                ) VALUES (?, ?, ?, ?, ?, ?)
                ",
                    params![
                        c.draft_id,
                        c.order_index as i64,
                        c.kind,
                        c.train_path_id,
                        c.space_time_ms as Option<i64>,
                        now_timestamp_millis(),
                    ],
                )
                .map(|_| ())
            })
            .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::DraftTemplateSchedule)))?;
    }

    tx.commit()
        .map_err(|e| internal_io_error(e, IoOp::Upsert(IoOpTarget::DraftTemplateSchedule)))?;
    Ok(())
}
