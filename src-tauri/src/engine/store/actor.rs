use chrono::Utc;
use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};
use todorailway_io::{IoError, IoErrorKind, IoOp};
use tokio::sync::mpsc;

use crate::engine::store::{message::StoreRequest, StoreCfg};

mod apply_dispatch_persistence_request;
mod archive_schedule;
mod delete;
mod helper;
mod load;
mod save;
mod upsert;
use apply_dispatch_persistence_request::*;
use archive_schedule::*;
use delete::*;
use helper::*;
use load::*;
use save::*;
use upsert::*;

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
                StoreRequest::ApplyDispatchPersistenceRequest {
                    persistence_request,
                    res_tx,
                } => {
                    let result = apply_dispatch_persistence_request(
                        &mut conn,
                        persistence_request,
                        now_timestamp_millis(),
                    );
                    let _ = res_tx.send(result);
                }
                StoreRequest::ArchiveSchedule {
                    schedule_id,
                    schedule_version,
                    res_tx,
                } => {
                    let result = archive_schedule(
                        &mut conn,
                        &schedule_id,
                        schedule_version,
                        now_timestamp_millis(),
                    );
                    let _ = res_tx.send(result);
                }
                StoreRequest::Save { op_type, res_tx } => {
                    let result = save(&mut conn, op_type);
                    let _ = res_tx.send(result);
                }
                StoreRequest::Upsert { op_type, res_tx } => {
                    let result = upsert(&mut conn, op_type);
                    let _ = res_tx.send(result);
                }
                StoreRequest::Delete { op_type, res_tx } => {
                    let result = delete(&mut conn, op_type);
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
    .map_err(|e| internal_io_error(e, IoOp::Setup))?;

    conn.execute("PRAGMA foreign_keys = ON;", [])
        .map_err(|e| internal_io_error(e, IoOp::Setup))?;

    Ok(conn)
}

fn migrate_database(conn: &mut Connection) -> Result<(), IoError> {
    let migrations = Migrations::new(vec![M::up(include_str!("./../store/sql/migration/v1.sql"))]);

    conn.execute("PRAGMA foreign_keys = ON;", [])
        .map_err(|e| internal_io_error(e, IoOp::Setup))?;

    migrations
        .to_latest(conn)
        .map_err(|e| internal_io_error(e, IoOp::Setup))?;

    Ok(())
}
