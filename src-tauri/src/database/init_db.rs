use rusqlite::{params, Connection};
use std::path::Path;
use todorailway_contracts::{to_api_err_internal, to_api_err_io, ApiError};
use todorailway_mock::mocks::mock_1::mock_1;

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

pub async fn init_database(app_dir_path: &Path) -> Result<(), ApiError> {
    let db_path = app_dir_path.join("todorailway.db3");

    tokio::task::spawn_blocking(move || -> Result<(), ApiError> {
        let mut conn = Connection::open(db_path)
            .map_err(|err| to_api_err_io(err, "データベースへの接続に失敗しました。"))?;

        migrate_if_needed(&mut conn)?;

        let mock = mock_1();
        let mock = serde_json::to_string(&mock).unwrap();
        let insert_result = conn.execute(
            "INSERT OR IGNORE INTO instance_schedule (id, schedule) VALUES (?1, ?2)",
            params!["e466230f-428e-4305-b370-9f5314af95fb", mock],
        );

        if insert_result == Ok(0) {
            conn.execute(
                "UPDATE instance_schedule SET schedule = ?2 WHERE id = ?1",
                params!["e466230f-428e-4305-b370-9f5314af95fb", mock],
            )
            .map_err(|err| to_api_err_io(err, "モックデータの初期化に失敗しました。"))?;
        }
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
