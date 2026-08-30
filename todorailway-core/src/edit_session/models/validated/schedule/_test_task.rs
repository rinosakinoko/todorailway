use crate::edit_session::{models::validated::schedule::task::ValidatedTask, DraftTask};

#[test]
fn happy_path() {
    // given
    let draft = DraftTask::new("test".to_string(), None);

    // when
    let validated = ValidatedTask::from_draft(&draft);

    // then
    assert!(validated.is_good());
}
