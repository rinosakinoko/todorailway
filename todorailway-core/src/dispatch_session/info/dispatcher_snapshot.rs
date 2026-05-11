use chrono::{DateTime, Utc};

use crate::id::{ScheduleKey, TimelineElementId, TrainPathId};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct DispatcherSnapshot {
    schedule_key: ScheduleKey,
    status: DispatcherStatus,
}

impl DispatcherSnapshot {
    pub fn new(schedule_key: ScheduleKey, status: DispatcherStatus) -> Self {
        Self {
            schedule_key,
            status,
        }
    }

    pub fn schedule_key(&self) -> &ScheduleKey {
        &self.schedule_key
    }

    pub fn status(&self) -> &DispatcherStatus {
        &self.status
    }
}

// ToDo: Core改修後、BeforeDepature(初期化直後)とLayover(TrainPathの切り替え待ち)の区別をDispatcherの内部状態と合わせて行うこと。BeforeDepatureを複数の異なる文脈で用いているため内部の状態分岐がだいぶ複雑になっている。
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum DispatcherStatus {
    BeforeDepature {
        next_train_path_id: TrainPathId,
    },
    Running {
        current_train_path_id: TrainPathId,
        current_timeline_element_id: TimelineElementId,
        current_element_start: DateTime<Utc>,
    },
    Finished,
}
