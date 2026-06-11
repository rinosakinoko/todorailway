use rusqlite::{params, Connection};
use std::path::PathBuf;
use todorailway_app::{validate_schedule_from_raw, validated_schedule_to_raw};
use todorailway_contracts::{to_api_err_internal, to_api_err_io, ApiError};
use todorailway_mock::mocks::mock_1_fixed::mock_1_fixed;

const LATEST_SCHEMA_VERSION: i32 = 1;

fn get_user_version(conn: &Connection) -> rusqlite::Result<i32> {
    conn.query_row("PRAGMA user_version", [], |row| row.get(0))
}

fn set_user_version(conn: &Connection, version: i32) -> rusqlite::Result<()> {
    conn.execute(&format!("PRAGMA user_version = {version}"), [])?;
    Ok(())
}

pub(crate) fn migrate_if_needed(conn: &mut Connection) -> Result<(), ApiError> {
    let current_ver = get_user_version(conn)
        .map_err(|err| to_api_err_internal(err, "データベースのバージョン取得に失敗しました。"))?;

    if current_ver > LATEST_SCHEMA_VERSION {
        // アプリが古いけどDBが新しい場合。
        return Err(ApiError::Internal {
            message: "アプリのバージョンが古いので、アップデートしてください。".to_string(),
            details: None,
        });
    } else if current_ver == LATEST_SCHEMA_VERSION {
        return Ok(());
    };

    let tx = conn.transaction().map_err(migration_failed)?;

    // v0 -> v1のマイグレーション処理
    if current_ver < 1 {
        tx.execute_batch(include_str!("sql/v1_init.sql"))
            .map_err(migration_failed)?;
        set_user_version(&tx, 1).map_err(migration_failed)?;
    }

    // 上記と同じ要領で、将来のバージョンアップに伴うマイグレーション処理もここに追加していく。
    // 以下のようなイメージ。基本は増分。
    // v1_init.sql：テーブル作成一式
    // v2_add_meta.sql：ALTER TABLE ... ADD COLUMN ...
    // v3_create_snapshots.sql：新テーブル作成

    tx.commit().map_err(migration_failed)?;
    Ok(())
}

fn migration_failed(err: impl std::error::Error) -> ApiError {
    to_api_err_io(err, "マイグレーション処理に失敗しました。")
}

pub async fn init_database(db_file_path: PathBuf) -> Result<(), ApiError> {
    tokio::task::spawn_blocking(move || -> Result<(), ApiError> {
        let mut conn = Connection::open(db_file_path)
            .map_err(|err| to_api_err_io(err, "データベースへの接続に失敗しました。"))?;

        migrate_if_needed(&mut conn)?;

        insert_mock_data(&conn);

        Ok(())
    })
    .await
    .map_err(|join_err| {
        to_api_err_internal(
            join_err,
            "データベースの初期化中にSpawnBlockingが不正終了しました。",
        )
    })?
}

fn insert_mock_data(conn: &Connection) {
    let validated = validate_schedule_from_raw(mock_1_fixed()).unwrap();
    let (start, end) = validated.planned_time_range().start_and_end();
    let id = validated.id();
    let mock = validated_schedule_to_raw(&validated);

    let mock = serde_json::to_string(&mock).unwrap();

    let insert_result = conn.execute(
        "INSERT OR IGNORE INTO instance_schedule (id, schedule_json,planned_start_time,planned_end_time) VALUES (?1, ?2, ?3, ?4)",
        params![id.to_string(), mock, start.timestamp_millis(), end.timestamp_millis()],
    );

    println!(
        "Attempting to insert mock data with id {}: {:?}",
        id, insert_result
    );
    if insert_result == Ok(0) {
        let result =   conn.execute(
            "UPDATE instance_schedule SET schedule_json = ?2, planned_start_time = ?3, planned_end_time = ?4 WHERE id = ?1",
            params![id.to_string(), mock, start.timestamp_millis(), end.timestamp_millis()],
        )
        .map_err(|err| to_api_err_io(err, "モックデータの初期化に失敗しました。"))
        .unwrap();
        println!("mockdata セット完了。更新件数: {}", result);
    } else if let Err(e) = insert_result {
        eprintln!(
            "Error occurred while inserting mock data with id {}: {}",
            id, e
        );
    } else {
        println!("Mock data inserted or already exists.");
    };
}
