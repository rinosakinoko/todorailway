use crate::{
    IoSchedule,
    test_materials::{
        FullPersistenceRequest, InsertDispatcherSnapshotRequest, UpsertTaskCompletionRequest,
        UpsertTimelineElementActualRequest,
    },
};

pub trait TestDataFactory {
    fn create_schedule(&self) -> IoSchedule;
    fn create_insert_dispatcher_snapshot_request(&self) -> InsertDispatcherSnapshotRequest;
    fn create_upsert_timeline_element_actual_request(&self) -> UpsertTimelineElementActualRequest;
    fn create_upsert_task_completion_actual_request(&self) -> UpsertTaskCompletionRequest;
    fn create_full_persistence_request(&self) -> FullPersistenceRequest;
}
