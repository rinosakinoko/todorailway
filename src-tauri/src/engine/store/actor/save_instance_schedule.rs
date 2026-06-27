use rusqlite::{params, Connection};
use todorailway_io::{IoError, IoSchedule};

/// todo: 未完成。現状は、コンフリクトしても強制上書きしています。でもこれだとactual_dataやsnapshotとの整合性がぶっ壊れるので、version管理などをしっかり実装すること。
pub(super) fn save_instance_schedule(
    conn: &mut Connection,
    schedule: IoSchedule,
) -> Result<(), IoError> {
    // バージョンアップ処理なども行うので、準備工事
    let tx = conn
        .transaction()
        .map_err(|e| IoError::SaveFailed(Box::new(e)))?;

    tx.execute(
        "
        INSERT INTO instance_schedule (
            schedule_id,
            schedule_version,
            schedule_name,
            note,
            is_archived,
            train_paths_json,
            tasks_json,
            start_time,
            updated_at

        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        ",
        params![
            schedule.id,
            schedule.version as i64,
            schedule.name,
            schedule.note,
            schedule.is_archived,
            schedule.train_paths_json,
            schedule.tasks_json,
            schedule.start_time,
            now_timestamp_millis()
        ],
    )
    .map_err(|e| IoError::SaveFailed(Box::new(e)))?;

    tx.commit().map_err(|e| IoError::SaveFailed(Box::new(e)))?;
    Ok(())
}

fn now_timestamp_millis() -> i64 {
    use chrono::Utc;
    Utc::now().timestamp_millis()
}
