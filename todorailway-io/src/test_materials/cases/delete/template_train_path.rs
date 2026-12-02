use crate::{
    DeleteOpType, TodorailwayStore, UpsertOpType,
    test_materials::{
        IoTestError, TestDataFactory,
        cases::delete::helper::{delete_assert, not_found_assert},
    },
};

pub async fn delete_template_train_path_success(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let train_path = TestDataFactory::new().create_template_train_path(id);

    store
        .upsert(UpsertOpType::TemplateTrainPath(train_path.clone()))
        .await?;

    // when
    let delete_result = store
        .delete(DeleteOpType::TemplateTrainPath {
            template_train_path_id: id.to_string(),
        })
        .await;

    // then
    let load_result = store.load_template_train_path(id).await;
    delete_assert(train_path, delete_result, load_result)
}

pub async fn error_when_delete_not_existing_template_train_path(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let id = "test_1";
    let train_path = TestDataFactory::new().create_template_train_path(id);

    store
        .upsert(UpsertOpType::TemplateTrainPath(train_path.clone()))
        .await?;

    // when
    let res = store
        .delete(DeleteOpType::TemplateTrainPath {
            template_train_path_id: "not_existing_id".to_string(),
        })
        .await;

    // then

    not_found_assert(res)
}
