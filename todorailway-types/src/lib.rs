//! 境界DTOを持たない純粋型だけのクレート。coreやcontracts,app,フロントの複数階層が依存する。
//!

use std::str::FromStr;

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
const TRAIN_TYPE_LIMITED_EXPRESS: &str = "limited_express";
const TRAIN_TYPE_RAPID_EXPRESS: &str = "rapid_express";
const TRAIN_TYPE_EXPRESS: &str = "express";
const TRAIN_TYPE_SEMI_EXPRESS: &str = "semi_express";
const TRAIN_TYPE_LOCAL: &str = "local";
const TRAIN_TYPE_EXTRA: &str = "extra";
impl TrainType {
    pub fn to_str(&self) -> &'static str {
        match self {
            TrainType::LimitedExpress => TRAIN_TYPE_LIMITED_EXPRESS,
            TrainType::RapidExpress => TRAIN_TYPE_RAPID_EXPRESS,
            TrainType::Express => TRAIN_TYPE_EXPRESS,
            TrainType::SemiExpress => TRAIN_TYPE_SEMI_EXPRESS,
            TrainType::Local => TRAIN_TYPE_LOCAL,
            TrainType::Extra => TRAIN_TYPE_EXTRA,
        }
    }
}
impl FromStr for TrainType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            TRAIN_TYPE_LIMITED_EXPRESS => Ok(TrainType::LimitedExpress),
            TRAIN_TYPE_RAPID_EXPRESS => Ok(TrainType::RapidExpress),
            TRAIN_TYPE_EXPRESS => Ok(TrainType::Express),
            TRAIN_TYPE_SEMI_EXPRESS => Ok(TrainType::SemiExpress),
            TRAIN_TYPE_LOCAL => Ok(TrainType::Local),
            TRAIN_TYPE_EXTRA => Ok(TrainType::Extra),
            _ => Err(format!("Invalid TrainType: {}", s)),
        }
    }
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
