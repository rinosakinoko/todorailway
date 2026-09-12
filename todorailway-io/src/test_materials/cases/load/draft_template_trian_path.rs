use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{
        IoTestError, TestDataFactory,
        cases::load::helper::{load_assert, not_found_assert},
    },
};

pub async fn load_draft_template_train_path_success(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let train_path = TestDataFactory::new().create_draft_template_train_path("test_1");
    let upsert_type = UpsertOpType::DraftTemplateTrainPath(train_path.clone());
    store.upsert(upsert_type).await?;

    // when
    let loaded = store.load_draft_template_train_path("test_1").await;

    // then
    load_assert(train_path, loaded)
}

pub async fn error_when_load_not_existing_draft_template_train_path(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let train_path = TestDataFactory::new().create_draft_template_train_path("test_1");
    let upsert_type = UpsertOpType::DraftTemplateTrainPath(train_path.clone());
    store.upsert(upsert_type).await?;

    // when
    let loaded_train_path = store
        .load_draft_template_train_path("not_existing_id")
        .await;

    // then

    not_found_assert(loaded_train_path)
}
