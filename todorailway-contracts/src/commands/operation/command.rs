use crate::SerializableUtc;
use chrono::{NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};
use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
pub enum OperationCommand {
    InitDispatchSession {
        schedule_id: Uuid,
    },

    EditNewTemplateSchedule {
        name: String,
        start_time: NaiveTime,
    },
    EditDraftTemplateSchedule(Uuid),
    // ReEditTemplateSchedule(Uuid),
    EditNewTemplateTrainPath {
        name: String,
        train_type: TrainType,
    },
    EditDraftTemplateTrainPath(Uuid),
    ReEditTemplateTrainPath(Uuid),
    EditNewSchedule {
        name: String,
        start_time: SerializableUtc,
    },
    EditNewScheduleFromTemplate(Uuid, NaiveDate),
    EditDraftSchedule(Uuid),
    ReEditSchedule(Uuid),
}

impl OperationCommand {
    pub fn kind_str(&self) -> &'static str {
        type C = OperationCommand;
        match self {
            C::InitDispatchSession { .. } => "initDispatchSession",
            C::EditNewTemplateSchedule { .. } => "editNewTemplateSchedule",
            C::EditDraftTemplateSchedule(_) => "editDraftTemplateSchedule",
            C::EditNewTemplateTrainPath { .. } => "editNewTemplateTrainPath",
            C::EditDraftTemplateTrainPath(_) => "editDraftTemplateTrainPath",
            C::ReEditTemplateTrainPath(_) => "reEditTemplateTrainPath",
            C::EditNewSchedule { .. } => "editNewSchedule",
            C::EditNewScheduleFromTemplate(_, _) => "editNewScheduleFromTemplate",
            C::EditDraftSchedule(_) => "editDraftSchedule",
            C::ReEditSchedule(_) => "reEditSchedule",
        }
    }
}
