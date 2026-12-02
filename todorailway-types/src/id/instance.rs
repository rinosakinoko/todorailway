use std::fmt::Display;
use uuid::Uuid;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

// 学習メモ：値オブジェクトにはなるべくderiveでEq, PartialEq, Hashなどを実装しておくと、テストコードやエラーコードの実装が楽になる。
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct ScheduleExecutionId(Uuid);
impl ScheduleExecutionId {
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
impl Display for ScheduleExecutionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct ExecutionEventId(Uuid);
impl ExecutionEventId {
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
impl Display for ExecutionEventId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct ScheduleId(Uuid);
impl ScheduleId {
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
impl Display for ScheduleId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct ScheduleVersionId(u64);
impl ScheduleVersionId {
    pub fn from_value(value: u64) -> Self {
        Self(value)
    }

    pub fn value(&self) -> u64 {
        self.0
    }

    pub fn increment(self) -> Self {
        Self(self.0 + 1)
    }
}
impl Display for ScheduleVersionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl Default for ScheduleVersionId {
    fn default() -> Self {
        Self(1)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct ScheduleKey {
    schedule_id: ScheduleId,
    version: ScheduleVersionId,
}
impl ScheduleKey {
    pub fn from_id_and_version(schedule_id: ScheduleId, version: ScheduleVersionId) -> Self {
        Self {
            schedule_id,
            version,
        }
    }

    pub fn from_raw_parts(schedule_id: Uuid, version: u64) -> Self {
        Self {
            schedule_id: ScheduleId::from_uuid(schedule_id),
            version: ScheduleVersionId::from_value(version),
        }
    }

    pub fn id(&self) -> &ScheduleId {
        &self.schedule_id
    }
    pub fn uuid(&self) -> &Uuid {
        self.schedule_id.as_uuid()
    }

    pub fn version(&self) -> &ScheduleVersionId {
        &self.version
    }
    pub fn version_value(&self) -> u64 {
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
impl Default for ScheduleKey {
    fn default() -> Self {
        Self {
            schedule_id: ScheduleId::new_v4(),
            version: ScheduleVersionId::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct TrainPathId(Uuid);
impl TrainPathId {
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

impl Display for TrainPathId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct TimelineElementId(Uuid);
impl TimelineElementId {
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

impl Display for TimelineElementId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../src/bindings/id.ts")]
pub struct TaskId(Uuid);
impl TaskId {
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

impl Display for TaskId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[test]
fn export_bindings() {
    let conf = ts_rs::Config::new();
    // 各構造体の export_all() を呼ぶことで、
    // 依存関係にある型も含めて一気に bindings/ フォルダへ出力されるよ
    ScheduleId::export_all(&conf).expect("TS bindings export failed");
    ScheduleVersionId::export_all(&conf).expect("TS bindings export failed");
    ScheduleKey::export_all(&conf).expect("TS bindings export failed");
    TrainPathId::export_all(&conf).expect("TS bindings export failed");
    TimelineElementId::export_all(&conf).expect("TS bindings export failed");
    TaskId::export_all(&conf).expect("TS bindings export failed");
}
