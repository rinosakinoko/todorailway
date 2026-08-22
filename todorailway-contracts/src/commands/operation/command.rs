use crate::SerializableUtc;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
pub enum OperationCommand {
    InitDispatchSessionNextAvailable,

    EditNewTemplateSchedule,
    EditRestoreTemplateSchedule(Uuid),
    // ReEditTemplateSchedule(Uuid),
    EditNewTemplateTrainPath,
    EditRestoreTemplateTrainPath(Uuid),
    // ReEditTemplateTrainPath(Uuid),
    EditNewSchedule(SerializableUtc),
    EditNewScheduleFromTemplate(Uuid, NaiveDate),
    EditRestoreSchedule(Uuid),
    ReEditSchedule(Uuid),
}

impl OperationCommand {
    pub fn kind_str(&self) -> &'static str {
        type C = OperationCommand;
        match self {
            C::InitDispatchSessionNextAvailable => "initDispatchSessionNextAvailable",
            C::EditNewTemplateSchedule => "editNewTemplateSchedule",
            C::EditRestoreTemplateSchedule(_) => "editRestoreTemplateSchedule",
            C::EditNewTemplateTrainPath => "editNewTemplateTrainPath",
            C::EditRestoreTemplateTrainPath(_) => "editRestoreTemplateTrainPath",
            C::EditNewSchedule(_) => "editNewSchedule",
            C::EditNewScheduleFromTemplate(_, _) => "editNewScheduleFromTemplate",
            C::EditRestoreSchedule(_) => "editRestoreSchedule",
            C::ReEditSchedule(_) => "reEditSchedule",
        }
    }
}
