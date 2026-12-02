use todorailway_contracts as cont;
use todorailway_core::edit_session as core;

use crate::adapter::{
    draft_schedule_view_core_to_contract, draft_template_schedule_view_core_to_contract,
    draft_template_train_path_view_core_to_contract, schedule_warning_core_to_contract,
    template_schedule_warning_core_to_contract, template_train_path_warning_core_to_contract,
};

pub(crate) fn edit_session_info_from_inspection(
    inspection: core::DraftInspection,
) -> cont::EditSessionInfo {
    type Insp = core::DraftInspection;
    type Info = cont::EditSessionInfo;

    let available_commands = derive_available_commands(&inspection);
    match inspection {
        Insp::Schedule { view, warnings } => Info::Schedule {
            view: draft_schedule_view_core_to_contract(view),
            warnings: warnings
                .into_iter()
                .map(schedule_warning_core_to_contract)
                .collect(),
            available_commands,
        },
        Insp::TemplateSchedule { view, warnings } => Info::TemplateSchedule {
            view: draft_template_schedule_view_core_to_contract(view),
            warnings: warnings
                .into_iter()
                .map(template_schedule_warning_core_to_contract)
                .collect(),
            available_commands,
        },
        Insp::TemplateTrainPath { view, warnings } => Info::TemplateTrainPath {
            view: draft_template_train_path_view_core_to_contract(view),
            warnings: warnings
                .into_iter()
                .map(template_train_path_warning_core_to_contract)
                .collect(),
            available_commands,
        },
    }
}

fn derive_available_commands(
    inspection: &core::DraftInspection,
) -> Vec<cont::EditCommandCandidate> {
    type I = core::DraftInspection;
    type C = cont::EditCommandCandidate;

    let mut commands = match inspection {
        I::Schedule { .. } => vec![C::Schedule],
        I::TemplateSchedule { .. } => vec![C::TemplateSchedule],
        I::TemplateTrainPath { .. } => vec![C::TemplateTrainPath],
    };
    let default = vec![C::Finalize, C::TemporarilyClose];

    commands.extend(default);
    commands
}
