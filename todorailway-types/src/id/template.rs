use std::fmt::Display;
use uuid::Uuid;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

// 学習メモ：値オブジェクトにはなるべくderiveでEq, PartialEq, Hashなどを実装しておくと、テストコードやエラーコードの実装が楽になる。

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct TemplateScheduleId(Uuid);
impl TemplateScheduleId {
    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}
impl Display for TemplateScheduleId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct TemplateTrainPathId(Uuid);
impl TemplateTrainPathId {
    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Display for TemplateTrainPathId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[test]
fn export_bindings() {
    let conf = ts_rs::Config::new();
    // 各構造体の export_all() を呼ぶことで、
    // 依存関係にある型も含めて一気に bindings/ フォルダへ出力されるよ
    TemplateScheduleId::export_all(&conf).expect("TS bindings export failed");
    TemplateTrainPathId::export_all(&conf).expect("TS bindings export failed");
}
