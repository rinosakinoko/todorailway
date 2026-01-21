use rusqlite::{Connection, Result};
use std::path::Path;
/*
TODO!!
- UUIDはバックエンド側で作成すること！
*/

pub fn init_db(app_dir: &Path) -> Result<()> {
    // [Knowledge] Tauri 2.0 migration:
    // path_resolver().app_dir() is deprecated.
    // Use app.path().app_data_dir() from tauri-plugin-path instead.
    // Ref:
    let db_path = app_dir.join("data.db");
    let conn = Connection::open(&db_path)?;
    conn.execute("PRAGMA foreign_keys = ON", [])?; // 外部キー制約を有効化！！これを忘れると整合性のチェックをDBMSがやってくれないぞ！
    let setup_query = include_str!("./../../sqlite/init_db.sql");
    conn.execute_batch(setup_query)?;

    println!("Database initialized at: {:?}", &db_path);
    Ok(())
}
