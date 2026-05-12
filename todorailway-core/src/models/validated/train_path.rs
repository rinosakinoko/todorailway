use chrono::{DateTime, Utc};
use nonempty::NonEmpty;
use todorailway_types::TrainType;
use uuid::Uuid;

use crate::{
    error::{CoreError, ScheduleError, ValidationError},
    models::raw::RawTrainPath,
    models::validated::{ValidatedTimeRange, ValidatedTimelineElement},
};

#[derive(Debug, Clone)]
pub struct ValidatedTrainPath {
    id: Uuid,
    name: String,
    train_type: TrainType,
    updated_at: Option<DateTime<Utc>>,
    timeline_elements: NonEmpty<ValidatedTimelineElement>,
    planned_time_range: ValidatedTimeRange,
}
impl ValidatedTrainPath {
    // ----------------------
    // コンストラクター
    // ----------------------
    ///
    /// ## Errors
    /// - `timeline_elements`の隣接する要素のうち、前の要素の終了時間と次の要素の開始時間が同一でないものが存在する場合は、`ValidationError::NotConsistentTrainPath`エラーを返す。隣接するtimeline_element要素同士は連続していなければならない。
    /// - 隣り合う`timeline_element`は、両方ともSegmentであってはならない。Segment同士が隣接している場合は、両者の間にBufferが必要であるため、`ValidationError::BufferNeededBetweenSegments`エラーを返す。
    ///   - なお、Buffer同士が隣接していることは問題ない。
    /// - `timeline_elements`が空の場合は、`ValidationError::EmptyTrainPath`エラーを返す。
    /// - `timeline_elements`の最初の要素の開始時間と最後の要素の終了時間をもとに生成される`planned_time_range`が不正な場合は、`ValidationError::InvalidTimeRange`エラーを返す。が、このエラーは発生しないと考えていい。format_timeline_element()の段階で弾くことができるので。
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

        let planned_time_range = ValidatedTimeRange::new(start, end)?;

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
    pub fn planned_time_range(&self) -> &ValidatedTimeRange {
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

    ///
    /// ## Todo
    /// - 現状O(n)+O(n)の実装なので余力があれば改善しよう
    ///
    /// ## Errors
    /// - `id`に対応するtimeline_elementが存在しない場合は、ScheduleError::TimelineElementNotFoundエラーを返す。
    /// - 次の要素が存在しない場合は、Noneを返す。
    pub fn find_next_timeline_element_based_on_id(
        &self,
        id: Uuid,
    ) -> Result<Option<&ValidatedTimelineElement>, ScheduleError> {
        let current_index = self
            .timeline_elements()
            .position(|elem| *elem.id() == id)
            .ok_or(ScheduleError::TimelineElementNotFound { element_id: id })?;
        // 1 は、idの次からカウントするため
        Ok(self.timeline_elements().nth(current_index + 1))
    }

    pub fn find_following_timeline_element_after_id<'a>(
        &'a self,
        id: Uuid,
    ) -> impl Iterator<Item = &ValidatedTimelineElement> + 'a {
        self.timeline_elements()
            .skip_while(move |elem| *elem.id() != id) // idが一致するまでスキップ // moveでidをクロージャー内にキャプチャしている
            .skip(1) // 一致したら次の要素からイテレートするためにさらに1つスキップ
    }

    /// idの次のtimeline_elementがほしければnth=0としよう。
    ///
    /// ## Todo
    /// - 現状O(n)+O(n)の実装なので余力があれば改善しよう
    ///
    /// ## Errors
    /// - `id`に対応するtimeline_elementが存在しない場合は、ScheduleError::TimelineElementNotFoundエラーを返す。
    /// - 次の要素が存在しない場合は、Noneを返す。
    pub fn find_nth_timeline_element_based_on_id(
        &self,
        id: Uuid,
        nth: usize,
    ) -> Result<Option<&ValidatedTimelineElement>, ScheduleError> {
        let current_index = self
            .timeline_elements()
            .position(|elem| *elem.id() == id)
            .ok_or(ScheduleError::TimelineElementNotFound { element_id: id })?;
        // 1 は、idの次からカウントするため
        Ok(self.timeline_elements().nth(current_index + 1 + nth))
    }
    /// idの次のtimeline_elementがほしければnth=0としよう。
    ///
    /// ## Todo
    /// - 現状O(n)+O(n)の実装なので余力があれば改善しよう
    ///
    /// ## Errors
    /// - `id`に対応するtimeline_elementが存在しない場合は、ScheduleError::TimelineElementNotFoundエラーを返す。
    /// - 次の要素が存在しない場合は、Noneを返す。
    pub fn find_nth_timeline_element_mut_based_on_id(
        &mut self,
        id: Uuid,
        nth: usize,
    ) -> Result<Option<&mut ValidatedTimelineElement>, ScheduleError> {
        let current_index = self
            .timeline_elements()
            .position(|elem| *elem.id() == id)
            .ok_or(ScheduleError::TimelineElementNotFound { element_id: id })?;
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
    ///
    /// ## Errors
    /// - `timeline_elements`の要素のうち、隣接する要素のうち、前の要素の終了時間と次の要素の開始時間が同一でないものが存在する場合は、`ValidationError::NotConsistentTrainPath`エラーを返す。隣接するtimeline_element要素同士は連続していなければならない。
    /// - 隣り合う`timeline_element`は、両方ともSegmentであってはならない。Segment同士が隣接している場合は、両者の間にBufferが必要であるため、`ValidationError::BufferNeededBetweenSegments`エラーを返す。
    ///   - なお、Buffer同士が隣接していることは問題ない。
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

            if let (ValidatedTimelineElement::Segment(_), ValidatedTimelineElement::Segment(_)) =
                (prev, next)
            {
                return Err(ValidationError::BufferNeededBetweenSegments {
                    prev_id: *prev.id(),
                    next_id: *next.id(),
                }
                .into());
            };

            let (prev_end, next_start) = (
                prev.planned_time_range().end(),
                next.planned_time_range().start(),
            );

            if prev_end != next_start {
                return Err(ValidationError::NotConsistentTrainPath {
                    prev_end,
                    next_start,
                }
                .into());
            }
        }
        Ok(())
    }
}

