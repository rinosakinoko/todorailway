use std::{collections::HashMap, sync::Arc};

use chrono::{DateTime, Utc};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId};
use tokio::sync::{Mutex, MutexGuard};

use crate::{
    ActualData, DispatchSessionInitData, DispatcherSnapshot, IoError, IoSchedule, PersistOp,
    PersistenceRequest, RestoreTriplet, TimeRange, TodorailwayStore,
};

#[derive(Default, Debug)]
pub struct TentativeStore {
    instance_schedules: Arc<Mutex<HashMap<ScheduleKey, IoSchedule>>>,
    snapshot: Arc<Mutex<HashMap<ScheduleKey, Vec<DispatcherSnapshot>>>>,
    actual: Arc<Mutex<HashMap<ScheduleKey, ActualData>>>,
}
impl TentativeStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait::async_trait]
impl TodorailwayStore for TentativeStore {
    // todo: これは仮実装。とりあえず一番最初に見つかったやつを返している。最新であるとは限らない
    async fn load_dispatch_session_init_latest(
        &self,
        now: DateTime<Utc>,
    ) -> Result<DispatchSessionInitData, IoError> {
        let instance_schedules = self.instance_schedules.lock().await;
        let Some((key, schedule)) = instance_schedules.iter().next() else {
            return Ok(DispatchSessionInitData::NoSchedule);
        };

        let snapshot = self
            .snapshot
            .lock()
            .await
            .get(key)
            .and_then(|v| v.last())
            .cloned();
        let actual = self.actual.lock().await.get(key).cloned();

        match (snapshot, actual) {
            (Some(snapshot), Some(actual)) => {
                Ok(DispatchSessionInitData::Restorable(RestoreTriplet {
                    schedule: schedule.clone(),
                    snapshot,
                    actual,
                }))
            }
            _ => Ok(DispatchSessionInitData::ScheduleWithoutRestoration(
                schedule.clone(),
            )),
        }
    }

    async fn save_instance_schedule(&self, schedule: IoSchedule) -> Result<(), IoError> {
        self.instance_schedules
            .lock()
            .await
            .insert(ScheduleKey::new(schedule.id, schedule.version), schedule);
        Ok(())
    }

    async fn archive_instance_schedule(&self, schedule_key: ScheduleKey) -> Result<(), IoError> {
        self.instance_schedules.lock().await.remove(&schedule_key);
        Ok(())
    }

    async fn apply_persistence_request(&self, request: PersistenceRequest) -> Result<(), IoError> {
        let schedule_key = request.schedule_key;
        let mut actual_store = self.actual.lock().await;
        let mut snapshot_store = self.snapshot.lock().await;

        for op in request.ops {
            match op {
                PersistOp::UpsertTimelineElementActual {
                    element_id,
                    start,
                    end,
                } => {
                    upsert_timeline_element_actual(
                        &mut actual_store,
                        schedule_key,
                        element_id,
                        start,
                        end,
                    );
                }
                PersistOp::UpsertTaskCompletion {
                    task_id,
                    completed_at,
                } => {
                    upsert_task_completion(&mut actual_store, schedule_key, task_id, completed_at);
                }
                PersistOp::InsertDispatcherSnapshot(snapshot) => {
                    insert_dispatcher_snapshot(&mut snapshot_store, schedule_key, snapshot);
                }
                PersistOp::Full { snapshot, actual } => {
                    actual
                        .timeline_elements
                        .iter()
                        .for_each(|(element_id, time_range)| {
                            upsert_timeline_element_actual(
                                &mut actual_store,
                                schedule_key,
                                *element_id,
                                time_range.start,
                                time_range.end,
                            );
                        });

                    actual
                        .tasks_completed_at
                        .iter()
                        .for_each(|(task_id, completed_at)| {
                            upsert_task_completion(
                                &mut actual_store,
                                schedule_key,
                                *task_id,
                                *completed_at,
                            );
                        });

                    insert_dispatcher_snapshot(&mut snapshot_store, schedule_key, snapshot);
                }
            };
        }
        Ok(())
    }
}

fn upsert_timeline_element_actual(
    actual_store: &mut MutexGuard<'_, HashMap<ScheduleKey, ActualData>>,
    schedule_key: ScheduleKey,
    element_id: TimelineElementId,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) {
    if let Some(a) = actual_store.get_mut(&schedule_key) {
        a.timeline_elements
            .insert(element_id, TimeRange { start, end });
    } else {
        actual_store.insert(
            schedule_key,
            ActualData {
                schedule_key,
                timeline_elements: HashMap::from([(element_id, TimeRange { start, end })]),
                tasks_completed_at: HashMap::new(),
            },
        );
    }
}

fn upsert_task_completion(
    actual_store: &mut MutexGuard<'_, HashMap<ScheduleKey, ActualData>>,
    schedule_key: ScheduleKey,
    task_id: TaskId,
    completed_at: DateTime<Utc>,
) {
    if let Some(a) = actual_store.get_mut(&schedule_key) {
        a.tasks_completed_at.insert(task_id, completed_at);
    } else {
        actual_store.insert(
            schedule_key,
            ActualData {
                schedule_key,
                timeline_elements: HashMap::new(),
                tasks_completed_at: HashMap::from([(task_id, completed_at)]),
            },
        );
    }
}

fn insert_dispatcher_snapshot(
    snapshot_store: &mut MutexGuard<'_, HashMap<ScheduleKey, Vec<DispatcherSnapshot>>>,
    schedule_key: ScheduleKey,
    snapshot: DispatcherSnapshot,
) {
    if let Some(s) = snapshot_store.get_mut(&schedule_key) {
        s.push(snapshot);
    } else {
        snapshot_store.insert(schedule_key, vec![snapshot]);
    }
}
