use serde::{Deserialize, Serialize};

// ===================================
// ========== 3. Other Enum ==========
// ===================================

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum TypeName {
    LimitedExpress,
    RapidExpress,
    Express,
    SemiExpress,
    Local,
    Extra,
    Other(String),
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum SegmentStatus {
    Incompleted,
    Completed,
    Canceled,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum TaskStatus {
    Incompleted,
    Completed,
    Canceled,
}
