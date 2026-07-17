use std::fmt::Display;

use thiserror::Error;

type SourceError = dyn std::error::Error + Send + Sync + 'static;

#[derive(Debug, Error)]

pub enum IoError {
    #[error("Broken data detected (details: {details})")]
    BrokenDataDetected {
        details: String,
        #[source]
        source: Option<Box<SourceError>>,
    },

    #[error("Storage format is not supported.")]
    UnsupportedStorageFormat(#[source] Box<SourceError>),

    #[error("save failed")]
    SaveFailed(#[source] Box<SourceError>),

    #[error("load failed")]
    LoadFailed(#[source] Box<SourceError>),

    #[error("Internal error")]
    Internal(#[source] Box<SourceError>),
}

#[derive(Debug, Error)]
pub struct IoErrorWithContext {
    pub op: IoOp,
    pub kind: IoErrorKind,
    #[source]
    pub source: Box<SourceError>,
}
impl Display for IoErrorWithContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "io error during {}: {}", self.op.as_str(), self.source)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoErrorKind {
    BrokenDataDetected,
    UnsupportedStorageFormat,
    UniqueConstraintViolation,
    IdNotFound,
    Internal,
}
impl IoErrorKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::BrokenDataDetected => "broken_data_detected",
            Self::UnsupportedStorageFormat => "unsupported_storage_format",
            Self::Internal => "internal",
            Self::IdNotFound => "id_not_found",
            Self::UniqueConstraintViolation => "unique_constraint_violation",
        }
    }
}
impl Display for IoErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_str().fmt(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoOp {
    UpsertActualData,
    UpsertDraftData,
    Delete,
    Save,
    Load,
    Parse,
    Serialize,
}

impl IoOp {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::UpsertActualData => "upsert_actual_data",
            Self::UpsertDraftData => "upsert_draft_data",
            Self::Delete => "delete",
            Self::Save => "save",
            Self::Load => "load",
            Self::Parse => "parse",
            Self::Serialize => "serialize",
        }
    }
}

impl Display for IoOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_str().fmt(f)
    }
}
