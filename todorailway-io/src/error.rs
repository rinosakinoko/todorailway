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

    #[error("ID not found")]
    IdNotFound {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoOp {
    UpsertActualData,
    UpsertDraftData,
    Delete,
    Save,
    Load,
}

impl IoOp {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::UpsertActualData => "upsert_actual_data",
            Self::UpsertDraftData => "upsert_draft_data",
            Self::Delete => "delete",
            Self::Save => "save",
            Self::Load => "load",
        }
    }
}

impl Display for IoOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_str().fmt(f)
    }
}
