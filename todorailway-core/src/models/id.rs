use uuid::Uuid;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct ScheduleId(Uuid);
impl ScheduleId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct ScheduleVersionId(i64);
impl ScheduleVersionId {
    pub fn new(id: i64) -> Self {
        Self(id)
    }

    pub fn value(&self) -> i64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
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
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct TrainPathId(Uuid);
impl TrainPathId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct TimelineElementId(Uuid);
impl TimelineElementId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct TaskId(Uuid);
impl TaskId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}
