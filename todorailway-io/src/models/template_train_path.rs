use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoTemplateTrainPath {
    pub id: String,
    pub name: String,
    pub train_type: String,
    pub timeline_elements_json: String,
    pub cached_duration_ms: i64, // ミリ秒単位の時間
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoDraftTemplateTrainPath {
    pub template_train_path_id: String,
    pub draft_id: String,
    pub name: Option<String>,
    pub train_type: Option<String>,
    pub timeline_elements_json: String,
}
