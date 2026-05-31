use rusqlite::{params, Connection};
use todorailway_io::{IoError, IoSchedule};

/// todo: 未完成。現状は、コンフリクトしても強制上書きしています。でもこれだとactual_dataやsnapshotとの整合性がぶっ壊れるので、version管理などをしっかり実装すること。
pub(super) fn save_instance_schedule(
    conn: &mut Connection,
    schedule: IoSchedule,
) -> Result<(), IoError> {
    // バージョンアップ処理なども行うので、準備工事
    let tx = conn.transaction().map_err(|e| IoError::Internal {
        source: Box::new(e),
    })?;

    let start_time = schedule
        .train_paths
        .iter()
        .flat_map(|path| path.timeline_elements.iter())
        .map(|elem| elem.start_time())
        .min()
        .ok_or(IoError::BrokenDataDetected {
            details: "the Schedule has no TrainPaths or a TrainPath has no TimelineElements"
                .to_string(),
            source: None,
        })?
        .timestamp_millis();

    let train_paths_json =
        serde_json::to_string(&schedule.train_paths).map_err(|e| IoError::BrokenDataDetected {
            details: format!("Failed to serialize train paths"),
            source: Some(Box::new(e)),
        })?;

    let tasks_json =
        serde_json::to_string(&schedule.tasks).map_err(|e| IoError::BrokenDataDetected {
            details: format!("Failed to serialize tasks"),
            source: Some(Box::new(e)),
        })?;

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
            schedule.id.as_uuid().to_string(),
            schedule.version.value(),
            schedule.name,
            schedule.note,
            schedule.is_archived,
            train_paths_json,
            tasks_json,
            start_time,
            now_timestamp_millis()
        ],
    )
    .map_err(|e| IoError::Internal {
        source: Box::new(e),
    })?;

    tx.commit().map_err(|e| IoError::Internal {
        source: Box::new(e),
    })?;
    Ok(())
}

fn now_timestamp_millis() -> i64 {
    use chrono::Utc;
    Utc::now().timestamp_millis()
}
