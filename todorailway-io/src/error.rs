use std::fmt::Display;

use thiserror::Error;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoOp {
    Upsert(IoOpTarget),
    Save(IoOpTarget),
    Load(IoOpTarget),
    Delete(IoOpTarget),
}
impl IoOp {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Upsert(_) => "Upsert",
            Self::Save(_) => "Save",
            Self::Load(_) => "Load",
            Self::Delete(_) => "Delete",
        }
    }
    pub fn target(&self) -> IoOpTarget {
        match self {
            Self::Upsert(target) => *target,
            Self::Save(target) => *target,
            Self::Load(target) => *target,
            Self::Delete(target) => *target,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoOpTarget {
    ActualData,
    Schedule,
    TemplateSchedule,
    TemplateTrainPath,
    DraftSchedule,
    DraftTemplateSchedule,
    DraftTemplateTrainPath,
}
impl IoOpTarget {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ActualData => "ActualData",
            Self::Schedule => "Schedule",
            Self::TemplateSchedule => "TemplateSchedule",
            Self::TemplateTrainPath => "TemplateTrainPath",
            Self::DraftSchedule => "DraftSchedule",
            Self::DraftTemplateSchedule => "DraftTemplateSchedule",
            Self::DraftTemplateTrainPath => "DraftTemplateTrainPath",
        }
    }
}

impl Display for IoOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}({})", self.as_str(), self.target().as_str())
    }
}
