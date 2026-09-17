use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{IoTestError, TestDataFactory},
};

pub async fn true_when_draft_template_train_path_with_specified_id_is_existing(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let draft_id = "test_template_train_path_id";

    let path = TestDataFactory::new().create_draft_template_train_path(draft_id);
    let id_source = path.id_source.clone();
    store
        .upsert(UpsertOpType::DraftTemplateTrainPath(path))
        .await?;

    // when
    let is_editing = store.template_train_path_is_editing(&id_source).await?;

    // then
    if !is_editing {
        Err(IoTestError::AssertionFailed {
            details: "Expected template_train_path_is_editing to return true for existing draft template train path, but got false.".to_string(),
            source: None,
        })
    } else {
        Ok(())
    }
}

pub async fn false_when_draft_template_train_path_with_specified_id_is_not_existing(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let draft_id = "test_template_train_path_id";

    let path = TestDataFactory::new().create_draft_template_train_path(draft_id);
    store
        .upsert(UpsertOpType::DraftTemplateTrainPath(path))
        .await?;

    // when
    let is_editing = store
        .template_train_path_is_editing("non_existing_template_train_path_id")
        .await?;

    // then
    if is_editing {
        Err(IoTestError::AssertionFailed {
            details: "Expected template_train_path_is_editing to return false for non-existing draft template train path, but got true.".to_string(),
            source: None,
        })
    } else {
        Ok(())
    }
}
