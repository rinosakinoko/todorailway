//! 境界DTOを持たない純粋型だけのクレート。coreやcontracts,app,フロントの複数階層が依存する。

use serde::{Deserialize, Serialize};
use ts_rs::TS;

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

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/common.ts")]
#[serde(rename_all = "camelCase")]
pub enum TaskStatus {
    Idle,
    Completed,
    Canceled,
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
