use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    dispatcher::TrainDispatcher,
    error::{DispatcherError, ScheduleError},
    CoreError,
};

pub(crate) struct StoppingOps<'a> {
    pub(crate) d: &'a mut TrainDispatcher,
    pub(crate) train_path_id: Uuid,
}
impl<'a> StoppingOps<'a> {
    /// stoppingであればいつでも成功する
    /// -> stopping
    pub(crate) fn finish_current_active_train_path(&mut self) -> Result<(), CoreError> {
        self.d.previous_train_path_id = Some(self.train_path_id);
        self.d.previous_timeline_element_id = None; // pathが変わるタイミングでtimeline_elementのpreviousはリセットすることにしよう
        self.d.transition_to_stopping(self.train_path_id);

        Ok(())
    }

    /// -> running
    pub(crate) fn activate_first_timeline_element(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        let train_path = self
            .d
            .schedule
            .find_train_path_from_id(self.train_path_id)?;

        // TODO: self.active_train_statusとscheduleのtrain_pathの状態を別々で遷移させているから同時に遷移させるヘルパー関数の導入をしよう。
        let first_elem_id = *train_path.find_first_timeline_element().id();

        self.d
            .transition_to_running(self.train_path_id, first_elem_id, now);

        Ok(())
    }

    /// -> running
    pub(crate) fn activate_timeline_element_from_id(
        &mut self,
        id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        let train_path = self
            .d
            .schedule
            .find_train_path_from_id(self.train_path_id)?;

        let elem_id = *train_path
            .find_timeline_element_from_id(id)
            .ok_or(ScheduleError::TimelineElementNotFound { element_id: id })?
            .id();

        self.d
            .transition_to_running(self.train_path_id, elem_id, now);

        Ok(())
    }

    /// -> running or stopping
    pub(crate) fn proceed_next_timeline_element(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        let prev_elem_id = self
            .d
            .previous_timeline_element_id
            .ok_or(DispatcherError::PreviousElementNotFound)?;

        if let Some(next_elem) = self
            .d
            .schedule
            .find_train_path_from_id(self.train_path_id)?
            .find_nth_timeline_element_based_on_id(prev_elem_id, 0)?
        {
            let next_elem_id = *next_elem.id();
            self.activate_timeline_element_from_id(next_elem_id, now)?;
        } else {
            self.d.transition_to_stopping(self.train_path_id);
        };

        Ok(())
    }

    /// -> stopping or finished
    pub(crate) fn proceed_next_train_path(&mut self) -> Result<(), CoreError> {
        let previous_path_id = self
            .d
            .previous_train_path_id
            .ok_or(DispatcherError::PreviousTrainPathNotFound)?;

        if let Some(next_path) = self
            .d
            .schedule
            .find_nth_train_path_based_on_id(previous_path_id, 0)?
        {
            let next_path_id = *next_path.id();
            self.activate_train_path_from_id(next_path_id)?;
        } else {
            self.d.transition_to_finished();
        };

        Ok(())
    }
    /// -> stopping
    fn activate_train_path_from_id(&mut self, id: Uuid) -> Result<(), CoreError> {
        self.d.transition_to_stopping(id);
        Ok(())
    }
}
