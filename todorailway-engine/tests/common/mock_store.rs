use std::{collections::HashMap, sync::Arc};

use todorailway_io::{
    DeleteOpType, DispatchPersistOp, ExecutionEvent, ExecutionState, IntoIoError, IoDraftSchedule,
    IoDraftScheduleList, IoDraftTemplateSchedule,
    IoDraftTemplateScheduleAndTrainPathsMappingTableColumn, IoDraftTemplateScheduleForRestore,
    IoDraftTemplateScheduleList, IoDraftTemplateTrainPath, IoDraftTemplateTrainPathList, IoError,
    IoErrorKind, IoOp, IoOpTarget, IoSchedule, IoScheduleList, IoScheduleSummary,
    IoTemplateSchedule, IoTemplateScheduleAndTrainPathsMappingTableColumn,
    IoTemplateScheduleForRestore, IoTemplateScheduleList, IoTemplateTrainPath,
    IoTemplateTrainPathList, SaveOpType, ScheduleAndExecutionData,
    ScheduleExecutionPersistMetaData, ScheduleExecutionRestoreMetaData, TodorailwayStore,
    UpsertOpType, draft_template_schedule_persists_into_item_map_columns,
    template_schedule_persists_into_item_map_columns, test_todorailway_store,
    try_draft_template_schedule_item_map_columns_into_restore,
    try_template_schedule_item_map_columns_into_restore,
};
use tokio::sync::{Mutex, MutexGuard};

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
    template_schedules: AMVec<IoTemplateSchedule>,
    template_schedule_item_map:
        AMHashMap<(String, u64), IoTemplateScheduleAndTrainPathsMappingTableColumn>,
    template_train_paths: AMVec<IoTemplateTrainPath>,

    draft_schedules: AMVec<IoDraftSchedule>,
    draft_template_schedules: AMVec<IoDraftTemplateSchedule>,
    draft_template_schedule_item_map:
        AMHashMap<(String, u64), IoDraftTemplateScheduleAndTrainPathsMappingTableColumn>,
    draft_template_train_paths: AMVec<IoDraftTemplateTrainPath>,
    schedule_executions: AMVec<(ScheduleExecutionRestoreMetaData, Vec<ExecutionEvent>)>,
}

impl MockStoreInMemory {
    pub fn new() -> Self {
        Self {
            instance_schedules: new_am_vec(),
            template_schedules: new_am_vec(),
            template_schedule_item_map: new_am_hashmap(),
            template_train_paths: new_am_vec(),
            draft_schedules: new_am_vec(),
            draft_template_schedules: new_am_vec(),
            draft_template_schedule_item_map: new_am_hashmap(),
            draft_template_train_paths: new_am_vec(),
            schedule_executions: new_am_vec(),
        }
    }
}

#[async_trait::async_trait]
impl TodorailwayStore for MockStoreInMemory {
    async fn apply_dispatch_persistence_request(
        &self,
        meta: ScheduleExecutionPersistMetaData,
        events: Vec<ExecutionEvent>,
    ) -> Result<(), IoError> {
        match meta.operation {
            DispatchPersistOp::UpsertEvents => {
                let mut lock = self.schedule_executions.lock().await;
                let exec = lock.iter_mut().find(|e| {
                    e.0.execution_id == meta.execution_id
                        && e.0.schedule_id == meta.schedule_id
                        && e.0.schedule_version == meta.schedule_version
                });

                match exec {
                    Some(e) => {
                        e.1.extend(events);
                        e.0.state = meta.state;
                    }
                    None => {
                        let finished_at_unix_ms = match meta.state {
                            ExecutionState::Completed => {
                                events.iter().map(|e| e.occurred_at_unix_ms).max()
                            }
                            _ => None,
                        };
                        lock.push((
                            ScheduleExecutionRestoreMetaData {
                                execution_id: meta.execution_id,
                                schedule_id: meta.schedule_id,
                                schedule_version: meta.schedule_version,
                                state: meta.state,
                                started_at_unix_ms: meta.started_at_unix_ms,
                                finished_at_unix_ms,
                            },
                            events,
                        ));
                    }
                }
            }
            DispatchPersistOp::OverwriteAllEvents => {
                let mut lock = self.schedule_executions.lock().await;
                lock.retain(|e| {
                    !(e.0.execution_id == meta.execution_id
                        && e.0.schedule_id == meta.schedule_id
                        && e.0.schedule_version == meta.schedule_version)
                });
                let finished_at_unix_ms = match meta.state {
                    ExecutionState::Completed => events.iter().map(|e| e.occurred_at_unix_ms).max(),
                    _ => None,
                };
                lock.push((
                    ScheduleExecutionRestoreMetaData {
                        execution_id: meta.execution_id,
                        schedule_id: meta.schedule_id,
                        schedule_version: meta.schedule_version,
                        state: meta.state,
                        started_at_unix_ms: meta.started_at_unix_ms,
                        finished_at_unix_ms,
                    },
                    events,
                ));
            }
        }
        Ok(())
    }
    async fn find_draft_id_by_schedule_id(
        &self,
        schedule_id: &str,
    ) -> Result<Option<String>, IoError> {
        let lock = self.draft_schedules.lock().await;
        let draft_id = lock
            .iter()
            .find(|s| s.id_source == schedule_id)
            .map(|s| s.draft_id.clone());
        Ok(draft_id)
    }

