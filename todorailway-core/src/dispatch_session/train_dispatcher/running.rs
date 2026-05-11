use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    dispatch_session::train_dispatcher::TrainDispatcher,
    error::ScheduleError,
    models::validated::{ValidatedSchedule, ValidatedTimeRange, ValidatedTimelineElement},
    CoreError,
};

pub(crate) struct RunningOps<'a> {
    pub(crate) d: &'a mut TrainDispatcher,
    pub(crate) current_train_path_id: Uuid,
    pub(crate) current_timeline_element_id: Uuid,
    pub(crate) current_element_start: DateTime<Utc>,
    pub(crate) prev_train_path_id: Option<Uuid>,
    pub(crate) prev_timeline_element_id: Option<Uuid>,
}
impl<'a> RunningOps<'a> {
    /// -> stopping
    ///
    /// ## Errors
    /// - 普通なら成功します。エラーが返ってきたら何かしらのバグだと思ってもろて。
    /// - 実績時間の整合性、開始時刻と終了時刻の前後関係などは、ValidatedTimeRangeのコンストラクタで検査することにする。よって終了時刻が開始時刻と同じかそれよりも過去の日時であれば、ValidationError::InvalidTimeRangeエラーを返す。まあほぼ無いと思うけど。あったらバグだと思うので修正しよう。
    /// - StoppingまたはRunning状態の際、運行中として保持しているpath_idやelement_idに対応するtrain_pathやtimeline_elementがscheduleに存在しない場合は、それぞれScheduleError::TrainPathNotFoundエラーやScheduleError::TimelineElementNotFoundエラーを返す。ほとんどこのエラーは発生しないが、発生したとしたら、異常な状態になっているので、アプリを再起動させたりしよう。
    pub(crate) fn finish_current_active_timeline_element(
        &mut self,
        schedule: &mut ValidatedSchedule,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        // 1. elementがそもそも運行中かどうか確認
        // これはdispatcher側のas_runnnig()で検査。

        // 2. 実績の整合性をTimeRange型のコンストラクタ経由で確認

        let actual_time_range = ValidatedTimeRange::new(self.current_element_start, now)?;

        // 3. 運行中のelementやそれを内包するpathがscheduleに存在するか確認
        let train_path = schedule
            .find_train_path_mut_from_id(self.current_train_path_id)
            .ok_or(ScheduleError::TrainPathNotFound {
                path_id: self.current_train_path_id,
            })?;

        let timeline_element = train_path
            .timeline_elements_mut()
            .find(|elem| *elem.id() == self.current_timeline_element_id)
            .ok_or(ScheduleError::TimelineElementNotFound {
                element_id: self.current_timeline_element_id,
            })?;

        // 4. timeline_elementがsegmentならば実績を保存
        if let ValidatedTimelineElement::Segment(s) = timeline_element {
            s.time_manager_mut().set_actual(actual_time_range);
        };

        // 5. リセット
        self.prev_timeline_element_id = Some(self.current_timeline_element_id);
        self.d.transition_to_stopping(
            self.current_train_path_id,
            self.prev_train_path_id,
            self.prev_timeline_element_id,
        );

        Ok(())
    }
}
