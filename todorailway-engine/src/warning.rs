use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(
    tag = "todorailway_engine_warning_type",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
pub enum EngineWarning {
    RestorationFailedFellBackToNewSession { details: String },
}
