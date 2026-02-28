use crate::{
    error::{ScheduleError, ValidationError},
    models::{
        common::{
            TaskStatus, TimeManager, TimeManagerRawParts, TimeRange, TimelineElementStatus,
            TrainType,
        },
        raw::{RawBuffer, RawSchedule, RawSegment, RawTask, RawTimelineElement, RawTrainPath},
    },
};
use chrono::{DateTime, Utc};
use nonempty::NonEmpty;
use uuid::Uuid;

// 検討メモ

// 1. 時間の扱いイムゾーン情報を持ち、UI上では現地時間で表示する
// 1つのValidatedScheduleの最大時間は24時間

// 2. 型
// Raw系はJSONからそのま
// すべてDateTime<Utc>で扱う
// Raw系はJSONデータそのままの型
// Validated系は検証済み確定版としての型
// Editing系は編集中の型
// Running系は運行中の型
// 型変換の際は、必ずValidatedを介して行う。つまり、parse系関数は必ず、引数か戻り値どちらかにValidated系が含まれる。

// Running: ValidatedSchedule を .clone() して内部に保持。実績（Actual）は、そのコピーの中の TimeManager を直接書き換える。

// Editing: ValidatedSchedule を元に、フィールドがすべて Option や String になっている「編集用バッファ（EditingSchedule）」を作り、保存ボタンを押した時に再び validate_schedule_from_raw のような検問所を通す。

// 以下のような特徴を使い分けようぜって感じ
// 項目,内包 (Ownership / Clone),読み取り (Reference / Arc)
// 整合性,計画を「今この瞬間のコピー」として固定できる。,常に最新の「マスター計画」を参照できる。
// 柔軟性,Running中に計画自体を自由に書き換えられる。,計画を書き換えるには複雑な差分管理が必要。
// コスト,メモリ使用量が2倍になる。,メモリ効率は最高だが、ライフタイム管理が大変。
// 安全性,実行中のミスが元の計画を汚染しない。,誤って共有データを変えるリスク（Arcなら防げる）。

#[derive(Debug, Clone)]
pub struct ValidatedSchedule {
    id: Uuid,
    name: String,
    note: Option<String>,
    is_archived: bool,
    updated_at: Option<DateTime<Utc>>,
    train_paths: NonEmpty<ValidatedTrainPath>,
    tasks: Vec<ValidatedTask>,
    planned_time_range: TimeRange,
}
impl ValidatedSchedule {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub(crate) fn try_new(
        id: Uuid,
        name: String,
        note: Option<String>,
        is_archived: bool,
        updated_at: Option<DateTime<Utc>>,
        mut train_paths: Vec<ValidatedTrainPath>,
        tasks: Vec<ValidatedTask>,
    ) -> Result<Self, ValidationError> {
        // 1. Path同士の整合性をチェク
        Self::format_train_paths(&mut train_paths)?;
        let train_paths = NonEmpty::from_vec(train_paths)
            .ok_or(ValidationError::EmptySchedule { name: name.clone() })?;

        // ソート済みだから最初の要素の開始時間、最後の要素の終了時間を取得するだけで足る
        let start = train_paths.first().planned_time_range().start_and_end().0;
        let end = train_paths.last().planned_time_range().start_and_end().1;

        // TODO: サマータイムの切り替わり日をまたぐとバグが発生する可能性。修正しよう。
        if (end - start).num_hours() > 24 {
            return Err(ValidationError::TooLongSchedule { start, end });
        }

        // 2. segment_idを持っているなら、そのIDを持つSegmentが存在するかチェック

        for task in &tasks {
            if let Some(segment_id) = task.segment_id {
                let is_valid_segment_id = train_paths
                    .iter()
                    .any(|path| path.find_timeline_element_from_id(segment_id).is_some());

                if !is_valid_segment_id {
                    return Err(ValidationError::TaskHasInvalidSegmentId { segment_id });
                }
            };
        }

        let planned_time_range = TimeRange::new(start, end)?;
        Ok(Self {
            id,
            name,
            note,
            is_archived,
            updated_at,
            train_paths,
            tasks,
            planned_time_range,
        })
    }

