use crate::OperationCommand;
use crate::SerializableUtc;
use chrono::NaiveDate;
use chrono::NaiveTime;
use serde::{Deserialize, Serialize};
use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OperationCommandForm {
    InitDispatchSessionNextAvailable,

    EditNewTemplateSchedule {
        name: String,
        start_time: NaiveTime,
    },
    EditRestoreTemplateSchedule {
        template_id: Uuid,
    },
    // ReEditTemplateSchedule{ template_id: Uuid },
    EditNewTemplateTrainPath {
        name: String,
        train_type: TrainType,
    },
    EditRestoreTemplateTrainPath {
        template_id: Uuid,
    },
    // ReEditTemplateTrainPath{ template_id: Uuid },
    EditNewSchedule {
        name: String,
        start_time: SerializableUtc,
    },
    EditNewScheduleFromTemplate {
        template_id: Uuid,
        date: NaiveDate,
    },
    EditRestoreSchedule {
        schedule_id: Uuid,
    },
    ReEditSchedule {
        schedule_id: Uuid,
    },
}

impl OperationCommandForm {
    pub fn kind_str(&self) -> &'static str {
        type F = OperationCommandForm;
        match self {
            F::InitDispatchSessionNextAvailable => "initDispatchSessionNextAvailable",
            F::EditNewTemplateSchedule { .. } => "editNewTemplateSchedule",
            F::EditRestoreTemplateSchedule { .. } => "editRestoreTemplateSchedule",
            F::EditNewTemplateTrainPath { .. } => "editNewTemplateTrainPath",
            F::EditRestoreTemplateTrainPath { .. } => "editRestoreTemplateTrainPath",
            F::EditNewSchedule { .. } => "editNewSchedule",
            F::EditNewScheduleFromTemplate { .. } => "editNewScheduleFromTemplate",
            F::EditRestoreSchedule { .. } => "editRestoreSchedule",
            F::ReEditSchedule { .. } => "reEditSchedule",
        }
    }
}

impl From<OperationCommandForm> for OperationCommand {
    fn from(form: OperationCommandForm) -> Self {
        type F = OperationCommandForm;
        match form {
            F::InitDispatchSessionNextAvailable => Self::InitDispatchSessionNextAvailable,
            F::EditNewTemplateSchedule { name, start_time } => {
                Self::EditNewTemplateSchedule { name, start_time }
            }
            F::EditRestoreTemplateSchedule { template_id } => {
                Self::EditRestoreTemplateSchedule(template_id)
            }
            F::EditNewTemplateTrainPath { name, train_type } => {
                Self::EditNewTemplateTrainPath { name, train_type }
            }
            F::EditRestoreTemplateTrainPath { template_id } => {
                Self::EditRestoreTemplateTrainPath(template_id)
            }
            F::EditNewSchedule { name, start_time } => Self::EditNewSchedule { name, start_time },
            F::EditNewScheduleFromTemplate { template_id, date } => {
                Self::EditNewScheduleFromTemplate(template_id, date)
            }
            F::EditRestoreSchedule { schedule_id } => Self::EditRestoreSchedule(schedule_id),
            F::ReEditSchedule { schedule_id } => Self::ReEditSchedule(schedule_id),
        }
    }
}
