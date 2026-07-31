use todorailway_core::edit_session as core;
use todorailway_io as io;

mod schedule;
mod template_schedule;
mod template_train_path;
pub(crate) use schedule::{try_io_schedule_into_mapping, try_schedule_mapping_into_io};
pub(crate) use template_train_path::try_template_train_path_io_into_mapping;
