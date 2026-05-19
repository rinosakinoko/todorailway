use chrono::{DateTime, Utc};
use nonempty::NonEmpty;
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId};

use crate::models::{
    raw::RawSchedule,
    validated::{
        error::{NotFoundInScheduleError, ValidationError},
        ValidatedModelError, ValidatedTask, ValidatedTimeRange, ValidatedTimelineElement,
        ValidatedTrainPath,
    },
};
#[derive(Debug, Clone)]
pub struct ValidatedSchedule {
    key: ScheduleKey,
    name: String,
    note: Option<String>,
    is_archived: bool,
    updated_at: Option<DateTime<Utc>>,
    train_paths: NonEmpty<ValidatedTrainPath>,
    tasks: Vec<ValidatedTask>,
    time_range: ValidatedTimeRange,
}
impl ValidatedSchedule {
    // ----------------------
    // コンストラクター
    // ----------------------
    ///
    /// ## Errors
    /// - `train_paths`の隣接するもの同士で、前の要素の終了時間と次の要素の開始時間が重なっているものが存在する場合は、`ValidationError::NotConsistentSchedule`エラーを返す。隣接するtrain_path同士の空白時間は許容する。ここはtimeline_element同士の整合性チェックと異なる部分。
    /// - `train_paths`が空の場合は、`ValidationError::EmptySchedule`エラーを返す。
    /// - schedule全体の開始時間と終了時間の差が24時間を超える場合は、`ValidationError::TooLongSchedule`エラーを返す。あまりに長いスケジュールは扱いづらいので、ここで弾くことにする。
    /// - `tasks`の要素のうち、segment_idを持っているものが存在する場合に、そのIDを持つSegmentがtrain_pathsの中に存在しない場合またはBufferのIDを保持している場合は、`ValidationError::TaskHasInvalidSegmentId`エラーを返す。
    pub fn try_new(
        key: ScheduleKey,
        name: String,
        note: Option<String>,
        is_archived: bool,
        updated_at: Option<DateTime<Utc>>,
        mut train_paths: Vec<ValidatedTrainPath>,
        tasks: Vec<ValidatedTask>,
    ) -> Result<Self, ValidatedModelError> {
        // 1. Path同士の整合性をチェク
        Self::format_train_paths(&mut train_paths)?;
        let train_paths =
            NonEmpty::from_vec(train_paths).ok_or(ValidationError::EmptySchedule {
                name: name.clone(),
                key,
            })?;

        // ソート済みだから最初の要素の開始時間、最後の要素の終了時間を取得するだけで足る
        let start = train_paths.first().time_range().start_and_end().0;
        let end = train_paths.last().time_range().start_and_end().1;

        // TODO: サマータイムの切り替わり日をまたぐとバグが発生する可能性。修正しよう。
        if (end - start).num_hours() > 24 {
            return Err(ValidationError::TooLongSchedule { start, end, key }.into());
        }

        // 2. segment_idを持っているなら、そのIDを持つSegmentが存在するかチェック。BufferのIDを保持している場合もエラー。

        for task in &tasks {
            if let Some(segment_id) = task.segment_id().copied() {
                let is_valid_segment_id = train_paths.iter().any(|path| {
                    let elem = path.find_timeline_element_from_id(segment_id);
                    let is_seg = matches!(elem, Some(ValidatedTimelineElement::Segment(_)));
                    elem.is_some() && is_seg
                });

                if !is_valid_segment_id {
                    return Err(ValidationError::TaskHasInvalidSegmentId {
                        id: *task.id(),
                        segment_id,
                    }
                    .into());
                }
            };
        }

        let time_range = ValidatedTimeRange::new(start, end)?;
        Ok(Self {
            key,
            name,
            note,
            is_archived,
            updated_at,
            train_paths,
            tasks,
            time_range,
        })
    }

    // ----------------------
    // ゲッター
    // ----------------------

    pub fn key(&self) -> &ScheduleKey {
        &self.key
    }

    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub fn is_archived(&self) -> bool {
        self.is_archived
    }
    pub fn updated_at(&self) -> Option<&DateTime<Utc>> {
        self.updated_at.as_ref()
    }

    pub fn train_paths(&self) -> impl Iterator<Item = &ValidatedTrainPath> {
        // 学習メモ：イテレータを返すことで、内部のNonEmptyを隠蔽し、カプセル化を強固にすることができる。それに使い手からしてもVecにもNonEmptyにもcollectできるから便利。
        // impl Iterator<Item = T>という書き方は比較新西なもの。
        // ジェネリック型引数の部分で関連型を指定しているのですな。
        self.train_paths.iter()
    }

    pub fn tasks(&self) -> impl Iterator<Item = &ValidatedTask> {
        self.tasks.iter()
    }

    pub fn time_range(&self) -> &ValidatedTimeRange {
        &self.time_range
    }

    // ----------------------
    // 検索系メソッド
    // ----------------------

