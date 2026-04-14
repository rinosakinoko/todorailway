use uuid::Uuid;

use crate::{dispatcher::TrainDispatcher, error::DispatcherError, CoreError};

pub(crate) struct BeforeDepartureOps<'a> {
    pub(crate) d: &'a mut TrainDispatcher,
    pub(crate) prev_train_path_id: Option<Uuid>,
}
impl<'a> BeforeDepartureOps<'a> {
    /// -> stopping
    /// 常に成功する
    pub(crate) fn activate_first_train_path(&mut self) {
        let first_path_id = *self.d.schedule.find_first_train_path().id();
        self.d.transition_to_stopping(first_path_id, None, None);
    }

    /// 次のpathがあればstopping、なければfinishedへ
    ///
    /// ## Errors
    /// - previous_train_path_idに対応するtrain_pathがscheduleに存在しない場合は、DispatcherError::PreviousTrainPathNotFoundエラーを返す。ほとんどこのエラーは発生しないが、発生したとしたら、異常な状態になっているので、アプリを再起動させたりしよう。
    pub(crate) fn proceed_next_train_path(&mut self) -> Result<(), CoreError> {
        let prev_path_id = self
            .prev_train_path_id
            .ok_or(DispatcherError::PreviousTrainPathNotFound)?;

        if let Some(next_path) = self
            .d
            .schedule
            .find_nth_train_path_based_on_id(prev_path_id, 0)?
        {
            let next_path_id = *next_path.id();
            self.activate_train_path_from_id(next_path_id);
        } else {
            self.d.transition_to_finished();
        };
        Ok(())
    }
    /// -> stopping
    fn activate_train_path_from_id(&mut self, id: Uuid) {
        self.d
            .transition_to_stopping(id, self.prev_train_path_id, None);
    }
}
