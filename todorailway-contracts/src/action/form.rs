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
    InitFromJson {
        json: String,
    },
    InitFromNow {
        now: DateTime<Utc>,
    },
    Kill,

    // 運行中
    Start {
        now: DateTime<Utc>,
    },
    End {
        now: DateTime<Utc>,
    },
    CompleteTask {
        task_id: Uuid,
        now: DateTime<Utc>,
    },
    Delay {
        delay_minutes: u32,
        now: DateTime<Utc>,
    },

    // 再計画関連
    RequestReplan {
        reason: String,
        now: DateTime<Utc>,
    },
    ApplyReplan {
        now: DateTime<Utc>,
    },
    DeclineReplan {
        reason: String,
        now: DateTime<Utc>,
    },
}
impl ActionForm {
    pub fn into_command(self) -> ActionCommand {
        match self {
            ActionForm::InitFromJson { json } => ActionCommand::InitFromJson { json },
            ActionForm::InitFromNow { now } => ActionCommand::InitFromNow { now },
            ActionForm::Kill => ActionCommand::Kill,
            ActionForm::Start { now } => ActionCommand::Start { now },
            ActionForm::End { now } => ActionCommand::End { now },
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
