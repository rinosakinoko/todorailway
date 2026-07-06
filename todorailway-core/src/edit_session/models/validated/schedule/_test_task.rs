use validated::Validated::Fail;

use crate::edit_session::{
    models::validated::{error::TaskValidationError, schedule::task::ValidatedTask},
    DraftTask,
};

#[test]
fn happy_path() {
    // given
    let mut draft = DraftTask::default();
    draft.set_title("test_task_1".to_string());

    // when
    let validated = ValidatedTask::from_draft(&draft);

    // then
    assert!(validated.is_good());
}
#[test]
fn refuse_not_titled() {
    // given
    let draft = DraftTask::default();

    // when
    let validated = ValidatedTask::from_draft(&draft);

    // then

    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TaskValidationError::NotTitled)));
        }
        _ => panic!("Expected Fail"),
    }
}
