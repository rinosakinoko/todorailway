use crate::{IoSchedule, SaveOpType, TodorailwayStore, test_materials::IoTestError};

pub async fn save_schedule(
    store: &impl TodorailwayStore,
    schedule: IoSchedule,
) -> Result<(), IoTestError> {
    store.save(SaveOpType::Schedule(schedule.clone())).await?;
    Ok(())
}
