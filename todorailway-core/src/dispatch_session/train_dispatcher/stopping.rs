use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    dispatch_session::train_dispatcher::dispatcher::TrainDispatcher,
    error::{DispatcherError, ScheduleError},
    models::validated::ValidatedSchedule,
    CoreError,
};

pub(crate) struct StoppingOps<'a> {
    pub(crate) d: &'a mut TrainDispatcher,
    pub(crate) current_train_path_id: Uuid,
    pub(crate) prev_train_path_id: Option<Uuid>,
    pub(crate) prev_timeline_element_id: Option<Uuid>,
}
impl<'a> StoppingOps<'a> {
    /// -> running
    /// ## Errors
    /// - 運行中として保持しているpath_idに対応するtrain_pathがscheduleに存在しない場合は、ScheduleError::TrainPathNotFoundエラーを返す。ほとんどこのエラーは発生しないが、発生したとしたら、異常な状態になっているので、アプリを再起動させたりしよう。
    pub(crate) fn activate_first_timeline_element(
        &mut self,
        schedule: &ValidatedSchedule,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        let train_path = schedule
            .find_train_path_from_id(self.current_train_path_id)
            .ok_or(ScheduleError::TrainPathNotFound {
                path_id: self.current_train_path_id,
            })?;

        // TODO: self.active_train_statusとscheduleのtrain_pathの状態を別々で遷移させているから同時に遷移させるヘルパー関数の導入をしよう。
        let first_elem_id = *train_path.find_first_timeline_element().id();

        self.d.transition_to_running(
            self.current_train_path_id,
            first_elem_id,
            now,
            self.prev_train_path_id,
            self.prev_timeline_element_id,
        );

        Ok(())
    }

    /// Stopping => Running/BeforeDepatureへ遷移
    /// 次のelementがあればRunningへ、なければBeforeDepatureへ遷移する
    /// 原則として、BeforeDepatureへの遷移は、dispatcher側のend()関数から呼び出すこと。この関数でBeforeDepatureへの遷移を行っているのはあくまでも保険。
    ///
    /// ## Errors
    /// - 次のelementがない状態で呼び出すと、
    /// - prev_elem_idが保存されていなければエラーを返す。まあこれはバグだと思うので、発生したら修正しよう。
    /// - また、prev_idに対応するtimeline_elementが現在のtrain_path内に存在しない場合は、ScheduleError::TimelineElementNotFoundエラーを返す。これもバグだと思うので、発生したら修正しよう。
    /// - 運行中として保持しているpath_idに対応するtrain_pathがscheduleに存在しない場合は、ScheduleError::TrainPathNotFoundエラーを返す。ほとんどこのエラーは発生しないが、発生したとしたら、異常な状態になっているので、アプリを再起動させたりしよう。
    pub(crate) fn proceed_next_timeline_element(
        &mut self,
        schedule: &ValidatedSchedule,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        let prev_elem_id = self
            .prev_timeline_element_id
            .ok_or(DispatcherError::PreviousElementNotFound)?;

        if let Some(next_elem) = schedule
            .find_train_path_from_id(self.current_train_path_id)
            .ok_or(ScheduleError::TrainPathNotFound {
                path_id: self.current_train_path_id,
            })?
            .find_nth_timeline_element_based_on_id(prev_elem_id, 0)?
        {
            let next_elem_id = *next_elem.id();
            self.activate_timeline_element_from_id(schedule, next_elem_id, now)?;
        } else {
            self.finish_current_active_train_path();
        };

        Ok(())
    }

    /// stoppingであればいつでも成功する
    /// -> before_departure
    pub(crate) fn finish_current_active_train_path(&mut self) {
        self.prev_train_path_id = Some(self.current_train_path_id);
        self.prev_timeline_element_id = None; // pathが変わるタイミングでtimeline_elementのprevはリセットすることにしよう
        self.d.transition_to_before(self.prev_train_path_id);
    }

    /// -> running
    /// ## Errors
    /// - 引数のidに対応するtimeline_elementが現在アクティブなtrain_path内に存在しない場合は、ScheduleError::TimelineElementNotFoundエラーを返す。
    /// - 運行中として保持しているpath_idに対応するtrain_pathがscheduleに存在しない場合は、ScheduleError::TrainPathNotFoundエラーを返す。ほとんどこのエラーは発生しないが、発生したとしたら、異常な状態になっているので、アプリを再起動させたりしよう。
    fn activate_timeline_element_from_id(
        &mut self,
        schedule: &ValidatedSchedule,
        id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        let train_path = schedule
            .find_train_path_from_id(self.current_train_path_id)
            .ok_or(ScheduleError::TrainPathNotFound {
                path_id: self.current_train_path_id,
            })?;

        let elem_id = *train_path
            .find_timeline_element_from_id(id)
            .ok_or(ScheduleError::TimelineElementNotFound { element_id: id })?
            .id();

        self.d.transition_to_running(
            self.current_train_path_id,
            elem_id,
            now,
            self.prev_train_path_id,
            self.prev_timeline_element_id,
        );

        Ok(())
    }
}
