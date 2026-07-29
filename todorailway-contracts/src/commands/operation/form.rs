use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::OperationCommand;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OperationCommandForm {
    InitDispatchSessionNextAvailable,

    EditNewTemplateSchedule,
    EditRestoreTemplateSchedule { template_id: Uuid },
    // ReEditTemplateSchedule{ template_id: Uuid },
    EditNewTemplateTrainPath,
    EditRestoreTemplateTrainPath { template_id: Uuid },
    // ReEditTemplateTrainPath{ template_id: Uuid },
    EditNewSchedule { start_time: DateTime<Utc> },
    EditNewScheduleFromTemplate { template_id: Uuid, date: NaiveDate },
    EditRestoreSchedule { schedule_id: Uuid },
    ReEditSchedule { schedule_id: Uuid },
}

impl OperationCommandForm {
    pub fn kind_str(&self) -> &'static str {
        match self {
            OperationCommandForm::InitDispatchSessionNextAvailable => {
                "initDispatchSessionNextAvailable"
            }
        }
    }
}

impl From<OperationCommandForm> for OperationCommand {
    fn from(form: OperationCommandForm) -> Self {
        match form {
            OperationCommandForm::InitDispatchSessionNextAvailable => {
                Self::InitDispatchSessionNextAvailable
            }
        }
    }
}
