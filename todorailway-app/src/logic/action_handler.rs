use todorailway_contracts::ActionForm;

pub fn classfy_action(form: &ActionForm) -> ActionClass {
    match form {
        ActionForm::InitFromNow { .. } => ActionClass::NeedsIo,
        _ => ActionClass::Fast,
    }
}

pub enum ActionClass {
    NeedsIo,
    Fast,
}
