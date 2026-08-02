use crate::{
    IoDraftTemplateScheduleForPersistence, IoSchedule, IoTemplateScheduleForPersistence,
    models::schedule::{IoDraftSchedule, IoDraftTemplateTrainPath, IoTemplateTrainPath},
};

pub enum SaveOpType {
    Schedule(IoSchedule),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum UpsertOpType {
    DraftSchedule(IoDraftSchedule),
    DraftTemplateSchedule(IoDraftTemplateScheduleForPersistence),
    DraftTemplateTrainPath(IoDraftTemplateTrainPath),
    TemplateSchedule(IoTemplateScheduleForPersistence),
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