    async fn find_draft_id_by_template_train_path_id(
        &self,
        template_train_path_id: &str,
    ) -> Result<Option<String>, IoError> {
        let lock = self.draft_template_train_paths.lock().await;
        let draft_id = lock
            .iter()
            .find(|s| s.id_source == template_train_path_id)
            .map(|s| s.draft_id.clone());
        Ok(draft_id)
    }

    async fn save(&self, op: SaveOpType) -> Result<(), IoError> {
        type O = SaveOpType;
        match op {
            O::Schedule(schedule) => {
                let mut lock = self.instance_schedules.lock().await;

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

                if !version_is_latest {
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
                let (sche, paths) = template_schedule.devide_schedule_and_train_paths();

                {
                    let columns = template_schedule_persists_into_item_map_columns(paths, &sche.id);

                    let mut m_lock = self.template_schedule_item_map.lock().await;

                    for column in columns {
                        let key = (
                            column.template_schedule_id.clone(),
                            column.order_index as u64,
                        );
                        m_lock.insert(key, column);
                    }
                }

                {
                    let s_lock = self.template_schedules.lock().await;
                    upsert(s_lock, sche, |s| &s.id);
                }
            }
            O::TemplateTrainPath(template_train_path) => {
                upsert(
                    self.template_train_paths.lock().await,
                    template_train_path,
                    |s| &s.id,
                );
            }
            O::DraftSchedule(draft_schedule) => {
                upsert(self.draft_schedules.lock().await, draft_schedule, |s| {
                    &s.id_source
                });
            }
            O::DraftTemplateSchedule(draft_template_schedule) => {
                let (sche, paths) = draft_template_schedule.devide_schedule_and_train_paths();

                {
                    let columns = draft_template_schedule_persists_into_item_map_columns(
                        paths,
                        &sche.id_source,
                    );

                    let mut m_lock = self.draft_template_schedule_item_map.lock().await;

                    for column in columns {
                        let key = (column.draft_id.clone(), column.order_index as u64);
                        m_lock.insert(key, column);
                    }
                }

                {
                    let s_lock = self.draft_template_schedules.lock().await;
                    upsert(s_lock, sche, |s| &s.id_source);
                }
            }
            O::DraftTemplateTrainPath(draft_template_train_path) => {
                upsert(
                    self.draft_template_train_paths.lock().await,
                    draft_template_train_path,
                    |s| &s.id_source,
                );
            }
        };
        Ok(())
    }

    async fn delete(&self, op: DeleteOpType) -> Result<(), IoError> {
        type O = DeleteOpType;
        match op {
            O::DraftSchedule { draft_schedule_id } => {
                let lock = self.draft_schedules.lock().await;
                let target = IoOpTarget::DraftSchedule;
                delete(lock, &draft_schedule_id, |s| &s.draft_id, target)
            }
            O::DraftTemplateSchedule {
                draft_template_schedule_id,
            } => {
                let lock = self.draft_template_schedules.lock().await;
                let target = IoOpTarget::DraftTemplateSchedule;
                delete(lock, &draft_template_schedule_id, |s| &s.draft_id, target)
            }
            O::DraftTemplateTrainPath {
                draft_template_train_path_id,
            } => {
                let lock = self.draft_template_train_paths.lock().await;
                let target = IoOpTarget::DraftTemplateTrainPath;
                delete(lock, &draft_template_train_path_id, |s| &s.draft_id, target)
            }
            O::TemplateSchedule {
                template_schedule_id,
            } => {
                let lock = self.template_schedules.lock().await;
                let target = IoOpTarget::TemplateSchedule;
                delete(lock, &template_schedule_id, |s| &s.id, target)
            }
            O::TemplateTrainPath {
                template_train_path_id,
            } => {
                let lock = self.template_train_paths.lock().await;
                let target = IoOpTarget::TemplateTrainPath;
                delete(lock, &template_train_path_id, |s| &s.id, target)
            }
            O::Schedule { schedule_id } => {
                let lock = self.instance_schedules.lock().await;
                let target = IoOpTarget::Schedule;
                delete(lock, &schedule_id, |s| &s.id, target)
            }
        }
    }

    async fn load_dispatch_session_init(
        &self,
        schedule_id: &str,
    ) -> Result<ScheduleAndExecutionData, IoError> {
        let Some(schedule) = clone_amvec(&self.instance_schedules)
            .await
            .iter()
            .filter(|s| s.id == schedule_id)
            .max_by_key(|s| s.version)
            .cloned()
        else {
            return Err(IoErrorKind::NotFound {
                source: None,
                details: Some("Schedule not found".to_string()),
            }
            .into_error(IoOp::Load(IoOpTarget::Schedule)));
        };
        if schedule.is_archived {
            return Err(IoErrorKind::AlreadyArchived {
                source: None,
                details: Some("Schedule is archived".to_string()),
            }
            .into_error(IoOp::Load(IoOpTarget::Schedule)));
        }

        let (s_id, s_ver) = (&schedule.id, schedule.version);

        let execution = clone_amvec(&self.schedule_executions)
            .await
            .iter()
            .find(|e| e.0.schedule_id == *s_id && e.0.schedule_version == s_ver)
            .cloned();

        Ok(ScheduleAndExecutionData {
            schedule,
            execution,
        })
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
        let schedule = {
            let sche_vec = clone_amvec(&self.template_schedules).await;
            let target = IoOpTarget::TemplateSchedule;
            let op = IoOp::Load(target);
            load_from_slice(&sche_vec, schedule_id, |s| &s.id, &target).into_error(op)?
        };

        let paths = {
            let train_paths_vec = clone_amvec(&self.template_train_paths).await;
            let path_map = clone_amhashmap(&self.template_schedule_item_map).await;
            let paths = load_multi_from_hashmap(path_map, |k| k.0 == schedule_id);

            // 学習メモ：moveを付与しないと複数スレッド間で参照が競合する可能性があるため、コンパイルエラーになる。
            try_template_schedule_item_map_columns_into_restore(paths, async move |ids| {
                let target = IoOpTarget::TemplateTrainPath;
                ids.iter()
                    .map(|id| {
                        load_from_slice(&train_paths_vec, id, |s| &s.id, &target)
                            .map(|train_path| (id.clone(), Some(train_path)))
                    })
                    .collect()
            })
            .await
            .into_error(IoOp::Load(IoOpTarget::TemplateSchedule))
        }?;

        Ok(schedule.into_restore_map(paths))
    }

    async fn load_template_train_path(
        &self,
        train_id: &str,
    ) -> Result<IoTemplateTrainPath, IoError> {
        let vec = clone_amvec(&self.template_train_paths).await;
        let target = IoOpTarget::TemplateTrainPath;
        let op = IoOp::Load(target);
        load_from_slice(&vec, train_id, |s| &s.id, &target).into_error(op)
    }

    async fn load_draft_schedule(&self, draft_id: &str) -> Result<IoDraftSchedule, IoError> {
        let vec = clone_amvec(&self.draft_schedules).await;
        let target = IoOpTarget::DraftSchedule;
        let op = IoOp::Load(target);
        load_from_slice(&vec, draft_id, |s| &s.draft_id, &target).into_error(op)
    }

    async fn load_draft_template_schedule(
        &self,
        draft_id: &str,
    ) -> Result<IoDraftTemplateScheduleForRestore, IoError> {
        let schedule = {
            let sche_vec = clone_amvec(&self.draft_template_schedules).await;
            let target = IoOpTarget::DraftTemplateSchedule;
            let op = IoOp::Load(target);
            load_from_slice(&sche_vec, draft_id, |s| &s.draft_id, &target).into_error(op)?
        };

        let paths = {
            let train_paths_vec = clone_amvec(&self.template_train_paths).await;
            let path_map = clone_amhashmap(&self.draft_template_schedule_item_map).await;
            let paths = load_multi_from_hashmap(path_map, |k| k.0 == draft_id);

            // 学習メモ：moveを付与しないと複数スレッド間で参照が競合する可能性があるため、コンパイルエラーになる。
            try_draft_template_schedule_item_map_columns_into_restore(paths, async move |ids| {
                let target = IoOpTarget::TemplateTrainPath;
                ids.iter()
                    .map(|id| {
                        load_from_slice(&train_paths_vec, id, |s| &s.id, &target)
                            .map(|train_path| (id.clone(), Some(train_path)))
                    })
                    .collect()
            })
            .await
            .into_error(IoOp::Load(IoOpTarget::DraftTemplateSchedule))
        }?;

        Ok(schedule.into_restore_map(paths))
    }

    async fn load_draft_template_train_path(
        &self,
        draft_id: &str,
    ) -> Result<IoDraftTemplateTrainPath, IoError> {
        let vec = clone_amvec(&self.draft_template_train_paths).await;
        let target = IoOpTarget::DraftTemplateTrainPath;
        let op = IoOp::Load(target);
        load_from_slice(&vec, draft_id, |s| &s.draft_id, &target).into_error(op)
    }

    async fn load_schedule_list(&self) -> Result<IoScheduleList, IoError> {
        let vec = clone_amvec(&self.instance_schedules).await;

        let mut version_map: HashMap<String, IoScheduleSummary> = HashMap::with_capacity(vec.len());

        for ref s in vec {
            if s.is_archived {
                continue;
            };
            version_map
                .entry(s.id.clone())
                .and_modify(|existing| {
                    if existing.version < s.version {
                        *existing = s.into();
                    }
                })
                .or_insert_with(|| s.into());
        }
        Ok(IoScheduleList {
            schedules: version_map.into_values().collect(),
        })
    }

    async fn load_template_schedule_list(&self) -> Result<IoTemplateScheduleList, IoError> {
        let vec = clone_amvec(&self.template_schedules).await;
        let list = vec.iter().map(Into::into).collect::<Vec<_>>();
        Ok(IoTemplateScheduleList {
            template_schedules: list,
        })
    }

    async fn load_template_train_path_list(&self) -> Result<IoTemplateTrainPathList, IoError> {
        let vec = clone_amvec(&self.template_train_paths).await;
        let list = vec.iter().map(Into::into).collect::<Vec<_>>();
        Ok(IoTemplateTrainPathList {
            template_train_paths: list,
        })
    }

    async fn load_draft_schedule_list(&self) -> Result<IoDraftScheduleList, IoError> {
        let vec = clone_amvec(&self.draft_schedules).await;
        let list = vec.iter().map(Into::into).collect::<Vec<_>>();
        Ok(IoDraftScheduleList {
            draft_schedules: list,
        })
    }

    async fn load_draft_template_schedule_list(
        &self,
    ) -> Result<IoDraftTemplateScheduleList, IoError> {
        let vec = clone_amvec(&self.draft_template_schedules).await;
        let list = vec.iter().map(Into::into).collect::<Vec<_>>();
        Ok(IoDraftTemplateScheduleList {
            draft_template_schedules: list,
        })
    }

    async fn load_draft_template_train_path_list(
        &self,
    ) -> Result<IoDraftTemplateTrainPathList, IoError> {
        let vec = clone_amvec(&self.draft_template_train_paths).await;
        let list = vec.iter().map(Into::into).collect::<Vec<_>>();
        Ok(IoDraftTemplateTrainPathList {
            draft_template_train_paths: list,
        })
    }

    async fn load_schedule_execution_meta_vec_by_range(
        &self,
        start_time: i64,
        end_time: i64,
    ) -> Result<Vec<(ScheduleExecutionRestoreMetaData, IoSchedule)>, IoError> {
        let executions = clone_amvec(&self.schedule_executions).await;
        let schedules = clone_amvec(&self.instance_schedules).await;

        let mut result = Vec::new();

        for (meta, _) in executions {
            // start_time <= meta.finished_at_unix_ms and meta.started_at_unix_ms <= end_time かつ meta.finished_at_unix_ms = Noneの場合、 実行中のスケジュールとして、期間内に含まれるとみなす。

            // meta.started_at_unix_ms <= end_timeは必須
            if meta.started_at_unix_ms > end_time {
                continue;
            };
            if let Some(finished_at) = meta.finished_at_unix_ms
                && start_time > finished_at
            {
                continue;
            }

            let schedule = schedules
                .iter()
                .find(|s| s.id == meta.schedule_id && s.version == meta.schedule_version)
                .cloned();

            if let Some(schedule) = schedule {
                result.push((meta.clone(), schedule));
            }
        }

        Ok(result)
    }

    async fn load_schedule_execution_by_schedule_id(
        &self,
        schedule_id: &str,
        schedule_version: Option<u64>,
    ) -> Result<ScheduleAndExecutionData, IoError> {
        let executions = clone_amvec(&self.schedule_executions).await;
        let schedules = clone_amvec(&self.instance_schedules).await;

        let execution = executions
            .iter()
            .filter(|(e, _)| {
                if let Some(ver) = schedule_version {
                    e.schedule_id == schedule_id && e.schedule_version == ver
                } else {
                    e.schedule_id == schedule_id
                }
            })
            .max_by_key(|(e, _)| e.schedule_version) // schedule_versionがNoneの場合、最新のversionを取得するためにmax_by_keyを使用。versionが指定されていたら、filterで絞り込まれるので、max_by_keyはあってもなくても同じ結果になる。
            .cloned();

        let schedule = schedules
            .iter()
            .filter(|s| {
                if let Some(ver) = schedule_version {
                    s.id == schedule_id && s.version == ver
                } else {
                    s.id == schedule_id
                }
            })
            .max_by_key(|s| s.version)
            .cloned();

        if let Some(schedule) = schedule {
            return Ok(ScheduleAndExecutionData {
                schedule,
                execution,
            });
        }

        Err(IoErrorKind::NotFound {
            source: None,
            details: Some(format!(
                "Schedule with id {} and version {:?} not found",
                schedule_id, schedule_version
            )),
        }
        .into_error(IoOp::Load(IoOpTarget::Schedule)))
    }

    async fn load_schedule_execution_by_execution_id(
        &self,
        execution_id: &str,
    ) -> Result<
        (
            ScheduleExecutionRestoreMetaData,
            Vec<ExecutionEvent>,
            IoSchedule,
        ),
        IoError,
    > {
        let executions = clone_amvec(&self.schedule_executions).await;
        let schedules = clone_amvec(&self.instance_schedules).await;

        let execution = executions
            .iter()
            .filter(|(e, _)| e.execution_id == execution_id)
            .max_by_key(|(e, _)| e.schedule_version)
            .cloned();

        if let Some(execution) = execution {
            let schedule = schedules
                .iter()
                .find(|s| {
                    s.id == execution.0.schedule_id && s.version == execution.0.schedule_version
                })
                .cloned();

            if let Some(schedule) = schedule {
                return Ok((execution.0, execution.1, schedule));
            }
        };

        Err(IoErrorKind::NotFound {
            source: None,
            details: Some(format!(
                "Schedule execution with id {} not found",
                execution_id
            )),
        }
        .into_error(IoOp::Load(IoOpTarget::Schedule)))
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

fn load_from_slice<T, F>(
    vec: &[T],
    id: &str,
    get_id: F,
    target: &IoOpTarget,
) -> Result<T, IoErrorKind>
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
        }),
    }
}

fn load_multi_from_hashmap<K, V, F>(hashmap: HashMap<K, V>, predicate: F) -> Vec<V>
where
    K: Clone + std::cmp::Eq + std::hash::Hash + std::fmt::Debug,
    V: Clone,
    F: Fn(&K) -> bool,
{
    hashmap
        .into_iter()
        .filter(|(k, _)| predicate(k))
        .map(|(_, v)| v)
        .collect()
}

async fn clone_amvec<T: Clone>(am_vec: &AMVec<T>) -> Vec<T> {
    am_vec.as_ref().lock().await.clone()
}
async fn clone_amhashmap<K: Clone, V: Clone>(am_hashmap: &AMHashMap<K, V>) -> HashMap<K, V> {
    am_hashmap.as_ref().lock().await.clone()
}

test_todorailway_store!(setup:  MockStoreInMemory::new);
