use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::{DispatchCommand, SerializableUtc};

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DispatchCommandForm {
    Progress { now: SerializableUtc },
    TemporarilyClose {},
    Terminate {},
    CompleteTask { task_id: Uuid, now: SerializableUtc },
}

impl DispatchCommandForm {
    pub fn kind_str(&self) -> &'static str {
        DispatchCommand::from(self.clone()).kind_str()
    }
}

impl From<DispatchCommandForm> for DispatchCommand {
    fn from(form: DispatchCommandForm) -> Self {
        match form {
            DispatchCommandForm::TemporarilyClose { .. } => Self::TemporarilyClose,
            DispatchCommandForm::Progress { now } => Self::Progress { now },

            DispatchCommandForm::Terminate { .. } => Self::Terminate,
            DispatchCommandForm::CompleteTask { task_id, now } => {
                Self::CompleteTask { task_id, now }
            }
        }
    }
}
