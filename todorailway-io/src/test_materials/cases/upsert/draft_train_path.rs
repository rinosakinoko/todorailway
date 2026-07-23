use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{IoTestError, TestDataFactory, cases::upsert::helper::custom_assert},
};

pub async fn upsert_new_draft_template_train_path(
    store: &'static impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let train_path = TestDataFactory::new().create_draft_template_train_path("test_1");

    // when
    let upsert_type = UpsertOpType::DraftTemplateTrainPath(train_path.clone());
    store.upsert(upsert_type).await?;

    // then
    let loaded = store.load_draft_template_train_path("test_1").await?;
    custom_assert(train_path, loaded)
}

pub async fn upsert_existing_draft_template_train_path(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let train_path_old = {
        let mut s = TestDataFactory::new().create_draft_template_train_path(id);
        s.name = "old train_path".to_string().into();
        s
    };
    store
        .upsert(UpsertOpType::DraftTemplateTrainPath(train_path_old.clone()))
        .await?;

    let train_path_new = {
        let mut s = train_path_old.clone();
        s.name = "updated train_path".to_string().into();
        s
    };

    // when
    store
        .upsert(UpsertOpType::DraftTemplateTrainPath(train_path_new.clone()))
        .await?;

    // then
    let loaded_train_path = store.load_draft_template_train_path(id).await?;
    custom_assert(train_path_new, loaded_train_path)
}
