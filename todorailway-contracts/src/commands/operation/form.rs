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
    InitDispatchSession {
        schedule_id: Uuid,
    },

    EditNewTemplateSchedule {
        name: String,
        start_time: NaiveTime,
    },
    EditDraftTemplateSchedule {
        draft_id: Uuid,
    },
    // ReEditTemplateSchedule{ template_id: Uuid },
    EditNewTemplateTrainPath {
        name: String,
        train_type: TrainType,
    },
    EditDraftTemplateTrainPath {
        draft_id: Uuid,
    },
    ReEditTemplateTrainPath {
        template_id: Uuid,
    },
    EditNewSchedule {
        name: String,
        start_time: SerializableUtc,
    },
    EditNewScheduleFromTemplate {
        template_id: Uuid,
        date: NaiveDate,
    },
    EditDraftSchedule {
        draft_id: Uuid,
    },
    ReEditSchedule {
        schedule_id: Uuid,
    },
}

impl OperationCommandForm {
    pub fn kind_str(&self) -> &'static str {
        OperationCommand::from(self.clone()).kind_str()
    }
}

impl From<OperationCommandForm> for OperationCommand {
    fn from(form: OperationCommandForm) -> Self {
        type F = OperationCommandForm;
        match form {
            F::InitDispatchSession { schedule_id } => Self::InitDispatchSession { schedule_id },
            F::EditNewTemplateSchedule { name, start_time } => {
                Self::EditNewTemplateSchedule { name, start_time }
            }
            F::EditDraftTemplateSchedule { draft_id } => Self::EditDraftTemplateSchedule(draft_id),
            F::EditNewTemplateTrainPath { name, train_type } => {
                Self::EditNewTemplateTrainPath { name, train_type }
            }
            F::EditDraftTemplateTrainPath { draft_id } => {
                Self::EditDraftTemplateTrainPath(draft_id)
            }
            F::ReEditTemplateTrainPath { template_id } => {
                Self::ReEditTemplateTrainPath(template_id)
            }
            F::EditNewSchedule { name, start_time } => Self::EditNewSchedule { name, start_time },
            F::EditNewScheduleFromTemplate { template_id, date } => {
                Self::EditNewScheduleFromTemplate(template_id, date)
            }
            F::EditDraftSchedule { draft_id } => Self::EditDraftSchedule(draft_id),
            F::ReEditSchedule { schedule_id } => Self::ReEditSchedule(schedule_id),
        }
    }
}
