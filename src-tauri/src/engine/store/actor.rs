use chrono::Utc;
use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};
use todorailway_io::IoError;
use tokio::sync::mpsc;

use crate::engine::store::{
    actor::{
        apply_persistence_request::apply_persistence_request,
        archive_instance_schedule::archive_instance_schedule,
        load_next_available_dispatch_session_init::load_next_available_dispatch_session_init,
        save_instance_schedule::save_instance_schedule,
    },
    message::StoreRequest,
    StoreCfg,
};
mod apply_persistence_request;
mod archive_instance_schedule;
mod load_next_available_dispatch_session_init;
mod save_instance_schedule;

pub(crate) struct StoreActor;
impl StoreActor {
    pub(crate) async fn run_loop(
        &mut self,
        cfg: StoreCfg,
        mut rx: mpsc::Receiver<StoreRequest>,
    ) -> Result<(), IoError> {
        let mut conn = get_connection(&cfg).inspect_err(
            |e| tracing::error!(event = "store.actor.crached", status = "error", error = ?e),
        )?;

        migrate_database(&mut conn).inspect_err(
            |e| tracing::error!(event = "store.actor.crashed",status = "error", error = ?e),
        )?;

        tracing::info!(event = "store.actor.started");

        while let Some(request) = rx.recv().await {
            match request {
                StoreRequest::LoadNextAvailableDispatchSessionInit { res_tx } => {
                    let result = load_next_available_dispatch_session_init(&conn);
                    let _ = res_tx.send(result);
                }
                StoreRequest::ApplyPersistenceRequest {
                    persistence_request,
                    res_tx,
                } => {
                    let result = apply_persistence_request(
                        &mut conn,
                        persistence_request,
                        now_timestamp_millis(),
                    );
                    let _ = res_tx.send(result);
                }
                StoreRequest::SaveInstanceSchedule { schedule, res_tx } => {
                    let result = save_instance_schedule(&mut conn, schedule);
                    let _ = res_tx.send(result);
                }
                StoreRequest::ArchiveInstanceSchedule {
                    schedule_id,
                    schedule_version,
                    res_tx,
                } => {
                    let result = archive_instance_schedule(
                        &mut conn,
                        &schedule_id,
                        schedule_version,
                        now_timestamp_millis(),
                    );
                    let _ = res_tx.send(result);
                }
            };
        }
        tracing::info!(event = "store.actor.ended", status = "success",);
        Ok(())
    }
}

fn get_connection(cfg: &StoreCfg) -> Result<Connection, IoError> {
    let conn = match cfg {
        StoreCfg::InMemory => Connection::open_in_memory(),
        StoreCfg::OnDisk {
            app_dir_path,
            db_file_name,
        } => {
            let db_file_path = app_dir_path.join(db_file_name);
            Connection::open(&db_file_path)
        }
    }
    .map_err(|e| IoError::Internal(Box::new(e)))?;

    conn.execute("PRAGMA foreign_keys = ON;", [])
        .map_err(|e| IoError::Internal(Box::new(e)))?;

    Ok(conn)
}

fn migrate_database(conn: &mut Connection) -> Result<(), IoError> {
    let migrations = Migrations::new(vec![M::up(include_str!("./../store/sql/migration/v1.sql"))]);

    conn.execute("PRAGMA foreign_keys = ON;", [])
        .map_err(|e| IoError::Internal(Box::new(e)))?;

    migrations
        .to_latest(conn)
        .map_err(|e| IoError::Internal(Box::new(e)))?;

    Ok(())
}

fn now_timestamp_millis() -> i64 {
    Utc::now().timestamp_millis()
}
