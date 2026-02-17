#[cfg(test)]
use chrono::{DateTime, Utc};
#[cfg(test)]
use uuid::Uuid;

#[cfg(test)]
use crate::models::raw::RawTrainPath;

#[cfg(test)]
#[derive(Default)]
pub struct RawScheduleBuilder {
    pub id: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub updated_at: Option<DateTime<Utc>>,
    pub train_paths: Vec<RawTrainPath>,
}

// 学習メモ：Builderパターン
// 1. まず適当なデフォルト値で初期化
// 2. 変更したいフィールドだけ変更できるメソッドを作成する
//    フィールド変更メソッドは、自分自身を所有権ごとmutで引き取って、変更後の自分を返す。
#[cfg(test)]
impl RawScheduleBuilder {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::from("Untitled"),
            note: None,
            is_archived: false,
            updated_at: None,
            train_paths: Vec::<RawTrainPath>::new(),
        }
    }
    pub fn id(mut self, id: Uuid) -> Self {
        self.id = id;
        self
    }

    pub fn name<T>(mut self, name: T) -> Self
    where
        T: Into<String>,
    {
        self.name = name.into();
        self
    }

    pub fn note<T>(mut self, note: Option<T>) -> Self
    where
        T: Into<String>,
    {
        self.note = note.map(Into::into);
        self
    }

    pub fn is_archived(mut self, is_archived: bool) -> Self {
        self.is_archived = is_archived;
        self
    }
    pub fn updated_at(mut self, updated_at: Option<DateTime<Utc>>) -> Self {
        self.updated_at = updated_at;
        self
    }

    pub fn train_paths(mut self, train_path: Vec<RawTrainPath>) -> Self {
        self.train_paths = train_path;
        self
    }
}
