use crate::models::TemplateTrainPathValidationError;

pub enum DraftTemplateTrainPathWarning {
    NotNamed,
    WithoutTrainType,
    EmptyTrainPath,
    NotNamedSegment { index: usize },
    TooLongTrainPath,
}

impl From<TemplateTrainPathValidationError> for DraftTemplateTrainPathWarning {
    fn from(error: TemplateTrainPathValidationError) -> Self {
        match error {
            TemplateTrainPathValidationError::NotNamed => Self::NotNamed,
            TemplateTrainPathValidationError::WithoutTrainType => Self::WithoutTrainType,
            TemplateTrainPathValidationError::EmptyTrainPath => Self::EmptyTrainPath,
            TemplateTrainPathValidationError::NotNamedSegment { index } => {
                Self::NotNamedSegment { index }
            }
            TemplateTrainPathValidationError::TooLongTrainPath => Self::TooLongTrainPath,
        }
    }
}