impl TryFrom<RawTrainPath> for ValidatedTrainPath {
    type Error = CoreError;
    fn try_from(raw: RawTrainPath) -> Result<Self, Self::Error> {
        let id = raw.id;
        let name = raw.name;
        let train_type = raw.train_type;
        let updated_at = raw.updated_at;

        // format_timeline_elementsの中でソートされるから順番は気にしなくていい。
        let timeline_elements: Vec<ValidatedTimelineElement> = raw
            .timeline_elements
            .into_iter()
            .map(ValidatedTimelineElement::try_from)
            .collect::<Result<Vec<ValidatedTimelineElement>, CoreError>>()?;

        Self::try_new(id, name, train_type, updated_at, timeline_elements)
    }
}

#[cfg(test)]
mod tests {
    use crate::models::validated::{ValidatedBuffer, ValidatedSegment, ValidatedTimeManager};
    use chrono::{Datelike, TimeZone};

    use super::*;

    #[test]
    fn train_path_ok_seg_first() {
        let result = try_new_path(vec![
            seg_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
            buf_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
            seg_on_today(utc_today(10, 20, 0), utc_today(10, 50, 0)),
            buf_on_today(utc_today(10, 50, 0), utc_today(11, 30, 0)),
        ]);
        assert!(result.is_ok());
    }
    #[test]
    fn train_path_ok_buf_first() {
        let result = try_new_path(vec![
            buf_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
            seg_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
            buf_on_today(utc_today(10, 20, 0), utc_today(10, 50, 0)),
            seg_on_today(utc_today(10, 50, 0), utc_today(11, 30, 0)),
        ]);
        assert!(result.is_ok());
    }
    #[test]
    fn train_path_ok_buffer_adjacent() {
        let result = try_new_path(vec![
            seg_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
            buf_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
            buf_on_today(utc_today(10, 20, 0), utc_today(10, 50, 0)),
            seg_on_today(utc_today(10, 50, 0), utc_today(11, 30, 0)),
        ]);
        assert!(result.is_ok());
    }

