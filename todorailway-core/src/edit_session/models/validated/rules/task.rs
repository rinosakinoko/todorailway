pub(crate) mod domain {

    use crate::edit_session::models::validated::error::TaskValidationError;

    pub(crate) fn title_exists(title: Option<String>) -> Result<String, TaskValidationError> {
        title.ok_or(TaskValidationError::NotTitled)
    }
}
