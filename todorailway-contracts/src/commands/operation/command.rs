use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
pub enum OperationCommand {
    InitDispatchSessionNextAvailable,

    EditNewTemplateSchedule,
    EditRestoreTemplateSchedule(Uuid),
    // ReEditTemplateSchedule(Uuid),
    EditNewTemplateTrainPath,
    EditRestoreTemplateTrainPath(Uuid),
    // ReEditTemplateTrainPath(Uuid),
    EditNewSchedule(DateTime<Utc>),
    EditNewScheduleFromTemplate(Uuid, NaiveDate),
    EditRestoreSchedule(Uuid),
    ReEditSchedule(Uuid),
}

impl OperationCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            OperationCommand::InitDispatchSessionNextAvailable => {
                "initDispatchSessionNextAvailable"
            }
            OperationCommand::EditNewTemplateSchedule => "editNewTemplateSchedule",
            OperationCommand::EditRestoreTemplateSchedule(_) => "editRestoreTemplateSchedule",
            OperationCommand::EditNewTemplateTrainPath => "editNewTemplateTrainPath",
            OperationCommand::EditRestoreTemplateTrainPath(_) => "editRestoreTemplateTrainPath",
            OperationCommand::EditNewSchedule(_) => "editNewSchedule",
            OperationCommand::EditNewScheduleFromTemplate(_, _) => "editNewScheduleFromTemplate",
            OperationCommand::EditRestoreSchedule(_) => "editRestoreSchedule",
            OperationCommand::ReEditSchedule(_) => "reEditSchedule",
        }
    }
}
