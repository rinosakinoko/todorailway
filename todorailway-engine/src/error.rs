use std::fmt::Display;

use thiserror::Error;
use todorailway_core::{
    dispatch_session::CoreDispatchError, edit_session::CoreEditError, models::CoreModelError,
};
use todorailway_io::IoError;

#[derive(Debug, Error)]
pub struct EngineError {
    pub op: EngineOp,
    pub kind: EngineErrorKind,
    #[source]
    pub source: Box<dyn std::error::Error + Send + Sync + 'static>,
}

impl Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "engine error during {}: {}", self.op, self.source)
    }
}

// ログのラベルなのでこれは増えて大丈夫。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineOp {
    GetOperationInfo,
    DispatchInit,
    DispatchCommand,
    DispatchSaveActual,
    DispatchLoadLatest,
    EditInit,
    EditCommand,
    DataParsing,
    ScheduleDatabaseCommand,
    LoadSchedule,
    TemplateScheduleDatabaseCommand,
    LoadTemplateSchedule,
    TemplateTrainPathDatabaseCommand,
    LoadTemplateTrainPath,
    DraftScheduleDatabaseCommand,
    LoadDraftSchedule,
    DraftTemplateScheduleDatabaseCommand,
    LoadDraftTemplateSchedule,
    DraftTemplateTrainPathDatabaseCommand,
    LoadDraftTemplateTrainPath,
    LoadExecutionMetaVec,
    LoadExecution, // 必要に応じて増やす。粒度は細かくてOk.
}

impl EngineOp {
    // 変換を一箇所にまとめて表記ブレを防ぐ
    pub fn as_str(self) -> &'static str {
        match self {
            Self::GetOperationInfo => "get_operation_info",
            Self::DispatchInit => "dispatch_init",
            Self::DispatchCommand => "dispatch_command",
            Self::EditInit => "edit_init",
            Self::EditCommand => "edit_command",
            Self::DispatchSaveActual => "dispatch_save_actual",
            Self::DispatchLoadLatest => "dispatch_load_latest",
            Self::DataParsing => "data_parsing",
            Self::ScheduleDatabaseCommand => "schedule_database_command",
            Self::LoadSchedule => "load_schedule",
            Self::TemplateScheduleDatabaseCommand => "template_schedule_database_command",
            Self::LoadTemplateSchedule => "load_template_schedule",
            Self::TemplateTrainPathDatabaseCommand => "template_train_path_database_command",
            Self::LoadTemplateTrainPath => "load_template_train_path",
            Self::DraftScheduleDatabaseCommand => "draft_schedule_database_command",
            Self::LoadDraftSchedule => "load_draft_schedule",
            Self::DraftTemplateScheduleDatabaseCommand => {
                "draft_template_schedule_database_command"
            }
            Self::LoadDraftTemplateSchedule => "load_draft_template_schedule",
            Self::DraftTemplateTrainPathDatabaseCommand => {
                "draft_template_train_path_database_command"
            }
            Self::LoadDraftTemplateTrainPath => "load_draft_template_train_path",
            Self::LoadExecutionMetaVec => "load_execution_meta_vec",
            Self::LoadExecution => "load_execution",
        }
    }
}
impl Display for EngineOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_str().fmt(f)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineErrorKind {
    Validation,
    CorruptedData,
    Restore,
    InvalidOperation,
    InvariantViolated,
    SessionInitialization,
    Unimplemented,
    Io,
    Unexpected,
}

impl EngineErrorKind {
    // 変換を一箇所にまとめて表記ブレを防ぐ
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Validation => "validation",
            Self::CorruptedData => "corrupted_data",
            Self::Restore => "restore",
            Self::InvalidOperation => "invalid_operation",
            Self::InvariantViolated => "invariant_violated",
            Self::SessionInitialization => "session_initialization",
            Self::Unimplemented => "unimplemented",
            Self::Io => "io",
            Self::Unexpected => "unexpected",
        }
    }
}

