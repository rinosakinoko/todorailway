use todorailway_io::{DeleteOpType, IoError};

use crate::engine::store::actor::delete::{
    draft_schedule::delete_draft_schedule, draft_template_schedule::delete_draft_template_schedule,
    draft_template_train_path::delete_draft_template_train_path, schedule::delete_schedule,
    template_schedule::delete_template_schedule, template_train_path::delete_template_train_path,
};

mod draft_schedule;
mod draft_template_schedule;
mod draft_template_train_path;
mod schedule;
mod template_schedule;
mod template_train_path;
pub(super) fn delete(
    conn: &mut rusqlite::Connection,
    op_type: DeleteOpType,
) -> Result<(), IoError> {
    type T = DeleteOpType;
    match op_type {
        T::DraftSchedule { id } => delete_draft_schedule(conn, &id),
        T::DraftTemplateTrainPath { id } => delete_draft_template_train_path(conn, &id),
        T::TemplateTrainPath { id } => delete_template_train_path(conn, &id),
        T::TemplateSchedule { id } => delete_template_schedule(conn, &id),
        T::DraftTemplateSchedule { id } => delete_draft_template_schedule(conn, &id),
        T::Schedule { id } => delete_schedule(conn, &id),
    }
}
