use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct DraftId(Uuid);

impl DraftId {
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

#[test]
fn export_bindings() {
    let conf = ts_rs::Config::new();
    // 各構造体の export_all() を呼ぶことで、
    // 依存関係にある型も含めて一気に bindings/ フォルダへ出力されるよ

    DraftId::export_all(&conf).expect("TS bindings export failed");
}