impl Display for EngineErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_str().fmt(f)
    }
}

pub trait MapErrIntoEngine<T> {
    fn map_err_into_engine(self, op: EngineOp) -> Result<T, EngineError>;
}

// kindはerrorから自動で分類するようにしておく。
impl<T> MapErrIntoEngine<T> for Result<T, CoreDispatchError> {
    fn map_err_into_engine(self, op: EngineOp) -> Result<T, EngineError> {
        self.map_err(|e| {
            type E = CoreDispatchError;
            type K = EngineErrorKind;
            let kind = match &e {
                E::Restore(_) => K::Restore,
                E::Inspection(_) => K::InvalidOperation,
                E::Initization(_) => K::SessionInitialization,
                E::InvalidOperation(_) => K::InvalidOperation,
                E::InvariantViolated(_) => K::InvariantViolated,
            };
            EngineError {
                op,
                kind,
                source: Box::new(e),
            }
        })
    }
}
impl<T> MapErrIntoEngine<T> for Result<T, CoreEditError> {
    fn map_err_into_engine(self, op: EngineOp) -> Result<T, EngineError> {
        self.map_err(|e| {
            type E = CoreEditError;
            type K = EngineErrorKind;
            let kind = match &e {
                E::InvalidOperation(_) => K::InvalidOperation,
                E::Validation(_) => K::Validation,
                E::Restore(_) => K::Restore,
                E::Model(e) => match e {
                    CoreModelError::Restore(_) => K::Restore,
                    CoreModelError::DraftMutation(_) => K::InvalidOperation,
                },
            };
            EngineError {
                op,
                kind,
                source: Box::new(e),
            }
        })
    }
}

impl<T> MapErrIntoEngine<T> for Result<T, CoreModelError> {
    fn map_err_into_engine(self, op: EngineOp) -> Result<T, EngineError> {
        self.map_err(|e| EngineError {
            op,
            kind: EngineErrorKind::InvalidOperation,
            source: Box::new(e),
        })
    }
}
impl<T> MapErrIntoEngine<T> for Result<T, IoError> {
    fn map_err_into_engine(self, op: EngineOp) -> Result<T, EngineError> {
        self.map_err(|e| EngineError {
            op,
            kind: EngineErrorKind::Io,
            source: Box::new(e),
        })
    }
}

impl<T> MapErrIntoEngine<T> for Result<T, InvalidSequenceError> {
    fn map_err_into_engine(self, op: EngineOp) -> Result<T, EngineError> {
        self.map_err(|e| EngineError {
            op,
            kind: EngineErrorKind::InvalidOperation,
            source: Box::new(e),
        })
    }
}

#[derive(Debug, Error)]
pub(crate) enum InvalidSequenceError {
    #[error("Another session already exists")]
    AnotherSessionAlreadyExists,

    #[error("Session does not exist")]
    SessionDoesNotExist,

    #[error("cannot make change to database while a session exists")]
    DBMutationBlockedBySession,

    #[error("unexpected session")]
    UnexpectedSession {
        expected: &'static str,
        found: &'static str,
    },
}

impl InvalidSequenceError {
    pub(crate) fn into_engine_error(self, op: EngineOp) -> EngineError {
        EngineError {
            op,
            kind: EngineErrorKind::InvalidOperation,
            source: Box::new(self),
        }
    }
}

#[derive(Debug, Error)]
#[error("invariant violated: {details}")]
pub(crate) struct InvariantViolatedError {
    pub details: String,
    #[source]
    pub source: Option<Box<dyn std::error::Error + Send + Sync + 'static>>,
}

impl InvariantViolatedError {
    pub(crate) fn into_engine_error(self, op: EngineOp) -> EngineError {
        EngineError {
            op,
            kind: EngineErrorKind::InvariantViolated,
            source: Box::new(self),
        }
    }
}

#[derive(Debug, Error)]
#[error("other error. details: {details}")]
pub(crate) struct OtherError {
    pub details: String,
}
