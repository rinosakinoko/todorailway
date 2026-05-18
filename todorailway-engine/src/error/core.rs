use todorailway_core::CoreError;

use crate::error::engine::EngineError;

// Todo: とりあえずCoreErrorをEngineErrorに変換するための実装。将来的には、CoreErrorの内容を見て、適切なEngineErrorに変換するようにしたい。この実装はあくまでも仮のもの。
impl From<CoreError> for EngineError {
    fn from(core: CoreError) -> Self {
        match core {
            CoreError::ValidationError(e) => EngineError::Validation {
                details: e.to_string(),
            },
            other => EngineError::Internal {
                details: other.to_string(),
            },
        }
    }
}
