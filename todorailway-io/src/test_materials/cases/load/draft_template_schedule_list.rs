use chrono::NaiveTime;

use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{IoTestError, TestDataFactory},
};
fn base_time() -> NaiveTime {
    NaiveTime::from_hms_opt(9, 0, 0).unwrap()
}

pub async fn load_draft_template_schedule_list_works(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let schedule_1 = TestDataFactory::new()
        .create_draft_template_schedule_for_persistence("test_1", base_time());
    let schedule_2 = TestDataFactory::new()
        .create_draft_template_schedule_for_persistence("test_2", base_time());
    let upsert_type_1 = UpsertOpType::DraftTemplateSchedule(schedule_1.clone());
    let upsert_type_2 = UpsertOpType::DraftTemplateSchedule(schedule_2.clone());
    store.upsert(upsert_type_1).await?;
    store.upsert(upsert_type_2).await?;

    // when
    let loaded = store.load_draft_template_schedule_list().await;

    // then
    let summaries = match loaded {
        Ok(list) => list.draft_template_schedules,
        Err(e) => return Err(IoTestError::from(e)),
    };

    let found_1 = summaries
        .iter()
        .any(|s| s.draft_template_schedule_id == "test_1");
    let found_2 = summaries
        .iter()
        .any(|s| s.draft_template_schedule_id == "test_2");

    if !found_1 || !found_2 {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected to find both 'test_1' and 'test_2' draft template schedules in the list, but found: {:?}",
                summaries
            ),
            source: None,
        });
    }

    Ok(())
}
pub async fn return_empty_list_when_no_draft_template_schedules(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // when
    let loaded = store.load_draft_template_schedule_list().await;

    // then
    let summaries = match loaded {
        Ok(list) => list.draft_template_schedules,
        Err(e) => return Err(IoTestError::from(e)),
    };

    if !summaries.is_empty() {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected an empty list of draft template schedules, but found: {:?}",
                summaries
            ),
            source: None,
        });
    }

    Ok(())
}
