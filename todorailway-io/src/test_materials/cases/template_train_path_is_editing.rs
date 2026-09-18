use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{IoTestError, TestDataFactory},
};

pub async fn return_draft_id_when_draft_template_train_path_with_specified_id_is_existing(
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
    let draft_id = store
        .find_draft_id_by_template_train_path_id(&id_source)
        .await?;
    // then

    // then
    if let Some(draft_id) = draft_id {
        if draft_id != "test_template_train_path_id" {
            return Err(IoTestError::AssertionFailed {
                details: format!(
                    "Expected to return specific draft id for template train path id, but got {}.",
                    draft_id
                ),
                source: None,
            });
        }
        Ok(())
    } else {
        Err(IoTestError::AssertionFailed {
            details:
                "Expected  to return specific draft id for template train path id, but got None."
                    .to_string(),
            source: None,
        })
    }
}

pub async fn return_none_when_draft_template_train_path_with_specified_id_is_not_existing(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let draft_id = "test_template_train_path_id";

    let path = TestDataFactory::new().create_draft_template_train_path(draft_id);
    store
        .upsert(UpsertOpType::DraftTemplateTrainPath(path))
        .await?;

    // when
    let draft_id = store
        .find_draft_id_by_template_train_path_id("non_existing_template_train_path_id")
        .await?;

    // then
    if let Some(draft_id) = draft_id {
        Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected to return None for non-existing template train path id, but got {}.",
                draft_id
            ),
            source: None,
        })
    } else {
        Ok(())
    }
}
