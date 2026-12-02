mod dispatch_session_init;
mod draft_schedule;
mod draft_schedule_list;
mod draft_template_schedule;
mod draft_template_schedule_list;
mod draft_template_train_path;
mod draft_template_train_path_list;
mod execution_meta_vec;
mod schedule;
mod schedule_execution_by_execution_id;
mod schedule_execution_by_schecule_id;
mod schedule_force;
mod schedule_list;
mod template_schedule;
mod template_schedule_list;
mod template_train_path;
mod template_train_path_list;

pub(super) use dispatch_session_init::*;
pub(super) use draft_schedule::*;
pub(super) use draft_schedule_list::*;
pub(super) use draft_template_schedule::*;
pub(super) use draft_template_schedule_list::*;
pub(super) use draft_template_train_path::*;
pub(super) use draft_template_train_path_list::*;
pub(super) use execution_meta_vec::*;
pub(super) use schedule::*;
pub(super) use schedule_execution_by_execution_id::*;
pub(super) use schedule_execution_by_schecule_id::*;
pub(super) use schedule_force::*;
pub(super) use schedule_list::*;
pub(super) use template_schedule::*;
pub(super) use template_schedule_list::*;
pub(super) use template_train_path::*;
pub(super) use template_train_path_list::*;

use todorailway_io::{IoError, IoErrorKind, IoOp, IoOpTarget};

fn not_found_error(target: IoOpTarget, id: &str) -> IoError {
    IoError {
        op: IoOp::Load(target),
        kind: IoErrorKind::NotFound {
            source: None,
            details: Some(format!(
                "{} with specified ID not found(id: {})",
                target.as_str(),
                id
            )),
        },
    }
}
