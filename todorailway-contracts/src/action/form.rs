use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::command::ActionCommand;
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ActionForm {
    // Dispatcher
    #[serde(rename_all = "camelCase")]
    InitFromNow {
        now: DateTime<Utc>,
    },
    Kill,

    // 運行系
    #[serde(rename_all = "camelCase")]
    Start {
        now: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    Next {
        now: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    Terminate {
        now: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    CompleteTask {
        task_id: Uuid,
        now: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    Delay {
        delay_minutes: u32,
        now: DateTime<Utc>,
    },

    // 再計画関連
    #[serde(rename_all = "camelCase")]
    RequestReplan {
        reason: String,
        now: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    ApplyReplan {
        now: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    DeclineReplan {
        reason: String,
        now: DateTime<Utc>,
    },
}
impl ActionForm {
    pub fn into_command(self) -> ActionCommand {
        match self {
            ActionForm::InitFromNow { now } => ActionCommand::InitFromNow { now },
            ActionForm::Kill => ActionCommand::Kill,
            ActionForm::Start { now } => ActionCommand::Start { now },
            ActionForm::Next { now } => ActionCommand::Next { now },
            ActionForm::Terminate { now } => ActionCommand::Terminate { now },
            ActionForm::CompleteTask { task_id, now } => {
                ActionCommand::CompleteTask { task_id, now }
            }
            ActionForm::Delay { delay_minutes, now } => ActionCommand::Delay { delay_minutes, now },
            ActionForm::RequestReplan { reason, now } => {
                ActionCommand::RequestReplan { reason, now }
            }
            ActionForm::ApplyReplan { now } => ActionCommand::ApplyReplan { now },
            ActionForm::DeclineReplan { reason, now } => {
                ActionCommand::DeclineReplan { reason, now }
            }
        }
    }
}
