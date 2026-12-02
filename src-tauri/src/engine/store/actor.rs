use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};
use todorailway_io::{IoError, IoOp};
use tokio::sync::{mpsc, oneshot};

use crate::engine::store::{message::StoreRequest, StoreCfg};

mod apply_dispatch_persistence_request;
mod archive_schedule;
mod delete;
mod find_draft_id_by_schedule_id;
mod find_draft_id_by_template_train_path_id;
mod helper;
mod load;
mod save;
mod upsert;
use apply_dispatch_persistence_request::*;
use archive_schedule::*;
use delete::*;
use find_draft_id_by_schedule_id::*;
use find_draft_id_by_template_train_path_id::*;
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
        let mut conn = get_connection(&cfg).inspect_err(|e| {
            tracing::error!(event = "store.actor.crashed", status = "error", error = ?e);
            #[cfg(test)]
            eprintln!("StoreActor crashed during setup: {:?}", e);
        })?;

        migrate_database(&mut conn).inspect_err(|e| {
            tracing::error!(event = "store.actor.crashed",status = "error", error = ?e);

            #[cfg(test)]
            eprintln!("StoreActor crashed during migration: {:?}", e);
        })?;

        tracing::info!(event = "store.actor.started");

        while let Some(request) = rx.recv().await {
            match request {
                StoreRequest::LoadDispatchSessionInit {
                    schedule_id,
                    res_tx,
                } => {
                    execute(|| load_dispatch_session_init(&conn, &schedule_id), res_tx);
                }
                StoreRequest::ApplyDispatchPersistenceRequest {
                    meta,
                    events,
                    res_tx,
                } => {
                    execute(
                        || {
                            apply_dispatch_persistence_request(
                                &mut conn,
                                meta,
                                events,
                                now_timestamp_millis(),
                            )
                        },
                        res_tx,
                    );
                }
                StoreRequest::ArchiveSchedule {
                    schedule_id,
                    schedule_version,
                    res_tx,
                } => {
                    execute(
                        || {
                            archive_schedule(
                                &mut conn,
                                &schedule_id,
                                schedule_version,
                                now_timestamp_millis(),
                            )
                        },
                        res_tx,
                    );
                }
                StoreRequest::FindDraftIdByScheduleId {
                    schedule_id,
                    res_tx,
                } => {
                    execute(|| find_draft_id_by_schedule_id(&conn, &schedule_id), res_tx);
                }
                StoreRequest::FindDraftIdByTemplateTrainPathId {
                    template_train_path_id,
                    res_tx,
                } => {
                    execute(
                        || find_draft_id_by_template_train_path_id(&conn, &template_train_path_id),
                        res_tx,
                    );
                }
                StoreRequest::Save { op_type, res_tx } => {
                    execute(|| save(&mut conn, op_type), res_tx);
                }
                StoreRequest::Upsert { op_type, res_tx } => {
                    execute(|| upsert(&mut conn, op_type), res_tx);
                }
                StoreRequest::Delete { op_type, res_tx } => {
                    execute(|| delete(&mut conn, op_type), res_tx);
                }

                StoreRequest::LoadSchedule {
                    schedule_id,
                    res_tx,
                } => {
                    execute(|| load_schedule(&conn, &schedule_id), res_tx);
                }
                StoreRequest::LoadScheduleForce {
                    schedule_id,
                    version,
                    res_tx,
                } => {
                    execute(|| load_schedule_force(&conn, &schedule_id, version), res_tx);
                }
                StoreRequest::LoadDraftSchedule {
                    draft_schedule_id: schedule_id,
                    res_tx,
                } => {
                    execute(|| load_draft_schedule(&conn, &schedule_id), res_tx);
                }
                StoreRequest::LoadTemplateSchedule {
                    template_schedule_id: schedule_id,
                    res_tx,
                } => {
                    execute(|| load_template_schedule(&mut conn, &schedule_id), res_tx);
                }
                StoreRequest::LoadDraftTemplateSchedule {
                    draft_template_schedule_id: schedule_id,
                    res_tx,
                } => {
                    execute(
                        || load_draft_template_schedule(&mut conn, &schedule_id),
                        res_tx,
                    );
                }
                StoreRequest::LoadTemplateTrainPath {
                    template_train_path_id: path_id,
                    res_tx,
                } => {
                    execute(|| load_template_train_path(&conn, &path_id), res_tx);
                }
                StoreRequest::LoadDraftTemplateTrainPath {
                    draft_template_train_path_id: path_id,
                    res_tx,
                } => {
                    execute(|| load_draft_template_train_path(&conn, &path_id), res_tx);
                }
                StoreRequest::LoadScheduleList { res_tx } => {
                    execute(|| load_schedule_list(&conn), res_tx);
                }
                StoreRequest::LoadTemplateScheduleList { res_tx } => {
                    execute(|| load_template_schedule_list(&conn), res_tx);
                }
                StoreRequest::LoadTemplateTrainPathList { res_tx } => {
                    execute(|| load_template_train_path_list(&conn), res_tx);
                }
                StoreRequest::LoadDraftScheduleList { res_tx } => {
                    execute(|| load_draft_schedule_list(&conn), res_tx);
                }
                StoreRequest::LoadDraftTemplateScheduleList { res_tx } => {
                    execute(|| load_draft_template_schedule_list(&conn), res_tx);
                }
                StoreRequest::LoadDraftTemplateTrainPathList { res_tx } => {
                    execute(|| load_draft_template_train_path_list(&conn), res_tx);
                }
                StoreRequest::LoadExecutionMetaVec {
                    search_start_time,
                    search_end_time,
                    res_tx,
                } => {
                    execute(
                        || load_execution_meta_vec(&conn, search_start_time, search_end_time),
                        res_tx,
                    );
                }
                StoreRequest::LoadScheduleExecutionByScheduleId {
                    schedule_id,
                    schedule_version,
                    res_tx,
                } => {
                    execute(
                        || {
                            load_schedule_execution_by_schedule_id(
                                &conn,
                                &schedule_id,
                                schedule_version,
                            )
                        },
                        res_tx,
                    );
                }
                StoreRequest::LoadScheduleExecutionByExecutionId {
                    execution_id,
                    res_tx,
                } => {
                    execute(
                        || load_schedule_execution_by_execution_id(&conn, &execution_id),
                        res_tx,
                    );
                }
            };
        }
        tracing::info!(event = "store.actor.ended", status = "success",);
        Ok(())
    }
}

fn get_connection(cfg: &StoreCfg) -> Result<Connection, IoError> {
    let conn = match cfg {
        #[cfg(test)]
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

fn execute<F, T, E>(f: F, res_tx: oneshot::Sender<E>)
where
    F: FnOnce() -> E,
    E: From<Result<T, IoError>>,
{
    let result = f();
    let _ = res_tx.send(result);
}
