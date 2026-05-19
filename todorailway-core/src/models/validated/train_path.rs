use chrono::{DateTime, Utc};
use nonempty::NonEmpty;
use todorailway_types::{TimelineElementId, TrainPathId, TrainType};

use crate::{
    error::CoreError,
    models::{
        raw::RawTrainPath,
        validated::{
            error::{NotFoundInScheduleError, ValidationError},
            ValidatedModelError, ValidatedTimeRange, ValidatedTimelineElement,
        },
    },
};

#[derive(Debug, Clone)]
pub struct ValidatedTrainPath {
    id: TrainPathId,
    name: String,
    train_type: TrainType,
    updated_at: Option<DateTime<Utc>>,
    timeline_elements: NonEmpty<ValidatedTimelineElement>,
    time_range: ValidatedTimeRange,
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
    /// - `timeline_elements`の最初の要素の開始時間と最後の要素の終了時間をもとに生成される`time_range`が不正な場合は、`ValidationError::InvalidTimeRange`エラーを返す。が、このエラーは発生しないと考えていい。format_timeline_element()の段階で弾くことができるので。
    pub fn try_new(
        id: TrainPathId,
        name: String,
        train_type: TrainType,
        updated_at: Option<DateTime<Utc>>,
        mut timeline_elements: Vec<ValidatedTimelineElement>,
    ) -> Result<Self, ValidatedModelError> {
        Self::format_timeline_elements(&mut timeline_elements)?;
        let timeline_elements =
            NonEmpty::from_vec(timeline_elements).ok_or(ValidationError::EmptyTrainPath {
                name: name.clone(),
                id,
            })?;

        // ソート済みだから最初の要素の開始時間、最後の要素の終了時間を取得するだけで足る
        let start = timeline_elements.first().time_range().start_and_end().0;
        let end = timeline_elements.last().time_range().start_and_end().1;

        let time_range = ValidatedTimeRange::new(start, end)?;

        Ok(Self {
            id,
            name,
            train_type,
            updated_at,
            timeline_elements,
            time_range,
        })
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub fn id(&self) -> &TrainPathId {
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
    pub fn time_range(&self) -> &ValidatedTimeRange {
        &self.time_range
    }

    // ----------------------
    // 検索系メソッド
    // ----------------------

    pub fn find_timeline_element_from_id(
        &self,
        id: TimelineElementId,
    ) -> Option<&ValidatedTimelineElement> {
        self.timeline_elements().find(|elem| *elem.id() == id)
    }

    pub fn find_timeline_element_from_now(
        &self,
        now: DateTime<Utc>,
    ) -> Option<&ValidatedTimelineElement> {
        self.timeline_elements()
            .find(|elem| elem.time_range().is_active(now))
    }

    ///
    /// ## Errors
    /// - `id`に対応するtimeline_elementが存在しない場合は、NotFoundInScheduleError::TimelineElementエラーを返す。
    /// - 次の要素が存在しない場合は、Noneを返す。
    pub fn find_next_timeline_element_based_on_id(
        &self,
        id: TimelineElementId,
    ) -> Result<Option<&ValidatedTimelineElement>, ValidatedModelError> {
        let mut elems = self.timeline_elements();

        elems
            .find(|elem| elem.id() == &id)
            .ok_or(NotFoundInScheduleError::TimelineElement { element_id: id })?;

        Ok(elems.next())
    }

    /// `id`に対応するtimeline_elementの次のtimeline_element以降の要素を返すイテレータを返す。最後の要素のidが渡された場合、空のイテレータを返す。
    /// ## Errors
    /// - `id`に対応するtimeline_elementが存在しない場合は、NotFoundInScheduleError::TimelineElementエラーを返す。
    pub fn find_following_timeline_elements_after_id<'a>(
        &'a self,
        id: TimelineElementId,
    ) -> Result<impl Iterator<Item = &'a ValidatedTimelineElement> + 'a, ValidatedModelError> {
        let mut elems = self.timeline_elements();

        elems
            .find(|elem| elem.id() == &id)
            .ok_or(NotFoundInScheduleError::TimelineElement { element_id: id })?;

        Ok(elems)
    }

    /// idの次のtimeline_elementがほしければnth=0としよう。
    ///
    /// ## Todo
    /// - 現状O(n)+O(n)の実装なので余力があれば改善しよう
    ///
    /// ## Errors
    /// - `id`に対応するtimeline_elementが存在しない場合は、NotFoundInScheduleError::TimelineElementエラーを返す。
    /// - 次の要素が存在しない場合は、Noneを返す。
    pub fn find_nth_timeline_element_based_on_id(
        &self,
        id: TimelineElementId,
        nth: usize,
    ) -> Result<Option<&ValidatedTimelineElement>, ValidatedModelError> {
        let current_index = self
            .timeline_elements()
            .position(|elem| *elem.id() == id)
            .ok_or(NotFoundInScheduleError::TimelineElement { element_id: id })?;
        // 1 は、idの次からカウントするため
        Ok(self.timeline_elements().nth(current_index + 1 + nth))
    }

    /// 最初のTrainPathの不変参照を返す。NonEmptyから検索するため必ず存在する。
    pub fn find_first_timeline_element(&self) -> &ValidatedTimelineElement {
        self.timeline_elements.first()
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
    ) -> Result<(), ValidatedModelError> {
        // start_timeが同一なものが複数生成されることは論理的にありえない理由
        // 1. TimeRangeでstartとendが同一でないことを保証。
        // 2. prev_end == next_startでない場合はすべてエラーになる。
        // 2つの要素のstart_timeが同一である場合、前の要素がstart_time=end_timeでないと2.を満たさないが、start_time=end_timeを満たすと、1.に違反するため。
        // だから、sort_by_keyを使っても大丈夫なのだ。
        timeline_elements.sort_by_key(|s| s.time_range().start_and_end().0);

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

            let (prev_end, next_start) = (prev.time_range().end(), next.time_range().start());

            if prev_end != next_start {
                return Err(ValidationError::NotConsistentTrainPath {
                    prev_id: *prev.id(),
                    next_id: *next.id(),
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
    type Error = ValidatedModelError;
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
            .collect::<Result<Vec<ValidatedTimelineElement>, ValidatedModelError>>()?;

        Self::try_new(id, name, train_type, updated_at, timeline_elements)
    }
}

#[cfg(test)]
mod validation_tests;

#[cfg(test)]
mod search_tests;
