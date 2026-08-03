use std::{collections::HashMap, sync::Arc};

use todorailway_io::{
    ActualData, ActualTaskCompletion, ActualTimelineElement, DeleteOpType, DispatchPersistOp,
    DispatchPersistenceRequest, DispatchSessionInitData, DispatcherSnapshot, IoDraftSchedule,
    IoDraftTemplateScheduleForRestore, IoDraftTemplateTrainPath, IoError, IoErrorKind, IoOp,
    IoOpTarget, IoSchedule, IoTemplateScheduleForRestore, IoTemplateTrainPath, RestoreTriplet,
    SaveOpType, TodorailwayStore, UpsertOpType, test_materials::cases::__paste,
    test_todorailway_store,
};
use tokio::sync::{Mutex, MutexGuard};

type Key = (String, u64); // (schedule_id, schedule_version)
type AMVec<T> = Arc<Mutex<Vec<T>>>;
type AMHashMap<K, V> = Arc<Mutex<HashMap<K, V>>>;
fn new_am_vec<T>() -> AMVec<T> {
    Arc::new(Mutex::new(Vec::new()))
}
fn new_am_hashmap<K, V>() -> AMHashMap<K, V> {
    Arc::new(Mutex::new(HashMap::new()))
}
pub struct MockStoreInMemory {
    instance_schedules: AMVec<IoSchedule>,
    template_schedules: AMVec<IoTemplateScheduleForRestore>,
    template_train_paths: AMVec<IoTemplateTrainPath>,

    draft_schedules: AMVec<IoDraftSchedule>,
    draft_template_schedules: AMVec<IoDraftTemplateScheduleForRestore>,
    draft_template_train_paths: AMVec<IoDraftTemplateTrainPath>,

    snapshots: AMVec<DispatcherSnapshot>,
    actual_timelines: AMHashMap<Key, Vec<ActualTimelineElement>>,
    actual_tasks: AMHashMap<Key, Vec<ActualTaskCompletion>>,
}

impl MockStoreInMemory {
    pub fn new() -> Self {
        Self {
            instance_schedules: new_am_vec(),
            template_schedules: new_am_vec(),
            template_train_paths: new_am_vec(),
            draft_schedules: new_am_vec(),
            draft_template_schedules: new_am_vec(),
            draft_template_train_paths: new_am_vec(),
            snapshots: new_am_vec(),
            actual_timelines: new_am_hashmap(),
            actual_tasks: new_am_hashmap(),
        }
    }
}

