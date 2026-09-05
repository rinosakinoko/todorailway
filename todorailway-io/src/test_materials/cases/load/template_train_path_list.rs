use crate::{
    TodorailwayStore, UpsertOpType,
    test_materials::{IoTestError, TestDataFactory},
};

pub async fn load_template_train_path_list_works(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // given
    let path_1 = TestDataFactory::new().create_template_train_path("test_1");
    let path_2 = TestDataFactory::new().create_template_train_path("test_2");
    let upsert_type_1 = UpsertOpType::TemplateTrainPath(path_1.clone());
    let upsert_type_2 = UpsertOpType::TemplateTrainPath(path_2.clone());
    store.upsert(upsert_type_1).await?;
    store.upsert(upsert_type_2).await?;

    // when
    let loaded = store.load_template_train_path_list().await;

    // then
    let summaries = match loaded {
        Ok(list) => list.template_train_paths,
        Err(e) => return Err(IoTestError::from(e)),
    };

    let found_1 = summaries
        .iter()
        .any(|s| s.template_train_path_id == "test_1");
    let found_2 = summaries
        .iter()
        .any(|s| s.template_train_path_id == "test_2");

    if !found_1 || !found_2 {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected to find both 'test_1' and 'test_2' template train paths in the list, but found: {:?}",
                summaries
            ),
            source: None,
        });
    }

    Ok(())
}
pub async fn return_empty_list_when_no_template_train_paths(
    store: &impl TodorailwayStore,
) -> Result<(), IoTestError> {
    // when
    let loaded = store.load_template_train_path_list().await;

    // then
    let summaries = match loaded {
        Ok(list) => list.template_train_paths,
        Err(e) => return Err(IoTestError::from(e)),
    };

    if !summaries.is_empty() {
        return Err(IoTestError::AssertionFailed {
            details: format!(
                "Expected an empty list of template train paths, but found: {:?}",
                summaries
            ),
            source: None,
        });
    }

    Ok(())
}
