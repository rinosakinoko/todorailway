use crate::SerializableUtc;
use chrono::{NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};
use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
pub enum OperationCommand {
    InitDispatchSessionNextAvailable,

    EditNewTemplateSchedule {
        name: String,
        start_time: NaiveTime,
    },
    EditRestoreTemplateSchedule(Uuid),
    // ReEditTemplateSchedule(Uuid),
    EditNewTemplateTrainPath {
        name: String,
        train_type: TrainType,
    },
    EditRestoreTemplateTrainPath(Uuid),
    // ReEditTemplateTrainPath(Uuid),
    EditNewSchedule {
        name: String,
        start_time: SerializableUtc,
    },
    EditNewScheduleFromTemplate(Uuid, NaiveDate),
    EditRestoreSchedule(Uuid),
    ReEditSchedule(Uuid),
}

impl OperationCommand {
    pub fn kind_str(&self) -> &'static str {
        type C = OperationCommand;
        match self {
            C::InitDispatchSessionNextAvailable => "initDispatchSessionNextAvailable",
            C::EditNewTemplateSchedule { .. } => "editNewTemplateSchedule",
            C::EditRestoreTemplateSchedule(_) => "editRestoreTemplateSchedule",
            C::EditNewTemplateTrainPath { .. } => "editNewTemplateTrainPath",
            C::EditRestoreTemplateTrainPath(_) => "editRestoreTemplateTrainPath",
            C::EditNewSchedule { .. } => "editNewSchedule",
            C::EditNewScheduleFromTemplate(_, _) => "editNewScheduleFromTemplate",
            C::EditRestoreSchedule(_) => "editRestoreSchedule",
            C::ReEditSchedule(_) => "reEditSchedule",
        }
    }
}