    // 学習メモ：密結合になりすぎないように気をつけよう。検索系メソッドは自身の子フィールド内に限るのが吉。孫フィールドが気になるなら、一回子フィールドを経由してから検索しよう。デメテルの法則（最小知識の原則）
    // 学習メモ：「不変参照用と可変参照用の2つのメソッドを定義すること」はRustの標準的なお作法
    ///
    ///
    /// - `id`に対応するtrain_pathが存在しない場合は、None
    pub fn find_train_path_from_id(&self, id: TrainPathId) -> Option<&ValidatedTrainPath> {
        self.train_paths().find(|&path| *path.id() == id)
    }

    pub fn find_train_path_from_now(&self, now: DateTime<Utc>) -> Option<&ValidatedTrainPath> {
        self.train_paths()
            .find(|&path| path.time_range().is_active(now))
    }

    ///
    /// ## Errors
    ///  - `id`に対応するtrain_pathが存在しない場合は、NotFoundInScheduleError::TrainPathエラーを返す。
    /// - 次の要素が存在しない場合は、Noneを返す。
    pub fn find_next_train_path_based_on_id(
        &self,
        id: TrainPathId,
    ) -> Result<Option<&ValidatedTrainPath>, ValidatedModelError> {
        let mut paths = self.train_paths();

        paths
            .find(|path| path.id() == &id)
            .ok_or(NotFoundInScheduleError::TrainPath { path_id: id })?;

        Ok(paths.next())
    }

    /// `id`に対応するtrain_pathの次のtrain_path以降の要素を返すイテレータを返す。最後の要素のidが渡された場合、空のイテレータを返す。
    /// ## Errors
    ///  - `id`に対応するtrain_pathが存在しない場合は、NotFoundInScheduleError::TrainPathエラーを返す。
    pub fn find_following_train_paths_after_id<'a>(
        &'a self,
        id: TrainPathId,
    ) -> Result<impl Iterator<Item = &'a ValidatedTrainPath> + 'a, ValidatedModelError> {
        let mut paths = self.train_paths();
        paths
            .find(|path| path.id() == &id)
            .ok_or(NotFoundInScheduleError::TrainPath { path_id: id })?;

        Ok(paths)
    }

    /// 最初のTrainPathの不変参照を返す。NonEmptyから検索するため必ず存在する。
    pub fn find_first_train_path(&self) -> &ValidatedTrainPath {
        self.train_paths.first()
    }

    /// `id`に対応するtaskが存在しない場合は、None
    pub fn find_task_from_id(&self, id: TaskId) -> Option<&ValidatedTask> {
        self.tasks().find(|&task| *task.id() == id)
    }

    /// 所属するTrainPathがわからない場合にも、Schedule側から検索できるようにしたショートカット。所属するTrainPathがわかっている場合は、そちらから検索した方が効率的。
    /// `id`に対応するtimeline_elementが存在しない場合は、None
    pub fn find_timeline_element_from_id(
        &self,
        id: TimelineElementId,
    ) -> Option<&ValidatedTimelineElement> {
        for path in self.train_paths() {
            if let Some(elem) = path.find_timeline_element_from_id(id) {
                return Some(elem);
            }
        }
        None
    }

    // ----------------------
    // プライベートメソッド
    // ----------------------
    /// 与えられたTrainPathのリストを適切にフォーマットする。
    /// ## Errors
    /// - 隣接するtrain_path同士のうち、前のtrain_pathの終了時間が次のtrain_pathの開始時間よりも未来の日時であれば、`ValidationError::NotConsistentSchedule`エラーを返す。隣接するtrain_path同士の空白時間は許容する。ここはtimeline_element同士の整合性チェックと異なる部分。
    fn format_train_paths(
        train_paths: &mut [ValidatedTrainPath],
    ) -> Result<(), ValidatedModelError> {
        train_paths.sort_by_key(|s| s.time_range().start());

        for w in train_paths.windows(2) {
            // 学習メモ: イテレータのwindowsは、引数のusize分だけ要素を借用する。SQLのwindowsにも似てる？
            let (prev, next) = (&w[0], &w[1]);

            let (prev_end, next_start) = (prev.time_range().end(), next.time_range().start());

            if prev_end <= next_start {
                // train_path同士の空白時間は許容
                continue;
            }

            return Err(ValidationError::NotConsistentSchedule {
                prev_path_id: *prev.id(),
                next_path_id: *next.id(),
                prev_end,
                next_start,
            }
            .into());
        }
        Ok(())
    }
}

impl TryFrom<RawSchedule> for ValidatedSchedule {
    type Error = ValidatedModelError;

    fn try_from(raw: RawSchedule) -> Result<Self, Self::Error> {
        let train_paths = raw
            .train_paths
            .into_iter()
            .map(ValidatedTrainPath::try_from)
            .collect::<Result<Vec<ValidatedTrainPath>, Self::Error>>()?;

        let tasks = raw
            .tasks
            .into_iter()
            .map(ValidatedTask::try_from)
            .collect::<Result<Vec<ValidatedTask>, Self::Error>>()?;

        Self::try_new(
            ScheduleKey::new(raw.id, raw.version),
            raw.name,
            raw.note,
            raw.is_archived,
            raw.updated_at,
            train_paths,
            tasks,
        )
    }
}

#[cfg(test)]
mod validation_tests;

#[cfg(test)]
mod search_tests;
