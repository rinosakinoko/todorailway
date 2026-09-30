mod draft_schedule;
mod draft_template_schedule;
mod draft_template_train_path;
mod template_schedule;
mod template_train_path;

use draft_schedule::upsert_draft_schedule;
use draft_template_train_path::upsert_draft_template_train_path;
use template_train_path::upsert_template_train_path;
use todorailway_io::{IoError, UpsertOpType};

use crate::engine::store::actor::upsert::{
    draft_template_schedule::upsert_draft_template_schedule,
    template_schedule::upsert_template_schedule,
};

pub(super) fn upsert(
    conn: &mut rusqlite::Connection,
    op_type: UpsertOpType,
) -> Result<(), IoError> {
    type T = UpsertOpType;
    match op_type {
        T::DraftSchedule(s) => upsert_draft_schedule(conn, &s),
        T::DraftTemplateTrainPath(p) => upsert_draft_template_train_path(conn, &p),
        T::TemplateTrainPath(p) => upsert_template_train_path(conn, &p),
        T::TemplateSchedule(s) => upsert_template_schedule(conn, s),
        T::DraftTemplateSchedule(s) => upsert_draft_template_schedule(conn, s),
    }
}
