//! 境界DTOを持たない純粋型だけのクレート。coreやcontracts,app,フロントの複数階層が依存する。
//!

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
mod id;

pub use id::*;

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq, Hash, TS)]
#[ts(export, export_to = "../../src/bindings/type.ts")]
#[serde(rename_all = "camelCase")]
pub enum TrainType {
    LimitedExpress,
    RapidExpress,
    Express,
    SemiExpress,
    Local,
    Extra,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq, Hash, TS)]
#[ts(export, export_to = "../../src/bindings/type.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum TaskStatus {
    Pending,
    Completed { completed_at: DateTime<Utc> },
    Canceled { canceled_at: DateTime<Utc> },
}

#[test]
fn export_bindings() {
    let conf = ts_rs::Config::new();
    // 各構造体の export_all() を呼ぶことで、
    // 依存関係にある型も含めて一気に bindings/ フォルダへ出力されるよ
    TrainType::export_all(&conf).expect("TS bindings export failed");
    TaskStatus::export_all(&conf).expect("TS bindings export failed");
}
