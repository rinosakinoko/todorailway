use todorailway_types::{
    ExecutionEventId, ScheduleExecutionId, ScheduleKey, TaskId, TimelineElementId, TrainPathId,
};

use crate::dispatch_session::error::InvalidOperationError;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ScheduleExecution {
    id: ScheduleExecutionId,
    schedule_key: ScheduleKey,
    state: ExecutionState,
    events: Vec<ExecutionEvent>,
    started_at: chrono::DateTime<chrono::Utc>,
    finished_at: Option<chrono::DateTime<chrono::Utc>>,
}
impl ScheduleExecution {
    pub fn new(schedule_key: ScheduleKey, now: chrono::DateTime<chrono::Utc>) -> Self {
        Self {
            id: ScheduleExecutionId::new_v4(),
            schedule_key,
            state: ExecutionState::Running,
            events: Vec::new(),
            started_at: now,
            finished_at: None,
        }
    }
    pub fn restore(
        id: ScheduleExecutionId,
        schedule_key: ScheduleKey,
        state: ExecutionState,
        events: Vec<ExecutionEvent>,
        started_at: chrono::DateTime<chrono::Utc>,
        finished_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<Self, !> {
        Ok(Self {
            id,
            schedule_key,
            state,
            events,
            started_at,
            finished_at,
        })
    }

    pub fn id(&self) -> ScheduleExecutionId {
        self.id
    }
    pub fn schedule_key(&self) -> ScheduleKey {
        self.schedule_key
    }
    pub fn state(&self) -> ExecutionState {
        self.state
    }
    pub fn events(&self) -> impl Iterator<Item = &ExecutionEvent> {
        self.events.iter()
    }
    pub fn started_at(&self) -> chrono::DateTime<chrono::Utc> {
        self.started_at
    }
    pub fn finished_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        self.finished_at
    }
    pub fn try_add_event(&mut self, event: ExecutionEvent) -> Result<(), InvalidOperationError> {
        if matches!(
            self.state,
            ExecutionState::Completed | ExecutionState::Cancelled
        ) {
            return Err(InvalidOperationError::AlreadyFinished);
        };

        self.state = match event.event_type() {
            ExecutionEventType::Pause {} => ExecutionState::Paused,
            ExecutionEventType::Resume {} => ExecutionState::Running,
            ExecutionEventType::Finish {} => ExecutionState::Completed,
            ExecutionEventType::Cancel {} => ExecutionState::Cancelled,
            _ => self.state,
        };

        if matches!(
            self.state,
            ExecutionState::Completed | ExecutionState::Cancelled
        ) {
            self.finished_at = Some(event.occurred_at());
        }

        self.events.push(event);

        Ok(())
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Copy)]
pub enum ExecutionState {
    Running,
    Paused,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ExecutionEvent {
    id: ExecutionEventId,
    occurred_at: chrono::DateTime<chrono::Utc>,
    event_type: ExecutionEventType,
}
impl ExecutionEvent {
    pub fn new(occurred_at: chrono::DateTime<chrono::Utc>, event_type: ExecutionEventType) -> Self {
        Self {
            id: ExecutionEventId::new_v4(),
            occurred_at,
            event_type,
        }
    }
    pub fn restore(
        id: ExecutionEventId,
        occurred_at: chrono::DateTime<chrono::Utc>,
        event_type: ExecutionEventType,
    ) -> Self {
        Self {
            id,
            occurred_at,
            event_type,
        }
    }

    pub fn id(&self) -> ExecutionEventId {
        self.id
    }
    pub fn occurred_at(&self) -> chrono::DateTime<chrono::Utc> {
        self.occurred_at
    }
    pub fn event_type(&self) -> &ExecutionEventType {
        &self.event_type
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ExecutionEventType {
    SegmentStart {
        train_path_id: TrainPathId,
        timeline_element_id: TimelineElementId,
    },
    BufferStart {
        train_path_id: TrainPathId,
        timeline_element_id: TimelineElementId,
    },
    TimelineElementComplete {
        train_path_id: TrainPathId,
        timeline_element_id: TimelineElementId,
    },
    TaskComplete {
        train_path_id: TrainPathId,
        timeline_element_id: TimelineElementId,
        task_id: TaskId,
    },
    Finish {},
    Pause {},
    Resume {},
    Cancel {},
}
