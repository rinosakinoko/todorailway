use todorailway_types::{
    ExecutionEventId, ScheduleExecutionId, ScheduleKey, TaskId, TimelineElementId, TrainPathId,
};

use crate::dispatch_session::train_dispatcher::{ExecutionDelta, ExecutionTimelineElementState};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ScheduleExecution {
    id: ScheduleExecutionId,
    schedule_key: ScheduleKey,
    state: ExecutionState,
    events: Vec<ExecutionEvent>,
    started_at: chrono::DateTime<chrono::Utc>,
}
impl ScheduleExecution {
    pub fn new(schedule_key: ScheduleKey, now: chrono::DateTime<chrono::Utc>) -> Self {
        Self {
            id: ScheduleExecutionId::new_v4(),
            schedule_key,
            state: ExecutionState::Running,
            events: Vec::new(),
            started_at: now,
        }
    }
    pub fn restore(
        id: ScheduleExecutionId,
        schedule_key: ScheduleKey,
        state: ExecutionState,
        events: Vec<ExecutionEvent>,
        started_at: chrono::DateTime<chrono::Utc>,
    ) -> Result<Self, !> {
        Ok(Self {
            id,
            schedule_key,
            state,
            events,
            started_at,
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
    pub fn add_event(&mut self, event: ExecutionEvent) {
        self.events.push(event);
    }

    pub fn add_event_from_delta(
        &mut self,
        delta: &ExecutionDelta,
        now: chrono::DateTime<chrono::Utc>,
    ) {
        type S = ExecutionTimelineElementState;
        match delta {
            ExecutionDelta::TimelineElement {
                train_path_id,
                element_id,
                element_state,
            } => match element_state {
                S::SegmentRunning { .. } => {
                    self.events.push(ExecutionEvent::new(
                        now,
                        ExecutionEventType::SegmentStart {
                            train_path_id: *train_path_id,
                            timeline_element_id: *element_id,
                        },
                    ));
                }
                S::BufferRunning { .. } => {
                    self.events.push(ExecutionEvent::new(
                        now,
                        ExecutionEventType::BufferStart {
                            train_path_id: *train_path_id,
                            timeline_element_id: *element_id,
                        },
                    ));
                }
                S::Finished { .. } => {
                    self.events.push(ExecutionEvent::new(
                        now,
                        ExecutionEventType::TimelineElementComplete {
                            train_path_id: *train_path_id,
                            timeline_element_id: *element_id,
                        },
                    ));
                }
            },
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Copy)]
pub enum ExecutionState {
    Running,
    Paused,
    Completed {
        finished_at: chrono::DateTime<chrono::Utc>,
    },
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
    Pause {},
    Resume {},
    Cancel {},
}
