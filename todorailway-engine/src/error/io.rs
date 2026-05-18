use todorailway_io::IoError;

use crate::error::engine::EngineError;

// todo: とりあえずIoErrorをEngineErrorに変換するための実装。将来的には、IoErrorの内容を見て、適切なEngineErrorに変換するようにしたい。この実装はあくまでも仮のもの。
impl From<IoError> for EngineError {
    fn from(io: IoError) -> Self {
        EngineError::Io {
            details: io.to_string(),
        }
    }
}
