use chrono::{DateTime, Utc};
use nonempty::NonEmpty;
use todorailway_contracts::{RawTrainPath, TrainType};
use uuid::Uuid;

use crate::{
    error::{CoreError, ScheduleError, ValidationError},
    models::{time::TimeRange, validated::ValidatedTimelineElement},
};

#[derive(Debug, Clone)]
pub struct ValidatedTrainPath {
    id: Uuid,
    name: String,
    train_type: TrainType,
    updated_at: Option<DateTime<Utc>>,
    timeline_elements: NonEmpty<ValidatedTimelineElement>,
    planned_time_range: TimeRange,
}
impl ValidatedTrainPath {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn try_new(
        id: Uuid,
        name: String,
        train_type: TrainType,
        updated_at: Option<DateTime<Utc>>,
        mut timeline_elements: Vec<ValidatedTimelineElement>,
    ) -> Result<Self, CoreError> {
        Self::format_timeline_elements(&mut timeline_elements)?;
        let timeline_elements = NonEmpty::from_vec(timeline_elements)
            .ok_or(ValidationError::EmptyTrainPath { name: name.clone() })?;

        // ソート済みだから最初の要素の開始時間、最後の要素の終了時間を取得するだけで足る
        let start = timeline_elements
            .first()
            .planned_time_range()
            .start_and_end()
            .0;
        let end = timeline_elements
            .last()
            .planned_time_range()
            .start_and_end()
            .1;

        let planned_time_range = TimeRange::new(start, end)?;

        Ok(Self {
            id,
            name,
            train_type,
            updated_at,
            timeline_elements,
            planned_time_range,
        })
    }

    // ----------------------
    // Raw書き出し
    // ----------------------
    pub fn into_raw(self) -> RawTrainPath {
        RawTrainPath {
            id: self.id,
            name: self.name,
            train_type: self.train_type,
            updated_at: self.updated_at,
            timeline_elements: self
                .timeline_elements
                .into_iter()
                .map(|el| el.into_raw())
                .collect(),
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub fn id(&self) -> &Uuid {
        &self.id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn train_type(&self) -> &TrainType {
        &self.train_type
    }
    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }
    pub fn timeline_elements(&self) -> impl Iterator<Item = &ValidatedTimelineElement> {
        self.timeline_elements.iter()
    }
    pub fn timeline_elements_mut(&mut self) -> impl Iterator<Item = &mut ValidatedTimelineElement> {
        self.timeline_elements.iter_mut()
    }
    pub fn planned_time_range(&self) -> &TimeRange {
        &self.planned_time_range
    }

    // ----------------------
    // 検索系メソッド
    // ----------------------

    pub fn find_timeline_element_from_id(&self, id: Uuid) -> Option<&ValidatedTimelineElement> {
        self.timeline_elements().find(|elem| *elem.id() == id)
    }
    pub fn find_timeline_element_mut_from_id(
        &mut self,
        id: Uuid,
    ) -> Option<&mut ValidatedTimelineElement> {
        self.timeline_elements_mut().find(|elem| *elem.id() == id)
    }
    pub fn find_timeline_element_from_now(
        &self,
        now: DateTime<Utc>,
    ) -> Option<&ValidatedTimelineElement> {
        self.timeline_elements()
            .find(|elem| elem.planned_time_range().is_active(now))
    }
    pub fn find_timeline_element_mut_from_now(
        &mut self,
        now: DateTime<Utc>,
    ) -> Option<&mut ValidatedTimelineElement> {
        self.timeline_elements_mut()
            .find(|elem| elem.planned_time_range().is_active(now))
    }

    /// idの次のtimeline_elementがほしければnth=0としよう。
    pub fn find_nth_timeline_element_based_on_id(
        &self,
        id: Uuid,
        nth: usize,
    ) -> Result<Option<&ValidatedTimelineElement>, CoreError> {
        let current_index = self
            .timeline_elements()
            .position(|path| *path.id() == id)
            .ok_or(ScheduleError::TrainPathNotFound { path_id: id })?;

        // 1 は、idの次からカウントするため
        Ok(self.timeline_elements().nth(current_index + 1 + nth))
    }
    /// idの次のtimeline_elementがほしければnth=0としよう。
    pub fn find_nth_timeline_element_mut_based_on_id(
        &mut self,
        id: Uuid,
        nth: usize,
    ) -> Result<Option<&mut ValidatedTimelineElement>, CoreError> {
        let current_index = self
            .timeline_elements()
            .position(|path| *path.id() == id)
            .ok_or(ScheduleError::TrainPathNotFound { path_id: id })?;

        // 1 は、idの次からカウントするため
        Ok(self.timeline_elements_mut().nth(current_index + 1 + nth))
    }
    /// 最初のTrainPathの不変参照を返す。NonEmptyから検索するため必ず存在する。
    pub fn find_first_timeline_element(&self) -> &ValidatedTimelineElement {
        self.timeline_elements.first()
    }
    /// 最初のTrainPathの可変参照を返す。NonEmptyから検索するため必ず存在する。
    pub fn find_first_timeline_element_mut(&mut self) -> &mut ValidatedTimelineElement {
        self.timeline_elements.first_mut()
    }

    // ----------------------
    // その他公開関数
    // ----------------------

    // ----------------------
    // プライベートメソッド
    // ----------------------
    fn format_timeline_elements(
        timeline_elements: &mut [ValidatedTimelineElement],
    ) -> Result<(), CoreError> {
        // start_timeが同一なものが複数生成されることは論理的にありえない理由
        // 1. TimeRangeでstartとendが同一でないことを保証。
        // 2. prev_end == next_startでない場合はすべてエラーになる。
        // 2つの要素のstart_timeが同一である場合、前の要素がstart_time=end_timeでないと2.を満たさないが、start_time=end_timeを満たすと、1.に違反するため。
        // だから、sort_by_keyを使っても大丈夫なのだ。
        timeline_elements.sort_by_key(|s| s.planned_time_range().start_and_end().0);

        for w in timeline_elements.windows(2) {
            // 学習メモ: イテレータのwindowsは、引数のusize分だけ要素を借用する。SQLのwindowsにも似てる？
            let (prev, next) = (&w[0], &w[1]);

            let (prev_end, next_start) = (
                prev.planned_time_range().start_and_end().1,
                next.planned_time_range().start_and_end().0,
            );

            if prev_end == next_start {
                continue;
            }

            return Err(ValidationError::NotConsistentTrainPath {
                prev_end,
                next_start,
            }
            .into());
        }
        Ok(())
    }
}

impl From<&ValidatedTrainPath> for RawTrainPath {
    fn from(validated: &ValidatedTrainPath) -> Self {
        Self {
            id: *validated.id(),
            name: validated.name().to_string(),
            train_type: validated.train_type().clone(),
            updated_at: validated.updated_at().copied(),
            timeline_elements: validated.timeline_elements().map(Into::into).collect(),
        }
    }
}