    #[test]
    fn train_path_ok_reverse_order() {
        // 順番がぐちゃぐちゃでも、format_timeline_elements()の中でソートされるから大丈夫なはず。
        let result_reversed = try_new_path(vec![
            buf_on_today(utc_today(10, 20, 0), utc_today(10, 50, 0)),
            buf_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
            seg_on_today(utc_today(10, 50, 0), utc_today(11, 30, 0)),
            seg_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
        ]);
        assert!(&result_reversed.is_ok());

        let result_sorted = try_new_path(vec![
            buf_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
            seg_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
            buf_on_today(utc_today(10, 20, 0), utc_today(10, 50, 0)),
            seg_on_today(utc_today(10, 50, 0), utc_today(11, 30, 0)),
        ]);

        result_reversed
            .unwrap()
            .timeline_elements()
            .zip(result_sorted.unwrap().timeline_elements())
            .for_each(|(elem_reversed, elem_sorted)| {
                assert_eq!(
                    elem_reversed.planned_time_range().start_and_end(),
                    elem_sorted.planned_time_range().start_and_end()
                );
            });
    }

    #[test]
    fn train_path_ng_not_consistent() {
        let result_space_between_elem = try_new_path(vec![
            seg_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
            buf_on_today(utc_today(10, 0, 0), utc_today(10, 30, 0)),
        ]);
        assert!(matches!(
            result_space_between_elem,
            Err(CoreError::ValidationError(
                ValidationError::NotConsistentTrainPath { .. }
            ))
        ));

        let result_next_starts_before_prev_ends = try_new_path(vec![
            seg_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
            buf_on_today(utc_today(9, 40, 0), utc_today(10, 30, 0)),
        ]);
        assert!(matches!(
            result_next_starts_before_prev_ends,
            Err(CoreError::ValidationError(
                ValidationError::NotConsistentTrainPath { .. }
            ))
        ));
    }

    #[test]
    fn train_path_ng_empty() {
        let result = try_new_path(vec![]);
        assert!(matches!(
            result,
            Err(CoreError::ValidationError(
                ValidationError::EmptyTrainPath { .. }
            ))
        ));
    }

    #[test]
    fn train_path_ng_buffer_needed() {
        let result = try_new_path(vec![
            seg_on_today(utc_today(9, 0, 0), utc_today(9, 50, 0)),
            seg_on_today(utc_today(9, 50, 0), utc_today(10, 20, 0)),
        ]);
        assert!(matches!(
            result,
            Err(CoreError::ValidationError(
                ValidationError::BufferNeededBetweenSegments { .. }
            ))
        ));
    }

    // ================
    // 以下ヘルパー関数
    // ================

    fn mock_except_elem() -> (Uuid, String, TrainType, Option<DateTime<Utc>>) {
        let id = Uuid::new_v4();
        let name = "test_train_path".to_string();
        let train_type = TrainType::Local;
        let updated_at = None;

        (id, name, train_type, updated_at)
    }

    fn utc_today(hh: u32, mm: u32, ss: u32) -> DateTime<Utc> {
        let today = Utc::now();
        let (y, m, d) = (today.year(), today.month(), today.day());
        Utc.with_ymd_and_hms(y, m, d, hh, mm, ss).unwrap()
    }

    fn seg_on_today(start: DateTime<Utc>, end: DateTime<Utc>) -> ValidatedTimelineElement {
        let time_manager =
            ValidatedTimeManager::new(ValidatedTimeRange::new(start, end).unwrap(), None, None);
        ValidatedTimelineElement::Segment(ValidatedSegment::new(
            Uuid::new_v4(),
            "s1".to_string(),
            None,
            time_manager,
            None,
        ))
    }

    fn buf_on_today(start: DateTime<Utc>, end: DateTime<Utc>) -> ValidatedTimelineElement {
        ValidatedTimelineElement::Buffer(ValidatedBuffer::new(
            Uuid::new_v4(),
            None,
            ValidatedTimeRange::new(start, end).unwrap(),
        ))
    }

    fn try_new_path(
        timeline_elements: Vec<ValidatedTimelineElement>,
    ) -> Result<ValidatedTrainPath, CoreError> {
        let (id, name, train_type, updated_at) = mock_except_elem();
        ValidatedTrainPath::try_new(id, name, train_type, updated_at, timeline_elements)
    }
}
