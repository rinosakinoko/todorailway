use crate::{
    IoSchedule,
    models::schedule::{
        IoDraftSchedule, IoDraftTemplateSchedule, IoDraftTemplateTrainPath, IoTemplateSchedule,
        IoTemplateTrainPath,
    },
};

pub enum SaveOpType {
    Schedule(IoSchedule),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum UpsertOpType {
    DraftSchedule(IoDraftSchedule),
    DraftTemplateSchedule(IoDraftTemplateSchedule),
    DraftTemplateTrainPath(IoDraftTemplateTrainPath),
    TemplateSchedule(IoTemplateSchedule),
    TemplateTrainPath(IoTemplateTrainPath),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DeleteOpType {
    DraftSchedule { id: String },
    DraftTemplateSchedule { id: String },
    DraftTemplateTrainPath { id: String },
    TemplateSchedule { id: String },
    TemplateTrainPath { id: String },
    Schedule { id: String },
}
