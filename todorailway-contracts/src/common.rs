use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::ApiError;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/common.ts")]
#[serde(rename_all = "camelCase")]
pub enum TrainType {
    LimitedExpress,
    RapidExpress,
    Express,
    SemiExpress,
    Local,
    Extra,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/common.ts")]
#[serde(rename_all = "camelCase")]
pub enum TimelineElementStatus {
    Idle,
    Running,
    Completed,
    Canceled,
}

impl TimelineElementStatus {
    pub fn new() -> Self {
        Self::Idle
    }

    pub fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running)
    }
    pub fn is_completed(&self) -> bool {
        matches!(self, Self::Completed)
    }
    pub fn is_canceled(&self) -> bool {
        matches!(self, Self::Canceled)
    }

    pub fn transition_to_running(&mut self) -> Result<(), ApiError> {
        if self.is_completed() {
            return Err(ApiError::InvalidState {
                message: "Segment is already completed".into(),
            });
        } else if self.is_canceled() {
            return Err(ApiError::InvalidState {
                message: "Segment is canceled".into(),
            });
        }
        *self = Self::Running;
        Ok(())
    }
    pub fn transition_to_completed(&mut self) {
        *self = Self::Completed;
    }
    pub fn transition_to_canceled(&mut self) {
        *self = Self::Canceled;
    }
}
impl Default for TimelineElementStatus {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/common.ts")]
#[serde(rename_all = "camelCase")]
pub enum TaskStatus {
    Idle,
    Completed,
    Canceled,
}
impl TaskStatus {
    pub fn new() -> Self {
        Self::Idle
    }

    pub fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }
    pub fn is_completed(&self) -> bool {
        matches!(self, Self::Completed)
    }
    pub fn is_canceled(&self) -> bool {
        matches!(self, Self::Canceled)
    }

    pub fn transition_to_completed(&mut self) {
        *self = Self::Completed;
    }
    pub fn transition_to_canceled(&mut self) {
        *self = Self::Canceled;
    }
}
impl Default for TaskStatus {
    fn default() -> Self {
        Self::new()
    }
}

#[test]
fn export_bindings() {
    let conf = ts_rs::Config::new();
    // 各構造体の export_all() を呼ぶことで、
    // 依存関係にある型も含めて一気に bindings/ フォルダへ出力されるよ
    TrainType::export_all(&conf).expect("TS bindings export failed");
    TimelineElementStatus::export_all(&conf).expect("TS bindings export failed");
    TaskStatus::export_all(&conf).expect("TS bindings export failed");
}
