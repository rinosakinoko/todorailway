use std::{collections::HashMap, sync::Arc};

use todorailway_io::{
    ActualData, ActualTaskCompletion, ActualTimelineElement, DispatchSessionInitData,
    DispatcherSnapshot, IoError, IoSchedule, PersistOp, PersistenceRequest, RestoreTriplet,
    TodorailwayStore, test_materials::cases::__paste, test_todorailway_store,
};
use tokio::sync::Mutex;

type Key = (String, u64); // (schedule_id, schedule_version)
pub struct MockStoreInMemory {
    instance_schedules: Arc<Mutex<Vec<IoSchedule>>>,
    snapshots: Arc<Mutex<Vec<DispatcherSnapshot>>>,
    actual_timelines: Arc<Mutex<HashMap<Key, Vec<ActualTimelineElement>>>>,
    actual_tasks: Arc<Mutex<HashMap<Key, Vec<ActualTaskCompletion>>>>,
}

impl MockStoreInMemory {
    pub fn new() -> Self {
        Self {
            instance_schedules: Arc::new(Mutex::new(Vec::new())),
            snapshots: Arc::new(Mutex::new(Vec::new())),
            actual_timelines: Arc::new(Mutex::new(HashMap::new())),
            actual_tasks: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

#[async_trait::async_trait]
impl TodorailwayStore for MockStoreInMemory {
    async fn apply_persistence_request(&self, request: PersistenceRequest) -> Result<(), IoError> {
        let key = (request.schedule_id.clone(), request.schedule_version);
        for op in request.ops {
            match op {
                PersistOp::InsertDispatcherSnapshot(snapshot) => {
                    self.snapshots.lock().await.push(snapshot);
                }
                PersistOp::UpsertTimelineElementActual(elem) => {
                    self.actual_timelines
                        .lock()
                        .await
                        .entry(key.clone())
                        .or_insert_with(Vec::new)
                        .push(elem);
                }
                PersistOp::UpsertTaskCompletion(task) => {
                    self.actual_tasks
                        .lock()
                        .await
                        .entry(key.clone())
                        .or_insert_with(Vec::new)
                        .push(task);
                }
                PersistOp::Full { snapshot, actual } => {
                    self.snapshots.lock().await.push(snapshot);
                    for a in actual.actuals {
                        match a {
                            todorailway_io::ActualDataKind::TimelineElement(elem) => {
                                self.actual_timelines
                                    .lock()
                                    .await
                                    .entry(key.clone())
                                    .or_insert_with(Vec::new)
                                    .push(elem);
                            }
                            todorailway_io::ActualDataKind::TaskCompletion(task) => {
                                self.actual_tasks
                                    .lock()
                                    .await
                                    .entry(key.clone())
                                    .or_insert_with(Vec::new)
                                    .push(task);
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    async fn load_next_available_dispatch_session_init(
        &self,
    ) -> Result<DispatchSessionInitData, IoError> {
        let Some(schedule) = self
            .instance_schedules
            .lock()
            .await
            .iter()
            .filter(|s| !s.is_archived)
            .min_by_key(|s| s.start_time)
            .cloned()
        else {
            return Ok(DispatchSessionInitData::NoSchedule);
        };

        let (s_id, s_ver) = (&schedule.id, schedule.version);

        let snapshot = self
            .snapshots
            .lock()
            .await
            .iter()
            .find(|s| s.schedule_id == *s_id && s.schedule_version == s_ver)
            .cloned();
        let a_timelines = self
            .actual_timelines
            .lock()
            .await
            .get(&(s_id.clone(), s_ver))
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(Into::into);

        let a_tasks = self
            .actual_tasks
            .lock()
            .await
            .get(&(s_id.clone(), s_ver))
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(Into::into);

        let mut actual_vec = vec![];
        actual_vec.extend(a_timelines);
        actual_vec.extend(a_tasks);
        let actuals_exists = !actual_vec.is_empty();

        let actual = ActualData {
            schedule_id: s_id.clone(),
            schedule_version: s_ver,
            actuals: actual_vec,
        };

        match (snapshot, actuals_exists) {
            (Some(snapshot), _) => Ok(DispatchSessionInitData::Restorable(RestoreTriplet {
                schedule,
                snapshot,
                actual,
            })),
            (None, false) => Ok(DispatchSessionInitData::ScheduleWithoutRestoration(
                schedule,
            )),
            (None, true) => Err(IoError::BrokenDataDetected {
                details: "Actual data exists without snapshot".to_string(),
                source: None,
            }),
        }
    }

    async fn save_instance_schedule(&self, schedule: IoSchedule) -> Result<(), IoError> {
        self.instance_schedules.lock().await.push(schedule);
        Ok(())
    }

    async fn archive_instance_schedule(
        &self,
        schedule_id: &str,
        schedule_version: u64,
    ) -> Result<(), IoError> {
        self.instance_schedules
            .lock()
            .await
            .iter_mut()
            .for_each(|s| {
                if s.id == schedule_id && s.version == schedule_version {
                    s.is_archived = true;
                }
            });
        Ok(())
    }
}

test_todorailway_store!(setup:  MockStoreInMemory::new);
