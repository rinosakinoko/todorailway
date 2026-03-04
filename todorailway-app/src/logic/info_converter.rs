use todorailway_contracts::{Action, AppInfo, DispatcherInfo, SchedueleInfo};
use todorailway_core::models::dispatcher_info::CoreDispatcherInfo;

pub fn core_info_to_contracts_info(core_info: &CoreDispatcherInfo) -> AppInfo {
    match core_info {
        CoreDispatcherInfo::Idle { schedule } => AppInfo::Idle {
            info: DispatcherInfo::Idle {
                schedule: SchedueleInfo {
                    id: schedule.id,
                    name: schedule.name.clone(),
                },
            },
            available_actions: vec![Action::Start, Action::Kill, Action::Start],
        },
        CoreDispatcherInfo::Pending {
            schedule,
            train_path,
        } => {}
        CoreDispatcherInfo::Running {
            schedule,
            train_path,
            timeline_element,
            tasks,
        } => {
            unimplemented!()
        }
    }
}
