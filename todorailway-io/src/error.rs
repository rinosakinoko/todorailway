use std::fmt::Display;

use thiserror::Error;

use crate::{DeleteOpType, SaveOpType, UpsertOpType};

type SourceError = dyn std::error::Error + Send + Sync + 'static;

#[derive(Debug, Error)]
#[error("I/O error during {op}: {kind}")]
pub struct IoError {
    pub op: IoOp,
    pub kind: IoErrorKind,
}

#[derive(Debug, Error)]
pub enum IoErrorKind {
    #[error("Broken data detected")]
    BrokenDataDetected {
        #[source]
        source: Option<Box<SourceError>>,
        details: Option<String>,
    },

    #[error("Storage format is not supported.")]
    UnsupportedStorageFormat {
        #[source]
        source: Option<Box<SourceError>>,
        details: Option<String>,
    },

    #[error("Unique constraint violation")]
    UniqueConstraintViolation {
        #[source]
        source: Option<Box<SourceError>>,
        details: Option<String>,
    },

    #[error("Version inconsistency")]
    VersionInconsistency {
        #[source]
        source: Option<Box<SourceError>>,
        details: Option<String>,
    },

    #[error("Already archived")]
    AlreadyArchived {
        #[source]
        source: Option<Box<SourceError>>,
        details: Option<String>,
    },

    #[error("Not found")]
    NotFound {
        #[source]
        source: Option<Box<SourceError>>,
        details: Option<String>,
    },

    #[error("Internal error")]
    Internal {
        #[source]
        source: Option<Box<SourceError>>,
        details: Option<String>,
    },
}
impl IoErrorKind {
    pub fn into_error(self, op: IoOp) -> IoError {
        IoError { op, kind: self }
    }
}

pub trait IntoIoError<T> {
    fn into_error(self, op: IoOp) -> Result<T, IoError>;
}

impl<T> IntoIoError<T> for Result<T, IoErrorKind> {
    fn into_error(self, op: IoOp) -> Result<T, IoError> {
        self.map_err(|kind| kind.into_error(op))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoOp {
    Upsert(IoOpTarget),
    Save(IoOpTarget),
    Load(IoOpTarget),
    Delete(IoOpTarget),
    Persistence,
    Archive,
    Inspect,
    Setup,
}
impl IoOp {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Upsert(_) => "Upsert",
            Self::Save(_) => "Save",
            Self::Load(_) => "Load",
            Self::Delete(_) => "Delete",
            Self::Persistence => "Persistence",
            Self::Archive => "Archive",
            Self::Inspect => "Inspect",
            Self::Setup => "Setup",
        }
    }
    pub fn target(&self) -> Option<IoOpTarget> {
        match self {
            Self::Upsert(target) => Some(*target),
            Self::Save(target) => Some(*target),
            Self::Load(target) => Some(*target),
            Self::Delete(target) => Some(*target),
            _ => None,
        }
    }
}
impl From<&DeleteOpType> for IoOp {
    fn from(op_type: &DeleteOpType) -> Self {
        type D = DeleteOpType;
        type T = IoOpTarget;
        let target = match op_type {
            D::Schedule { .. } => T::Schedule,
            D::TemplateSchedule { .. } => T::TemplateSchedule,
            D::TemplateTrainPath { .. } => T::TemplateTrainPath,
            D::DraftSchedule { .. } => T::DraftSchedule,
            D::DraftTemplateSchedule { .. } => T::DraftTemplateSchedule,
            D::DraftTemplateTrainPath { .. } => T::DraftTemplateTrainPath,
        };
        Self::Delete(target)
    }
}
impl From<&SaveOpType> for IoOp {
    fn from(op_type: &SaveOpType) -> Self {
        type S = SaveOpType;
        type T = IoOpTarget;
        let target = match op_type {
            S::Schedule { .. } => T::Schedule,
        };
        Self::Save(target)
    }
}
impl From<&UpsertOpType> for IoOp {
    fn from(op_type: &UpsertOpType) -> Self {
        type U = UpsertOpType;
        type T = IoOpTarget;
        let target = match op_type {
            U::TemplateSchedule { .. } => T::TemplateSchedule,
            U::TemplateTrainPath { .. } => T::TemplateTrainPath,
            U::DraftSchedule { .. } => T::DraftSchedule,
            U::DraftTemplateSchedule { .. } => T::DraftTemplateSchedule,
            U::DraftTemplateTrainPath { .. } => T::DraftTemplateTrainPath,
        };
        Self::Upsert(target)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoOpTarget {
    ScheduleAndExecutionData,
    Execution,
    Schedule,
    TemplateSchedule,
    TemplateTrainPath,
    DraftSchedule,
    DraftTemplateSchedule,
    DraftTemplateTrainPath,
    ScheduleList,
    TemplateScheduleList,
    TemplateTrainPathList,
    DraftScheduleList,
    DraftTemplateScheduleList,
    DraftTemplateTrainPathList,
}
impl IoOpTarget {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ScheduleAndExecutionData => "ScheduleAndExecutionData",
            Self::Execution => "Execution",
            Self::Schedule => "Schedule",
            Self::TemplateSchedule => "TemplateSchedule",
            Self::TemplateTrainPath => "TemplateTrainPath",
            Self::DraftSchedule => "DraftSchedule",
            Self::DraftTemplateSchedule => "DraftTemplateSchedule",
            Self::DraftTemplateTrainPath => "DraftTemplateTrainPath",
            Self::ScheduleList => "ScheduleList",
            Self::TemplateScheduleList => "TemplateScheduleList",
            Self::TemplateTrainPathList => "TemplateTrainPathList",
            Self::DraftScheduleList => "DraftScheduleList",
            Self::DraftTemplateScheduleList => "DraftTemplateScheduleList",
            Self::DraftTemplateTrainPathList => "DraftTemplateTrainPathList",
        }
    }
}

impl Display for IoOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}({})",
            self.as_str(),
            self.target().map_or("None", |t| t.as_str())
        )
    }
}
