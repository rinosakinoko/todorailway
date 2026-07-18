use crate::{
    EditPersistOp, EditPersistenceRequest, IoSchedule, TodorailwayStore,
    test_materials::IoTestError,
};

pub async fn save_schedule(
    store: &impl TodorailwayStore,
    schedule: IoSchedule,
) -> Result<(), IoTestError> {
    store
        .apply_edit_persistence_request(EditPersistenceRequest {
            ops: vec![EditPersistOp::SaveSchedule(schedule.clone())],
        })
        .await?;
    Ok(())
}
