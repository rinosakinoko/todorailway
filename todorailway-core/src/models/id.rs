use std::fmt::Display;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

// 学習メモ：値オブジェクトにはなるべくderiveでEq, PartialEq, Hashなどを実装しておくと、テストコードやエラーコードの実装が楽になる。
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct DispatchSessionId(Uuid);
impl DispatchSessionId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct ScheduleId(Uuid);
impl ScheduleId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct ScheduleVersionId(i64);
impl ScheduleVersionId {
    pub fn new(id: i64) -> Self {
        Self(id)
    }

    pub fn value(&self) -> i64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct TrainPathId(Uuid);
impl TrainPathId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct TimelineElementId(Uuid);
impl TimelineElementId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct TaskId(Uuid);
impl TaskId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}
