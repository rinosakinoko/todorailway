//! 境界DTOを持たない純粋型だけのクレート。coreやcontracts,app,フロントの複数階層が依存する。
//!

use std::fmt::Display;
use uuid::Uuid;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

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

// 学習メモ：値オブジェクトにはなるべくderiveでEq, PartialEq, Hashなどを実装しておくと、テストコードやエラーコードの実装が楽になる。

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
#[serde(transparent)]
pub struct ScheduleId(Uuid);
impl ScheduleId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}
impl Display for ScheduleId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ScheduleId({})", self.0)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
#[serde(transparent)]
pub struct ScheduleVersionId(i64);
impl ScheduleVersionId {
    pub fn new(id: i64) -> Self {
        Self(id)
    }

    pub fn value(&self) -> i64 {
        self.0
    }
}
impl Display for ScheduleVersionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ScheduleVersionId({})", self.0)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct ScheduleKey {
    schedule_id: ScheduleId,
    version: ScheduleVersionId,
}
impl ScheduleKey {
    pub fn new(schedule_id: ScheduleId, version: ScheduleVersionId) -> Self {
        Self {
            schedule_id,
            version,
        }
    }

    pub fn from_raw_parts(schedule_id: Uuid, version: i64) -> Self {
        Self {
            schedule_id: ScheduleId::new(schedule_id),
            version: ScheduleVersionId::new(version),
        }
    }

    pub fn schedule_id(&self) -> &ScheduleId {
        &self.schedule_id
    }
    pub fn schedule_uuid(&self) -> &Uuid {
        self.schedule_id.as_uuid()
    }

    pub fn version(&self) -> &ScheduleVersionId {
        &self.version
    }
    pub fn version_value(&self) -> i64 {
        self.version.value()
    }
}
impl Display for ScheduleKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "ScheduleKey {{ schedule_id: {}, version: {} }}",
            self.schedule_id.0, self.version.0
        )
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
#[serde(transparent)]
pub struct TrainPathId(Uuid);
impl TrainPathId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Display for TrainPathId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TrainPathId({})", self.0)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
#[serde(transparent)]
pub struct TimelineElementId(Uuid);
impl TimelineElementId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Display for TimelineElementId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TimelineElementId({})", self.0)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
#[serde(transparent)]
pub struct TaskId(Uuid);
impl TaskId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

impl Display for TaskId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TaskId({})", self.0)
    }
}

#[test]
fn export_bindings() {
    let conf = ts_rs::Config::new();
    // 各構造体の export_all() を呼ぶことで、
    // 依存関係にある型も含めて一気に bindings/ フォルダへ出力されるよ
    TrainType::export_all(&conf).expect("TS bindings export failed");
    TaskStatus::export_all(&conf).expect("TS bindings export failed");
    ScheduleId::export_all(&conf).expect("TS bindings export failed");
    ScheduleVersionId::export_all(&conf).expect("TS bindings export failed");
    ScheduleKey::export_all(&conf).expect("TS bindings export failed");
    TrainPathId::export_all(&conf).expect("TS bindings export failed");
    TimelineElementId::export_all(&conf).expect("TS bindings export failed");
    TaskId::export_all(&conf).expect("TS bindings export failed");
}
