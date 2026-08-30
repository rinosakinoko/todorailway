use todorailway_types::TimelineElementId;
use validated::Validated::Fail;

use crate::edit_session::{
    models::validated::schedule::task::ValidatedTask, DraftTask, TaskValidationError,
};

#[test]
fn happy_path() {
    // given
    let draft = DraftTask::new("test".to_string(), None);

    // when
    let validated = ValidatedTask::from_draft(&draft, &[]);

    // then
    assert!(validated.is_good());
}

#[test]
fn refuse_invalid_element_id() {
    // given
    let draft = DraftTask::new("test".to_string(), Some(TimelineElementId::new_v4()));

    // when
    let validated = ValidatedTask::from_draft(&draft, &[]);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TaskValidationError::HasInvalidElementId { .. })));
        }
        _ => panic!("Expected Fail"),
    }
}
