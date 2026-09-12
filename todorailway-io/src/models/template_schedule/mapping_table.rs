use std::collections::HashMap;

use crate::{
    IoErrorKind, IoTemplateTrainPath, IoTemplateTrainPathOrSpaceTimeForDraftPersistence,
    IoTemplateTrainPathOrSpaceTimeForDraftRestore, IoTemplateTrainPathOrSpaceTimeForPersistence,
    IoTemplateTrainPathOrSpaceTimeForRestore,
};
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct IoTemplateScheduleAndTrainPathsMappingTableColumn {
    // schedule_idとorder_indexの組み合わせで一意に決まる
    pub template_schedule_id: String,
    pub order_index: usize,
    pub kind: String,
    pub train_path_id: Option<String>,
    pub space_time_ms: Option<i64>, // ミリ秒単位の時間
}
impl IoTemplateScheduleAndTrainPathsMappingTableColumn {
    pub fn is_train_path(&self) -> bool {
        self.kind == KIND_TRAIN_PATH
    }
}
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct IoDraftTemplateScheduleAndTrainPathsMappingTableColumn {
    // schedule_idとorder_indexの組み合わせで一意に決まる
    pub draft_id: String,
    pub order_index: usize,
    pub kind: String,
    pub train_path_id: Option<String>,
    pub space_time_ms: Option<i64>, // ミリ秒単位の時間
}
impl IoDraftTemplateScheduleAndTrainPathsMappingTableColumn {
    pub fn is_train_path(&self) -> bool {
        self.kind == KIND_TRAIN_PATH
    }
}

pub async fn try_draft_template_schedule_item_map_columns_into_restore<F>(
    columns: Vec<IoDraftTemplateScheduleAndTrainPathsMappingTableColumn>,
    template_train_paths_loader: F,
) -> Result<Vec<IoTemplateTrainPathOrSpaceTimeForDraftRestore>, IoErrorKind>
where
    F: AsyncFn(Vec<String>) -> Result<HashMap<String, Option<IoTemplateTrainPath>>, IoErrorKind>,
{
    let kinds = try_draft_temp_sche_i_map_cols_into_kinds(columns)?;

    type K = IoTemplateScheduleItemKind;
    type P = IoTemplateTrainPathOrSpaceTimeForDraftRestore;

    let train_path_ids: Vec<String> = kinds
        .iter()
        .filter_map(|kind| match kind {
            K::TemplateTrainPath(train_path_id) => Some(train_path_id.clone()),
            K::SpaceTime(_) => None,
        })
        .collect();
    let train_path_map = template_train_paths_loader(train_path_ids).await?;

    kinds
        .into_iter()
        .map(|kind| match kind {
            K::TemplateTrainPath(train_path_id) => {
                let train_path_opt = train_path_map.get(&train_path_id).cloned().unwrap_or(None);

                match train_path_opt {
                    Some(train_path) => Ok(P::TrainPath(train_path)),
                    None => Ok(P::DeletedTrainPath(train_path_id)),
                }
            }
            K::SpaceTime(duration_ms) => Ok(P::SpaceTime(duration_ms)),
        })
        .collect()
}

fn try_draft_temp_sche_i_map_cols_into_kinds(
    mut columns: Vec<IoDraftTemplateScheduleAndTrainPathsMappingTableColumn>,
) -> Result<Vec<IoTemplateScheduleItemKind>, IoErrorKind> {
    columns.sort_by_key(|c| c.order_index);
    columns
        .into_iter()
        .map(|column| {
            IoTemplateScheduleItemKind::from_db_parts(
                &column.kind,
                column.train_path_id,
                column.space_time_ms,
            )
        })
        .collect()
}

pub fn draft_template_schedule_persists_into_item_map_columns(
    persists: Vec<IoTemplateTrainPathOrSpaceTimeForDraftPersistence>,
    draft_id: &str,
) -> Vec<IoDraftTemplateScheduleAndTrainPathsMappingTableColumn> {
    type K = IoTemplateScheduleItemKind;
    type C = IoDraftTemplateScheduleAndTrainPathsMappingTableColumn;

    persists
        .into_iter()
        .enumerate()
        .map(|(order_index, persist)| {
            let kind: K = K::from(persist);
            let (kind_str, train_path_id, duration) = kind.into_db_parts();
            C {
                draft_id: draft_id.to_string(),
                order_index,
                kind: kind_str,
                train_path_id,
                space_time_ms: duration,
            }
        })
        .collect()
}

