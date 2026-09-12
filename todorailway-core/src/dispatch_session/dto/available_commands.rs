use todorailway_types::TaskId;

pub struct AvailableCommands {
    pub kinds: Vec<AvailableCommandKind>,
}
pub enum AvailableCommandKind {
    Progress,
    CompleteTask(Vec<TaskId>),
    Close,
}
