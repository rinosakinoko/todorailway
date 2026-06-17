use chrono::Utc;
use todorailway_engine::test_fixture::io_schedule::schedule_2path_each_1elem_set_2tasks_each_seg;
use todorailway_io::{
    test_materials::{
        FullPersistenceRequest, InsertDispatcherSnapshotRequest, TestDataFactory,
        UpsertTaskCompletionRequest, UpsertTimelineElementActualRequest,
    },
    test_todorailway_store, IoSchedule,
};

use crate::engine::{setup_store, StoreCfg};

struct Factory;
impl Factory {
    fn new() -> Self {
        Self
    }
}
impl TestDataFactory for Factory {
    fn create_schedule(&self) -> IoSchedule {
        schedule_2path_each_1elem_set_2tasks_each_seg(Utc::now())
    }
    fn create_insert_dispatcher_snapshot_request(&self) -> InsertDispatcherSnapshotRequest {
        unimplemented!()
    }
    fn create_upsert_timeline_element_actual_request(&self) -> UpsertTimelineElementActualRequest {
        unimplemented!()
    }
    fn create_full_persistence_request(&self) -> FullPersistenceRequest {
        unimplemented!()
    }
    fn create_upsert_task_completion_actual_request(&self) -> UpsertTaskCompletionRequest {
        unimplemented!()
    }
}

test_todorailway_store!(setup: (|| setup_store(StoreCfg::InMemory, false).unwrap().0), factory: Factory::new);
