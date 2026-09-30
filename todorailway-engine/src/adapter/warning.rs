use todorailway_contracts as cont;
use todorailway_core::edit_session as core;

mod schedule;
mod template_schedule;
mod template_train_path;

pub(crate) use schedule::{
    schedule_warning_core_to_contract, task_warning_core_to_contract,
    timeline_element_warning_core_to_contract, train_path_warning_core_to_contract,
};

pub(crate) use template_schedule::template_schedule_warning_core_to_contract;

pub(crate) use template_train_path::{
    template_timeline_element_warning_core_to_contract,
    template_train_path_warning_core_to_contract,
};
