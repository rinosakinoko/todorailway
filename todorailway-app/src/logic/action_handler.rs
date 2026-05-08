use todorailway_contracts::ActionForm;

pub fn classfy_action(form: &ActionForm) -> ActionClass {
    match form {
        ActionForm::InitFromNow { .. } => ActionClass::NeedsIo,
        ActionForm::Start { .. } | ActionForm::Next { .. } | ActionForm::CompleteTask { .. } => {
            ActionClass::Fast
        }
        _ => ActionClass::FastWithoutSnapshot,
    }
}

pub enum ActionClass {
    NeedsIo,
    Fast,
    FastWithoutSnapshot,
}