#[async_trait::async_trait]
impl TodorailwayStore for MockStoreInMemory {
    async fn apply_dispatch_persistence_request(
        &self,
        request: DispatchPersistenceRequest,
    ) -> Result<(), IoError> {
        let key = (request.schedule_id.clone(), request.schedule_version);
        type O = DispatchPersistOp;
        for op in request.ops {
            match op {
                O::InsertDispatcherSnapshot(snapshot) => {
                    self.snapshots.lock().await.push(snapshot);
                }
                O::UpsertTimelineElementActual(elem) => {
                    self.actual_timelines
                        .lock()
                        .await
                        .entry(key.clone())
                        .or_insert_with(Vec::new)
                        .push(elem);
                }
                O::UpsertTaskCompletion(task) => {
                    self.actual_tasks
                        .lock()
                        .await
                        .entry(key.clone())
                        .or_insert_with(Vec::new)
                        .push(task);
                }
                O::Full { snapshot, actual } => {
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

    async fn schedule_is_editing(&self, schedule_id: &str) -> Result<bool, IoError> {
        let lock = self.draft_schedules.lock().await;
        let is_editing = lock.iter().any(|s| s.id == schedule_id);
        Ok(is_editing)
    }

    async fn save(&self, op: SaveOpType) -> Result<(), IoError> {
        type O = SaveOpType;
        match op {
            O::Schedule(schedule) => {
                let mut lock = self.instance_schedules.lock().await;

                let save_key = (&schedule.id, schedule.version);
                let already_exists = lock.iter().any(|s| (&s.id, s.version) == save_key);

                let version_is_latest = lock
                    .iter()
                    .filter(|s| s.id == schedule.id)
                    .map(|s| s.version)
                    .max()
                    .is_none_or(|max_ver| schedule.version > max_ver);

                let already_archived = lock
                    .iter()
                    .filter(|s| s.id == schedule.id)
                    .max_by_key(|s| s.version)
                    .is_some_and(|s| s.is_archived);

                if already_exists {
                    return Err(IoError {
                        op: IoOp::Save(IoOpTarget::Schedule),
                        kind: IoErrorKind::UniqueConstraintViolation {
                            source: None,
                            details: Some("Schedule already exists".to_string()),
                        },
                    });
                } else if !version_is_latest {
                    return Err(IoError {
                        op: IoOp::Save(IoOpTarget::Schedule),
                        kind: IoErrorKind::VersionInconsistency {
                            source: None,
                            details: Some("Schedule version is not the latest".to_string()),
                        },
                    });
                } else if already_archived {
                    return Err(IoError {
                        op: IoOp::Save(IoOpTarget::Schedule),
                        kind: IoErrorKind::AlreadyArchived {
                            source: None,
                            details: Some(format!(
                                "Schedule is already archived so, cannot save new version. id: {}, version: {}",
                                schedule.id, schedule.version
                            )),
                        },
                    });
                } else {
                    lock.iter_mut()
                        .filter(|s| s.id == schedule.id)
                        .for_each(|s| s.is_archived = true);
                    lock.push(schedule);
                }
            }
        };
        Ok(())
    }

    async fn upsert(&self, op: UpsertOpType) -> Result<(), IoError> {
        type O = UpsertOpType;
        match op {
            O::TemplateSchedule(template_schedule) => {
                upsert(
                    self.template_schedules.lock().await,
                    template_schedule,
                    |s| &s.id,
                );
            }
            O::TemplateTrainPath(template_train_path) => {
                upsert(
                    self.template_train_paths.lock().await,
                    template_train_path,
                    |s| &s.id,
                );
            }
            O::DraftSchedule(draft_schedule) => {
                upsert(self.draft_schedules.lock().await, draft_schedule, |s| &s.id);
            }
            O::DraftTemplateSchedule(draft_template_schedule) => {
                upsert(
                    self.draft_template_schedules.lock().await,
                    draft_template_schedule,
                    |s| &s.id,
                );
            }
            O::DraftTemplateTrainPath(draft_template_train_path) => {
                upsert(
                    self.draft_template_train_paths.lock().await,
                    draft_template_train_path,
                    |s| &s.id,
                );
            }
        };
        Ok(())
    }

    async fn delete(&self, op: DeleteOpType) -> Result<(), IoError> {
        type O = DeleteOpType;
        match op {
            O::DraftSchedule { id } => {
                let lock = self.draft_schedules.lock().await;
                let target = IoOpTarget::DraftSchedule;
                delete(lock, &id, |s| &s.id, target)
            }
            O::DraftTemplateSchedule { id } => {
                let lock = self.draft_template_schedules.lock().await;
                let target = IoOpTarget::DraftTemplateSchedule;
                delete(lock, &id, |s| &s.id, target)
            }
            O::DraftTemplateTrainPath { id } => {
                let lock = self.draft_template_train_paths.lock().await;
                let target = IoOpTarget::DraftTemplateTrainPath;
                delete(lock, &id, |s| &s.id, target)
            }
            O::TemplateSchedule { id } => {
                let lock = self.template_schedules.lock().await;
                let target = IoOpTarget::TemplateSchedule;
                delete(lock, &id, |s| &s.id, target)
            }
            O::TemplateTrainPath { id } => {
                let lock = self.template_train_paths.lock().await;
                let target = IoOpTarget::TemplateTrainPath;
                delete(lock, &id, |s| &s.id, target)
            }
            O::Schedule { id } => {
                let lock = self.instance_schedules.lock().await;
                let target = IoOpTarget::Schedule;
                delete(lock, &id, |s| &s.id, target)
            }
        }
    }

    async fn load_next_available_dispatch_session_init(
        &self,
    ) -> Result<DispatchSessionInitData, IoError> {
        let Some(schedule) = clone_amvec(&self.instance_schedules)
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
            .clone()
            .iter()
            .find(|s| s.schedule_id == *s_id && s.schedule_version == s_ver)
            .cloned();
        let a_timelines = self
            .actual_timelines
            .lock()
            .await
            .clone()
            .get(&(s_id.clone(), s_ver))
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .map(Into::into);

        let a_tasks = self
            .actual_tasks
            .lock()
            .await
            .clone()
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

            (None, true) => Err(IoErrorKind::BrokenDataDetected {
                source: None,
                details: Some("Actual data exists without snapshot".to_string()),
            }
            .into_error(IoOp::Load(IoOpTarget::ActualData))),
        }
    }

    async fn archive_schedule(
        &self,
        schedule_id: &str,
        schedule_version: Option<u64>,
    ) -> Result<(), IoError> {
        let mut lock = self.instance_schedules.lock().await;
        let iter = lock.iter_mut();

        if let Some(ver) = schedule_version {
            for s in iter {
                if s.id == schedule_id && s.version == ver {
                    s.is_archived = true;
                }
            }
        } else {
            for s in iter {
                if s.id == schedule_id {
                    s.is_archived = true;
                }
            }
        }
        Ok(())
    }

    async fn load_schedule(&self, schedule_id: &str) -> Result<IoSchedule, IoError> {
        let mut vec = clone_amvec(&self.instance_schedules).await;
        vec.retain(|s| s.id == schedule_id);
        vec.sort_by_key(|s| s.version);
        let schedule = vec.last().cloned();

        match schedule {
            Some(s) if !s.is_archived => Ok(s),
            Some(_) => Err(IoError {
                op: IoOp::Load(IoOpTarget::Schedule),
                kind: IoErrorKind::AlreadyArchived {
                    source: None,
                    details: None,
                },
            }),
            None => Err(IoErrorKind::NotFound {
                source: None,
                details: Some(format!("Schedule with id {} not found", schedule_id)),
            }
            .into_error(IoOp::Load(IoOpTarget::Schedule))),
        }
    }

    async fn load_schedule_force(
        &self,
        schedule_id: &str,
        version: Option<u64>,
    ) -> Result<IoSchedule, IoError> {
        let mut vec = clone_amvec(&self.instance_schedules).await;
        vec.retain(|s| s.id == schedule_id);
        vec.sort_by_key(|s| s.version);

        if let Some(ver) = version {
            vec.retain(|s| s.version == ver);
        };

        let schedule = vec.last().cloned();

        match schedule {
            Some(s) => Ok(s),
            None => Err(IoErrorKind::NotFound {
                source: None,
                details: Some(format!(
                    "Schedule with id:{}, version:{:?} not found",
                    schedule_id, version
                )),
            }
            .into_error(IoOp::Load(IoOpTarget::Schedule))),
        }
    }

    async fn load_template_schedule(
        &self,
        schedule_id: &str,
    ) -> Result<IoTemplateScheduleForRestore, IoError> {
        let vec = clone_amvec(&self.template_schedules).await;
        let target = IoOpTarget::TemplateSchedule;
        load(vec, schedule_id, |s| &s.id, target)
    }

    async fn load_template_train_path(
        &self,
        train_id: &str,
    ) -> Result<IoTemplateTrainPath, IoError> {
        let vec = clone_amvec(&self.template_train_paths).await;
        let target = IoOpTarget::TemplateTrainPath;
        load(vec, train_id, |s| &s.id, target)
    }

    async fn load_draft_schedule(&self, schedule_id: &str) -> Result<IoDraftSchedule, IoError> {
        let vec = clone_amvec(&self.draft_schedules).await;
        let target = IoOpTarget::DraftSchedule;
        load(vec, schedule_id, |s| &s.id, target)
    }

    async fn load_draft_template_schedule(
        &self,
        schedule_id: &str,
    ) -> Result<IoDraftTemplateScheduleForRestore, IoError> {
        let vec = clone_amvec(&self.draft_template_schedules).await;
        let target = IoOpTarget::DraftTemplateSchedule;
        load(vec, schedule_id, |s| &s.id, target)
    }

    async fn load_draft_template_train_path(
        &self,
        train_id: &str,
    ) -> Result<IoDraftTemplateTrainPath, IoError> {
        let vec = clone_amvec(&self.draft_template_train_paths).await;
        let target = IoOpTarget::DraftTemplateTrainPath;
        load(vec, train_id, |s| &s.id, target)
    }
}

fn upsert<T, F>(mut lock: MutexGuard<'_, Vec<T>>, item: T, get_id: F)
where
    F: Fn(&T) -> &str,
{
    let id = get_id(&item);
    lock.retain(|s| get_id(s) != id);
    lock.push(item);
}

fn delete<T, F>(
    mut lock: MutexGuard<'_, Vec<T>>,
    id: &str,
    get_id: F,
    target: IoOpTarget,
) -> Result<(), IoError>
where
    F: Fn(&T) -> &str,
{
    let prev_len = lock.len();
    lock.retain(|s| get_id(s) != id);
    if lock.len() == prev_len {
        return Err(IoErrorKind::NotFound {
            source: None,
            details: Some(format!("{} with id {} not found", target.as_str(), id)),
        }
        .into_error(IoOp::Delete(target)));
    };
    Ok(())
}

fn load<T, F>(vec: Vec<T>, id: &str, get_id: F, target: IoOpTarget) -> Result<T, IoError>
where
    T: Clone,
    F: Fn(&T) -> &str,
{
    let item = vec.iter().find(|s| get_id(s) == id).cloned();
    match item {
        Some(s) => Ok(s),
        None => Err(IoErrorKind::NotFound {
            source: None,
            details: Some(format!("{} with id {} not found", target.as_str(), id)),
        }
        .into_error(IoOp::Load(target))),
    }
}

async fn clone_amvec<T: Clone>(am_vec: &AMVec<T>) -> Vec<T> {
    am_vec.as_ref().lock().await.clone()
}

test_todorailway_store!(setup:  MockStoreInMemory::new);
