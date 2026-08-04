mod draft_schedule;
mod draft_template_schedule;
mod draft_template_train_path;
mod load_next_available_dispatch_session_init;
mod schedule;
mod schedule_force;
mod template_schedule;
mod template_train_path;

pub(super) use draft_schedule::*;
pub(super) use draft_template_schedule::*;
pub(super) use draft_template_train_path::*;
pub(super) use load_next_available_dispatch_session_init::*;
pub(super) use schedule::*;
pub(super) use schedule_force::*;
pub(super) use template_schedule::*;
pub(super) use template_train_path::*;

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