pub async fn try_template_schedule_item_map_columns_into_restore<F>(
    columns: Vec<IoTemplateScheduleAndTrainPathsMappingTableColumn>,
    template_train_paths_loader: F,
) -> Result<Vec<IoTemplateTrainPathOrSpaceTimeForRestore>, IoErrorKind>
where
    F: AsyncFn(Vec<String>) -> Result<HashMap<String, Option<IoTemplateTrainPath>>, IoErrorKind>,
{
    let kinds = try_temp_sche_i_map_cols_into_kinds(columns)?;

    type K = IoTemplateScheduleItemKind;
    type P = IoTemplateTrainPathOrSpaceTimeForRestore;

    let train_path_ids: Vec<String> = kinds
        .iter()
        .filter_map(|kind| match kind {
            K::TemplateTrainPath(train_path_id) => Some(train_path_id.clone()),
            K::SpaceTime(_) => None,
        })
        .collect();
    let train_path_map = template_train_paths_loader(train_path_ids).await?;

    kinds
        .into_iter()
        .map(|kind| match kind {
            K::TemplateTrainPath(train_path_id) => {
                let train_path_opt = train_path_map.get(&train_path_id).cloned().unwrap_or(None);

                match train_path_opt {
                    Some(train_path) => Ok(P::TrainPath(train_path)),
                    None => Ok(P::DeletedTrainPath(train_path_id)),
                }
            }
            K::SpaceTime(duration_ms) => Ok(P::SpaceTime(duration_ms)),
        })
        .collect()
}
fn try_temp_sche_i_map_cols_into_kinds(
    mut columns: Vec<IoTemplateScheduleAndTrainPathsMappingTableColumn>,
) -> Result<Vec<IoTemplateScheduleItemKind>, IoErrorKind> {
    columns.sort_by_key(|c| c.order_index);
    columns
        .into_iter()
        .map(|column| {
            IoTemplateScheduleItemKind::from_db_parts(
                &column.kind,
                column.train_path_id,
                column.space_time_ms,
            )
        })
        .collect()
}

pub fn template_schedule_persists_into_item_map_columns(
    persists: Vec<IoTemplateTrainPathOrSpaceTimeForPersistence>,
    template_schedule_id: &str,
) -> Vec<IoTemplateScheduleAndTrainPathsMappingTableColumn> {
    type K = IoTemplateScheduleItemKind;
    type C = IoTemplateScheduleAndTrainPathsMappingTableColumn;

    persists
        .into_iter()
        .enumerate()
        .map(|(order_index, persist)| {
            let kind: K = K::from(persist);
            let (kind_str, train_path_id, duration) = kind.into_db_parts();
            C {
                template_schedule_id: template_schedule_id.to_string(),
                order_index,
                kind: kind_str,
                train_path_id,
                space_time_ms: duration,
            }
        })
        .collect()
}
#[derive(Debug, Clone, Eq, PartialEq)]
enum IoTemplateScheduleItemKind {
    TemplateTrainPath(String), // TemplateTrainPathId
    SpaceTime(i64),            // ミリ秒単位の時間
}
const KIND_TRAIN_PATH: &str = "train_path";
const KIND_SPACE_TIME: &str = "space_time";
impl IoTemplateScheduleItemKind {
    /// (kind, train_path_id, duration_ms)の組み合わせに変換する
    fn into_db_parts(self) -> (String, Option<String>, Option<i64>) {
        type K = IoTemplateScheduleItemKind;
        match self {
            K::TemplateTrainPath(train_path_id) => {
                (KIND_TRAIN_PATH.to_string(), Some(train_path_id), None)
            }
            K::SpaceTime(duration_ms) => (KIND_SPACE_TIME.to_string(), None, Some(duration_ms)),
        }
    }
    fn from_db_parts(
        kind: &str,
        train_path_id: Option<String>,
        duration_ms: Option<i64>,
    ) -> Result<Self, IoErrorKind> {
        match (kind, train_path_id, duration_ms) {
            (KIND_TRAIN_PATH, Some(train_path_id), None) => {
                Ok(IoTemplateScheduleItemKind::TemplateTrainPath(train_path_id))
            }
            (KIND_SPACE_TIME, None, Some(duration_ms)) => {
                Ok(IoTemplateScheduleItemKind::SpaceTime(duration_ms))
            }
            _ => Err(IoErrorKind::BrokenDataDetected {
                source: None,
                details: Some("ScheduleItemKindのDBからの復元に失敗しました。kind, train_path_id, duration_msの組み合わせが不正です。".to_string()),
            }),
        }
    }
}

impl From<IoTemplateTrainPathOrSpaceTimeForDraftPersistence> for IoTemplateScheduleItemKind {
    fn from(value: IoTemplateTrainPathOrSpaceTimeForDraftPersistence) -> Self {
        type T = IoTemplateTrainPathOrSpaceTimeForDraftPersistence;
        match value {
            T::TrainPath(p) => Self::TemplateTrainPath(p),
            T::DeletedTrainPath(p) => Self::TemplateTrainPath(p),
            T::SpaceTime(d) => Self::SpaceTime(d),
        }
    }
}

impl From<IoTemplateTrainPathOrSpaceTimeForPersistence> for IoTemplateScheduleItemKind {
    fn from(value: IoTemplateTrainPathOrSpaceTimeForPersistence) -> Self {
        type T = IoTemplateTrainPathOrSpaceTimeForPersistence;
        match value {
            T::TrainPath(p) => Self::TemplateTrainPath(p),
            T::SpaceTime(d) => Self::SpaceTime(d),
        }
    }
}
