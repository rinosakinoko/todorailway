use crate::{
    IoSchedule,
    models::schedule::{
        IoDraftSchedule, IoDraftTemplateSchedule, IoDraftTemplateTrainPath, IoTemplateSchedule,
        IoTemplateTrainPath,
    },
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct EditPersistenceRequest {
    pub ops: Vec<EditPersistOp>,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum EditPersistOp {
    UpsertDraftSchedule(IoDraftSchedule),
    UpsertDraftTemplateSchedule(IoDraftTemplateSchedule),
    UpsertDraftTemplateTrainPath(IoDraftTemplateTrainPath),

    SaveSchedule(IoSchedule),
    UpsertTemplateSchedule(IoTemplateSchedule),
    UpsertTemplateTrainPath(IoTemplateTrainPath),

    DeleteDraftSchedule { id: String },
    DeleteDraftTemplateSchedule { id: String },
    DeleteDraftTemplateTrainPath { id: String },
}