    // ----------------------
    // Raw書き出し
    // ----------------------

    pub(crate) fn into_raw(self) -> RawSchedule {
        RawSchedule {
            id: self.id,
            name: self.name,
            note: self.note,
            is_archived: self.is_archived,
            updated_at: self.updated_at,
            train_paths: self
                .train_paths
                .into_iter()
                .map(|path| path.into_raw())
                .collect(),
            tasks: self.tasks.into_iter().map(|task| task.into_raw()).collect(),
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub(crate) fn id(&self) -> &Uuid {
        &self.id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn is_archived(&self) -> bool {
        self.is_archived
    }
    pub(crate) fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }

    pub(crate) fn train_paths(&self) -> impl Iterator<Item = &ValidatedTrainPath> {
        // 学習メモ：イテレータを返すことで、内部のNonEmptyを隠蔽し、カプセル化を強固にすることができる。それに使い手からしてもVecにもNonEmptyにもcollectできるから便利。
        // impl Iterator<Item = T>という書き方は比較的新しいもの。
        // ジェネリック型引数の部分で関連型を指定しているのですな。
        self.train_paths.iter()
    }

    pub(crate) fn train_paths_mut(&mut self) -> impl Iterator<Item = &mut ValidatedTrainPath> {
        // 学習メモ：イテレータを返すことで、内部のNonEmptyを隠蔽し、カプセル化を強固にすることができる。それに使い手からしてもVecにもNonEmptyにもcollectできるから便利。
        // impl Iterator<Item = T>という書き方は比較的新しいもの。
        // ジェネリック型引数の部分で関連型を指定しているのですな。
        self.train_paths.iter_mut()
    }

    pub(crate) fn tasks(&self) -> impl Iterator<Item = &ValidatedTask> {
        self.tasks.iter()
    }

    pub(crate) fn tasks_mut(&mut self) -> impl Iterator<Item = &mut ValidatedTask> {
        self.tasks.iter_mut()
    }
    pub(crate) fn planned_time_range(&self) -> &TimeRange {
        &self.planned_time_range
    }

    // ----------------------
    // 検索系メソッド
    // ----------------------

    // 学習メモ：密結合になりすぎないように気をつけよう。検索系メソッドは自身の子フィールド内に限るのが吉。孫フィールドが気になるなら、一回子フィールドを経由してから検索しよう。デメテルの法則（最小知識の原則）
    // 学習メモ：「不変参照用と可変参照用の2つのメソッドを定義すること」はRustの標準的なお作法
    pub(crate) fn find_train_path_from_id(
        &self,
        id: Uuid,
    ) -> Result<&ValidatedTrainPath, ScheduleError> {
        self.train_paths()
            .find(|&path| *path.id() == id)
            .ok_or(ScheduleError::TrainPathNotFound { path_id: id })
    }
    pub(crate) fn find_train_path_mut_from_id(
        &mut self,
        id: Uuid,
    ) -> Result<&mut ValidatedTrainPath, ScheduleError> {
        self.train_paths_mut()
            .find(|path| *path.id() == id)
            .ok_or(ScheduleError::TrainPathNotFound { path_id: id })
    }

    pub(crate) fn find_train_path_from_now(
        &self,
        now: DateTime<Utc>,
    ) -> Option<&ValidatedTrainPath> {
        self.train_paths()
            .find(|&path| path.planned_time_range().is_active(now))
    }
    pub(crate) fn find_train_path_mut_from_now(
        &mut self,
        now: DateTime<Utc>,
    ) -> Option<&mut ValidatedTrainPath> {
        self.train_paths_mut()
            .find(|path| path.planned_time_range().is_active(now))
    }

    /// idの次のtrain_pathがほしければnth=0としよう。
    pub(crate) fn find_nth_train_path_based_on_id(
        &self,
        id: Uuid,
        nth: usize,
    ) -> Result<Option<&ValidatedTrainPath>, ScheduleError> {
        let current_index = self
            .train_paths()
            .position(|path| *path.id() == id)
            .ok_or(ScheduleError::TrainPathNotFound { path_id: id })?;

        // 1 は、idの次からカウントするため
        Ok(self.train_paths().nth(current_index + 1 + nth))
    }
    /// idの次のtrain_pathがほしければnth=0としよう。
    pub(crate) fn find_nth_train_path_mut_based_on_id(
        &mut self,
        id: Uuid,
        nth: usize,
    ) -> Result<Option<&mut ValidatedTrainPath>, ScheduleError> {
        let current_index = self
            .train_paths()
            .position(|path| *path.id() == id)
            .ok_or(ScheduleError::TrainPathNotFound { path_id: id })?;

        // 1 は、idの次からカウントするため
        Ok(self.train_paths_mut().nth(current_index + 1 + nth))
    }
    /// 最初のTrainPathの不変参照を返す。NonEmptyから検索するため必ず存在する。
    pub(crate) fn find_first_train_path(&self) -> &ValidatedTrainPath {
        self.train_paths.first()
    }
    /// 最初のTrainPathの可変参照を返す。NonEmptyから検索するため必ず存在する。
    pub(crate) fn find_first_train_path_mut(&mut self) -> &mut ValidatedTrainPath {
        self.train_paths.first_mut()
    }

    // ----------------------
    // プライベートメソッド
    // ----------------------
    fn format_train_paths(train_paths: &mut [ValidatedTrainPath]) -> Result<(), ValidationError> {
        train_paths.sort_by_key(|s| s.planned_time_range().start_and_end().0);

        for w in train_paths.windows(2) {
            // 学習メモ: イテレータのwindowsは、引数のusize分だけ要素を借用する。SQLのwindowsにも似てる？
            let (prev, next) = (&w[0], &w[1]);

            let (prev_end, next_start) = (
                prev.planned_time_range().start_and_end().1,
                next.planned_time_range().start_and_end().0,
            );

            if prev_end <= next_start {
                // train_path同士の空白時間は許容
                continue;
            }

            return Err(ValidationError::NotConsistentSchedule {
                prev_end,
                next_start,
            });
        }
        Ok(())
    }
}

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
    pub(crate) fn try_new(
        id: Uuid,
        name: String,
        train_type: TrainType,
        updated_at: Option<DateTime<Utc>>,
        mut timeline_elements: Vec<ValidatedTimelineElement>,
    ) -> Result<Self, ValidationError> {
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
    pub(crate) fn into_raw(self) -> RawTrainPath {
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
    pub(crate) fn id(&self) -> &Uuid {
        &self.id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn train_type(&self) -> &TrainType {
        &self.train_type
    }
    pub(crate) fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }
    pub(crate) fn timeline_elements(&self) -> impl Iterator<Item = &ValidatedTimelineElement> {
        self.timeline_elements.iter()
    }
    pub(crate) fn timeline_elements_mut(
        &mut self,
    ) -> impl Iterator<Item = &mut ValidatedTimelineElement> {
        self.timeline_elements.iter_mut()
    }
    pub(crate) fn planned_time_range(&self) -> &TimeRange {
        &self.planned_time_range
    }

    // ----------------------
    // 検索系メソッド
    // ----------------------

    pub(crate) fn find_timeline_element_from_id(
        &self,
        id: Uuid,
    ) -> Option<&ValidatedTimelineElement> {
        self.timeline_elements().find(|elem| *elem.id() == id)
    }
    pub(crate) fn find_timeline_element_mut_from_id(
        &mut self,
        id: Uuid,
    ) -> Option<&mut ValidatedTimelineElement> {
        self.timeline_elements_mut().find(|elem| *elem.id() == id)
    }
    pub(crate) fn find_timeline_element_from_now(
        &self,
        now: DateTime<Utc>,
    ) -> Option<&ValidatedTimelineElement> {
        self.timeline_elements()
            .find(|elem| elem.planned_time_range().is_active(now))
    }
    pub(crate) fn find_timeline_element_mut_from_now(
        &mut self,
        now: DateTime<Utc>,
    ) -> Option<&mut ValidatedTimelineElement> {
        self.timeline_elements_mut()
            .find(|elem| elem.planned_time_range().is_active(now))
    }

    /// idの次のtimeline_elementがほしければnth=0としよう。
    pub(crate) fn find_nth_timeline_element_based_on_id(
        &self,
        id: Uuid,
        nth: usize,
    ) -> Result<Option<&ValidatedTimelineElement>, ScheduleError> {
        let current_index = self
            .timeline_elements()
            .position(|path| *path.id() == id)
            .ok_or(ScheduleError::TrainPathNotFound { path_id: id })?;

        // 1 は、idの次からカウントするため
        Ok(self.timeline_elements().nth(current_index + 1 + nth))
    }
    /// idの次のtimeline_elementがほしければnth=0としよう。
    pub(crate) fn find_nth_timeline_element_mut_based_on_id(
        &mut self,
        id: Uuid,
        nth: usize,
    ) -> Result<Option<&mut ValidatedTimelineElement>, ScheduleError> {
        let current_index = self
            .timeline_elements()
            .position(|path| *path.id() == id)
            .ok_or(ScheduleError::TrainPathNotFound { path_id: id })?;

        // 1 は、idの次からカウントするため
        Ok(self.timeline_elements_mut().nth(current_index + 1 + nth))
    }
    /// 最初のTrainPathの不変参照を返す。NonEmptyから検索するため必ず存在する。
    pub(crate) fn find_first_timeline_element(&self) -> &ValidatedTimelineElement {
        self.timeline_elements.first()
    }
    /// 最初のTrainPathの可変参照を返す。NonEmptyから検索するため必ず存在する。
    pub(crate) fn find_first_timeline_element_mut(&mut self) -> &mut ValidatedTimelineElement {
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
    ) -> Result<(), ValidationError> {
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
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub enum ValidatedTimelineElement {
    Segment(ValidatedSegment),
    Buffer(ValidatedBuffer),
}
impl ValidatedTimelineElement {
    // ----------------------
    // Raw書き出し
    // ----------------------
    pub(crate) fn into_raw(self) -> RawTimelineElement {
        match self {
            Self::Segment(s) => {
                let TimeManagerRawParts {
                    planned_start,
                    planned_end,
                    actual_start,
                    actual_end,
                    delay_reason,
                } = s.time_manager.into_raw();

                RawTimelineElement::Segment(RawSegment {
                    id: s.id,
                    name: s.name,
                    note: s.note,
                    planned_start_time: planned_start,
                    planned_end_time: planned_end,
                    actual_start_time: actual_start,
                    actual_end_time: actual_end,
                    delay_reason,
                    timeline_element_status: s.timeline_element_status,
                    updated_at: s.updated_at,
                })
            }
            Self::Buffer(b) => {
                let (p_start, p_end) = b.planned_time_range.into_raw();
                RawTimelineElement::Buffer(RawBuffer {
                    id: b.id,
                    name: b.name,
                    timeline_element_status: b.timeline_element_status,
                    planned_start_time: p_start,
                    planned_end_time: p_end,
                })
            }
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub(crate) fn id(&self) -> &Uuid {
        match self {
            ValidatedTimelineElement::Segment(s) => s.id(),
            ValidatedTimelineElement::Buffer(b) => b.id(),
        }
    }
    pub(crate) fn planned_time_range(&self) -> &TimeRange {
        match self {
            ValidatedTimelineElement::Segment(s) => s.time_manager().planned(),
            ValidatedTimelineElement::Buffer(b) => b.planned_time_range(),
        }
    }

    pub(crate) fn name(&self) -> Option<&str> {
        match self {
            ValidatedTimelineElement::Segment(s) => Some(s.name()),
            ValidatedTimelineElement::Buffer(b) => b.name(),
        }
    }
    pub(crate) fn timeline_element_status(&self) -> &TimelineElementStatus {
        match self {
            ValidatedTimelineElement::Segment(s) => s.timeline_element_status(),
            ValidatedTimelineElement::Buffer(b) => b.timeline_element_status(),
        }
    }
    pub(crate) fn timeline_element_status_mut(&mut self) -> &mut TimelineElementStatus {
        match self {
            ValidatedTimelineElement::Segment(s) => s.timeline_element_status_mut(),
            ValidatedTimelineElement::Buffer(b) => b.timeline_element_status_mut(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedSegment {
    id: Uuid,
    name: String,
    note: Option<String>,
    time_manager: TimeManager,
    timeline_element_status: TimelineElementStatus,
    updated_at: Option<DateTime<Utc>>,
}
impl ValidatedSegment {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub(crate) fn new(
        id: Uuid,
        name: String,
        note: Option<String>,
        time_manager: TimeManager,
        timeline_element_status: TimelineElementStatus,
        updated_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            name,
            note,
            time_manager,
            timeline_element_status,
            updated_at,
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub(crate) fn id(&self) -> &Uuid {
        &self.id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn time_manager(&self) -> &TimeManager {
        &self.time_manager
    }
    pub(crate) fn time_manager_mut(&mut self) -> &mut TimeManager {
        &mut self.time_manager
    }
    pub(crate) fn timeline_element_status(&self) -> &TimelineElementStatus {
        &self.timeline_element_status
    }
    pub(crate) fn timeline_element_status_mut(&mut self) -> &mut TimelineElementStatus {
        &mut self.timeline_element_status
    }
    pub(crate) fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedBuffer {
    id: Uuid,
    name: Option<String>,
    planned_time_range: TimeRange,
    timeline_element_status: TimelineElementStatus,
}
impl ValidatedBuffer {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub(crate) fn new(
        id: Uuid,
        name: Option<String>,
        planned_time_range: TimeRange,
        timeline_element_status: TimelineElementStatus,
    ) -> Self {
        Self {
            id,
            name,
            planned_time_range,
            timeline_element_status,
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub(crate) fn id(&self) -> &Uuid {
        &self.id
    }
    pub(crate) fn planned_time_range(&self) -> &TimeRange {
        &self.planned_time_range
    }

    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub(crate) fn timeline_element_status(&self) -> &TimelineElementStatus {
        &self.timeline_element_status
    }
    pub(crate) fn timeline_element_status_mut(&mut self) -> &mut TimelineElementStatus {
        &mut self.timeline_element_status
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedTask {
    id: Uuid,
    title: String,
    note: Option<String>,
    segment_id: Option<Uuid>,
    task_status: TaskStatus,
    category_tag: Option<i32>, // 準備工事
    updated_at: Option<DateTime<Utc>>,
}
impl ValidatedTask {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub(crate) fn new(
        id: Uuid,
        title: String,
        note: Option<String>,
        segment_id: Option<Uuid>,
        task_status: TaskStatus,
        category_tag: Option<i32>, // 準備工事
        updated_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            title,
            note,
            segment_id,
            task_status,
            category_tag,
            updated_at,
        }
    }

    // ----------------------
    // Raw書き出し
    // ----------------------
    pub(crate) fn into_raw(self) -> RawTask {
        RawTask {
            id: self.id,
            title: self.title,
            note: self.note,
            task_status: self.task_status,
            category_tag: self.category_tag,
            updated_at: self.updated_at,
            segment_id: self.segment_id,
        }
    }
    // ----------------------
    // ゲッター
    // ----------------------
    pub(crate) fn id(&self) -> &Uuid {
        &self.id
    }
    pub(crate) fn title(&self) -> &str {
        &self.title
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn segment_id(&self) -> Option<&Uuid> {
        self.segment_id.as_ref()
    }
    pub(crate) fn task_status(&self) -> &TaskStatus {
        &self.task_status
    }
    pub(crate) fn task_status_mut(&mut self) -> &mut TaskStatus {
        &mut self.task_status
    }
    pub(crate) fn category_tag(&self) -> Option<&i32> {
        self.category_tag.as_ref()
    }
    pub(crate) fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }
}

#[cfg(test)]
mod test {}
