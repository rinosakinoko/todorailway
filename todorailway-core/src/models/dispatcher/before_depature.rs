use crate::{dispatcher::TrainDispatcher, CoreError};

pub(crate) struct BeforeDepartureOps<'a> {
    pub(crate) d: &'a mut TrainDispatcher,
}
impl<'a> BeforeDepartureOps<'a> {
    /// -> stopping
    pub(crate) fn activate_first_train_path(&mut self) -> Result<(), CoreError> {
        let first_path_id = *self.d.schedule.find_first_train_path().id();
        self.d.transition_to_stopping(first_path_id);
        Ok(())
    }
}
