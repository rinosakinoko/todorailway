use todorailway_contracts as cont;
use todorailway_core::edit_session as core;

mod schedule;
mod template_schedule;
mod template_train_path;

pub(crate) use schedule::schedule_edit_command_contracts_into_core;
