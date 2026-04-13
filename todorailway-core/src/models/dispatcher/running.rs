use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    dispatcher::{stopping, TrainDispatcher},
    error::ScheduleError,
    validated::{ValidatedTimeRange, ValidatedTimelineElement},
    CoreError,
};

pub(crate) struct RunningOps<'a> {
    pub(crate) d: &'a mut TrainDispatcher,
    pub(crate) train_path_id: Uuid,
    pub(crate) timeline_element_id: Uuid,
    pub(crate) element_start: DateTime<Utc>,
}
impl<'a> RunningOps<'a> {
    /// -> stopping
    pub(crate) fn finish_current_active_timeline_element(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        // 1. elementがそもそも運行中かどうか確認
        // これはdispatcher側のas_runnnig()で検査。

        // 2. 実績の整合性をTimeRange型のコンストラクタ経由で確認

        let actual_time_range = ValidatedTimeRange::new(self.element_start, now)?;

        // 3. 運行中のelementやそれを内包するpathがscheduleに存在するか確認
        let train_path = self
            .d
            .schedule
            .find_train_path_mut_from_id(self.train_path_id)?;

        let timeline_element = train_path
            .timeline_elements_mut()
            .find(|elem| *elem.id() == self.timeline_element_id)
            .ok_or(ScheduleError::TimelineElementNotFound {
                element_id: self.timeline_element_id,
            })?;

        // 4. timeline_elementがsegmentならば実績を保存
        if let ValidatedTimelineElement::Segment(s) = timeline_element {
            s.time_manager_mut().set_actual(actual_time_range);
        };

        // 5. リセット
        self.d.previous_timeline_element_id = Some(self.timeline_element_id);
        self.d.transition_to_stopping(self.train_path_id);

        Ok(())
    }
}
