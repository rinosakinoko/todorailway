// use std::{collections::HashMap, sync::Arc};

// use chrono::{DateTime, Utc};
// use tokio::sync::{Mutex, MutexGuard};

// use crate::{
//     ActualData, ActualDataKind, ActualTaskCompletion, ActualTimelineElement,
//     DispatchSessionInitData, DispatcherSnapshot, IoError, IoSchedule, PersistOp,
//     PersistenceRequest, RestoreTriplet, TodorailwayStore,
// };

// #[derive(Default, Debug)]
// pub struct TentativeStore {
//     instance_schedules: Arc<Mutex<Vec<IoSchedule>>>,
//     snapshot: Arc<Mutex<Vec<DispatcherSnapshot>>>,
//     actuals: Arc<Mutex<Vec<ActualData>>>,
// }
// impl TentativeStore {
//     pub fn new() -> Self {
//         Self::default()
//     }
// }

// #[async_trait::async_trait]
// impl TodorailwayStore for TentativeStore {
//     // todo: これは仮実装。とりあえず一番最初に見つかったやつを返している。最新であるとは限らない
//     async fn load_dispatch_session_init_latest(&self) -> Result<DispatchSessionInitData, IoError> {
//         let instance_schedules = self.instance_schedules.lock().await;
//         let Some(schedule) = instance_schedules.iter().next() else {
//             return Ok(DispatchSessionInitData::NoSchedule);
//         };
//         let (schedule_id, schedule_version) = (&schedule.id, schedule.version);

//         let snapshot = self
//             .snapshot
//             .lock()
//             .await
//             .iter()
//             .find(|s| s.schedule_id == *schedule_id && s.schedule_version == schedule_version)
//             .cloned();

//         let actual = self
//             .actuals
//             .lock()
//             .await
//             .iter()
//             .find(|s| s.schedule_id == *schedule_id && s.schedule_version == schedule_version)
//             .cloned();

//         match (snapshot, actual) {
//             (Some(snapshot), Some(actual)) => {
//                 Ok(DispatchSessionInitData::Restorable(RestoreTriplet {
//                     schedule: schedule.clone(),
//                     snapshot,
//                     actual,
//                 }))
//             }
//             _ => Ok(DispatchSessionInitData::ScheduleWithoutRestoration(
//                 schedule.clone(),
//             )),
//         }
//     }

//     async fn save_instance_schedule(&self, schedule: IoSchedule) -> Result<(), IoError> {
//         self.instance_schedules.lock().await.push(schedule);
//         Ok(())
//     }

//     async fn archive_instance_schedule(
//         &self,
//         schedule_id: String,
//         schedule_version: i64,
//     ) -> Result<(), IoError> {
//         self.instance_schedules
//             .lock()
//             .await
//             .iter_mut()
//             .find(|s| s.id == *schedule_id && s.version == schedule_version)
//             .map(|s| s.is_archived = true);

//         Ok(())
//     }

//     async fn apply_persistence_request(&self, request: PersistenceRequest) -> Result<(), IoError> {
//         let (schedule_id, schedule_version) = (request.schedule_id, request.schedule_version);
//         let mut actual_store = self.actuals.lock().await;
//         let mut snapshot_store = self.snapshot.lock().await;

//         for op in request.ops {
//             match op {
//                 PersistOp::UpsertTimelineElementActual(ActualTimelineElement {
//                     timeline_element_id,
//                     start_time,
//                     end_time,
//                 }) => {
//                     upsert_timeline_element_actual(
//                         &mut actual_store,
//                         (schedule_id.clone(), schedule_version),
//                         timeline_element_id,
//                         start_time,
//                         end_time,
//                     );
//                 }
//                 PersistOp::UpsertTaskCompletion(ActualTaskCompletion {
//                     completed_at,
//                     task_id,
//                 }) => {
//                     upsert_task_completion(&mut actual_store, schedule_key, task_id, completed_at);
//                 }
//                 PersistOp::InsertDispatcherSnapshot(snapshot) => {
//                     insert_dispatcher_snapshot(&mut snapshot_store, schedule_key, snapshot);
//                 }
//                 PersistOp::Full { snapshot, actual } => {
//                     actual
//                         .timeline_elements
//                         .iter()
//                         .for_each(|(element_id, time_range)| {
//                             upsert_timeline_element_actual(
//                                 &mut actual_store,
//                                 schedule_key,
//                                 *element_id,
//                                 time_range.start,
//                                 time_range.end,
//                             );
//                         });

//                     actual
//                         .tasks_completed_at
//                         .iter()
//                         .for_each(|(task_id, completed_at)| {
//                             upsert_task_completion(
//                                 &mut actual_store,
//                                 schedule_key,
//                                 *task_id,
//                                 *completed_at,
//                             );
//                         });

//                     insert_dispatcher_snapshot(&mut snapshot_store, schedule_key, snapshot);
//                 }
//             };
//         }
//         Ok(())
//     }
// }

// fn upsert_timeline_element_actual(
//     actual_store: &mut MutexGuard<'_, Vec<ActualData>>,
//     schedule_id: String,
//     schedule_version: i64,
//     timeline_element_id: String,
//     start_time: i64,
//     end_time: i64,
// ) {
//     if let Some(ref mut actual) = actual_store
//         .extract_if(.., |a| {
//             a.schedule_id == schedule_id && a.schedule_version == schedule_version
//         })
//         .collect::<Vec<_>>()
//         .first()
//     {
//         actual.actuals.extract_if(.., |a| {
//             matches!(
//                 a,
//                 ActualDataKind::TimelineElement(e)
//                 if e.timeline_element_id == timeline_element_id
//             )
//         });

//         actual.actuals.push(
//             ActualTimelineElement {
//                 timeline_element_id,
//                 start_time,
//                 end_time,
//             }
//             .into(),
//         );
//     } else {
//         actual_store.push(ActualData {
//             schedule_id,
//             schedule_version,
//             actuals: vec![
//                 ActualTimelineElement {
//                     timeline_element_id,
//                     start_time,
//                     end_time,
//                 }
//                 .into(),
//             ],
//         });
//     }
// }

// fn upsert_task_completion(
//     actual_store: &mut MutexGuard<'_, Vec<ActualData>>,
//     schedule_id: String,
//     schedule_version: i64,
//     task_id: String,
//     completed_at: DateTime<Utc>,
// ) {
//     if let Some(a) = actual_store.get_mut(&schedule_key) {
//         a.tasks_completed_at.insert(task_id, completed_at);
//     } else {
//         actual_store.insert(
//             schedule_key,
//             ActualData {
//                 schedule_key,
//                 timeline_elements: HashMap::new(),
//                 tasks_completed_at: HashMap::from([(task_id, completed_at)]),
//             },
//         );
//     }
// }

// fn insert_dispatcher_snapshot(
//     snapshot_store: &mut MutexGuard<'_, Vec<DispatcherSnapshot>>,
//     schedule_id: String,
//     schedule_version: i64,
//     snapshot: DispatcherSnapshot,
// ) {
//     if let Some(s) = snapshot_store.get_mut(&schedule_key) {
//         s.push(snapshot);
//     } else {
//         snapshot_store.insert(schedule_key, vec![snapshot]);
//     }
// }
