use chrono::{DateTime, Utc};
use nonempty::NonEmpty;
use todorailway_types::TaskStatus;
use uuid::Uuid;

use crate::{
    error::{CoreError, ScheduleError, ValidationError},
    models::id::ScheduleKey,
    models::raw::RawSchedule,
    models::validated::{ValidatedTask, ValidatedTimeRange, ValidatedTrainPath},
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
    planned_time_range: ValidatedTimeRange,
}
impl ValidatedSchedule {
    // ----------------------
    // コンストラクター
    // ----------------------
    ///
    /// ## Errors
    /// - `train_paths`の隣接する要素のうち、前の要素の終了時間と次の要素の開始時間が同一でないものが存在する場合は、`ValidationError::NotConsistentSchedule`エラーを返す。隣接するtrain_path同士の空白時間は許容する。ここはtimeline_element同士の整合性チェックと異なる部分。
    /// - `train_paths`が空の場合は、`ValidationError::EmptySchedule`エラーを返す。
    /// - schedule全体の開始時間と終了時間の差が24時間を超える場合は、`ValidationError::TooLongSchedule`エラーを返す。あまりに長いスケジュールは扱いづらいので、ここで弾くことにする。
    /// - `tasks`の要素のうち、segment_idを持っているものが存在する場合に、そのIDを持つSegmentがtrain_pathsの中に存在しない場合は、`ValidationError::TaskHasInvalidSegmentId`エラーを返す。
    pub fn try_new(
        key: ScheduleKey,
        name: String,
        note: Option<String>,
        is_archived: bool,
        updated_at: Option<DateTime<Utc>>,
        mut train_paths: Vec<ValidatedTrainPath>,
        tasks: Vec<ValidatedTask>,
    ) -> Result<Self, CoreError> {
        // 1. Path同士の整合性をチェク
        Self::format_train_paths(&mut train_paths)?;
        let train_paths = NonEmpty::from_vec(train_paths)
            .ok_or(ValidationError::EmptySchedule { name: name.clone() })?;

        // ソート済みだから最初の要素の開始時間、最後の要素の終了時間を取得するだけで足る
        let start = train_paths.first().planned_time_range().start_and_end().0;
        let end = train_paths.last().planned_time_range().start_and_end().1;

        // TODO: サマータイムの切り替わり日をまたぐとバグが発生する可能性。修正しよう。
        if (end - start).num_hours() > 24 {
            return Err(ValidationError::TooLongSchedule { start, end }.into());
        }

        // 2. segment_idを持っているなら、そのIDを持つSegmentが存在するかチェック

        for task in &tasks {
            if let Some(segment_id) = task.segment_id().copied() {
                let is_valid_segment_id = train_paths
                    .iter()
                    .any(|path| path.find_timeline_element_from_id(segment_id).is_some());

                if !is_valid_segment_id {
                    return Err(ValidationError::TaskHasInvalidSegmentId { segment_id }.into());
                }
            };
        }

        let planned_time_range = ValidatedTimeRange::new(start, end)?;
        Ok(Self {
            key,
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

    pub fn train_paths_mut(&mut self) -> impl Iterator<Item = &mut ValidatedTrainPath> {
        // 学習メモ：イテレータを返すことで、内部のNonEmptyを隠蔽し、カプセル化を強固にすることができる。それに使い手からしてもVecにもNonEmptyにもcollectできるから便利。
        // impl Iterator<Item = T>という書き方は比較的新しいもの。
        // ジェネリック型引数の部分で関連型を指定しているのですな。
        self.train_paths.iter_mut()
    }

    pub fn tasks(&self) -> impl Iterator<Item = &ValidatedTask> {
        self.tasks.iter()
    }

    pub fn tasks_mut(&mut self) -> impl Iterator<Item = &mut ValidatedTask> {
        self.tasks.iter_mut()
    }

    pub fn pending_tasks(&self) -> impl Iterator<Item = &ValidatedTask> {
        self.tasks
            .iter()
            .filter(|task| matches!(task.task_status(), TaskStatus::Pending))
    }

    pub fn pending_tasks_mut(&mut self) -> impl Iterator<Item = &mut ValidatedTask> {
        self.tasks
            .iter_mut()
            .filter(|task| matches!(task.task_status(), TaskStatus::Pending))
    }

    pub fn planned_time_range(&self) -> &ValidatedTimeRange {
        &self.planned_time_range
    }

    // ----------------------
    // 検索系メソッド
    // ----------------------

    // 学習メモ：密結合になりすぎないように気をつけよう。検索系メソッドは自身の子フィールド内に限るのが吉。孫フィールドが気になるなら、一回子フィールドを経由してから検索しよう。デメテルの法則（最小知識の原則）
    // 学習メモ：「不変参照用と可変参照用の2つのメソッドを定義すること」はRustの標準的なお作法
    ///
    ///
    /// - `id`に対応するtrain_pathが存在しない場合は、None
    pub fn find_train_path_from_id(&self, id: Uuid) -> Option<&ValidatedTrainPath> {
        self.train_paths().find(|&path| *path.id() == id)
    }
    ///
    /// - `id`に対応するtrain_pathが存在しない場合は、None
    pub fn find_train_path_mut_from_id(&mut self, id: Uuid) -> Option<&mut ValidatedTrainPath> {
        self.train_paths_mut().find(|path| *path.id() == id)
    }

    pub fn find_train_path_from_now(&self, now: DateTime<Utc>) -> Option<&ValidatedTrainPath> {
        self.train_paths()
            .find(|&path| path.planned_time_range().is_active(now))
    }
    pub fn find_train_path_mut_from_now(
        &mut self,
        now: DateTime<Utc>,
    ) -> Option<&mut ValidatedTrainPath> {
        self.train_paths_mut()
            .find(|path| path.planned_time_range().is_active(now))
    }

    ///
    /// ## Todo
    ///  - 現状O(n)+O(n)の実装なので余力があれば改善しよう
    ///
    /// ## Errors
    ///  - `id`に対応するtrain_pathが存在しない場合は、ScheduleError::TrainPathNotFoundエラーを返す。
    /// - 次の要素が存在しない場合は、Noneを返す。
    pub fn find_next_train_path_based_on_id(
        &self,
        id: Uuid,
    ) -> Result<Option<&ValidatedTrainPath>, ScheduleError> {
        let current_index = self
            .train_paths()
            .position(|path| *path.id() == id)
            .ok_or(ScheduleError::TrainPathNotFound { path_id: id })?;
        // 1 は、idの次からカウントするため
        Ok(self.train_paths().nth(current_index + 1))
    }

    /// idの次のtrain_pathがほしければnth=0としよう。
    ///
    /// ## Todo
    ///  - 現状O(n)+O(n)の実装なので余力があれば改善しよう
    ///
    /// ## Errors
    ///  - `id`に対応するtrain_pathが存在しない場合は、ScheduleError::TrainPathNotFoundエラーを返す。
    /// - 次の要素が存在しない場合は、Noneを返す。
    pub fn find_nth_train_path_based_on_id(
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
    ///
    /// ## Todo
    ///  - 現状O(n)+O(n)の実装なので余力があれば改善しよう
    ///
    /// ## Errors
    ///  - `id`に対応するtrain_pathが存在しない場合は、ScheduleError::TrainPathNotFoundエラーを返す。
    /// - 次の要素が存在しない場合は、Noneを返す。
    pub fn find_nth_train_path_mut_based_on_id(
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
    pub fn find_first_train_path(&self) -> &ValidatedTrainPath {
        self.train_paths.first()
    }
    /// 最初のTrainPathの可変参照を返す。NonEmptyから検索するため必ず存在する。
    pub fn find_first_train_path_mut(&mut self) -> &mut ValidatedTrainPath {
        self.train_paths.first_mut()
    }

    /// `id`に対応するtaskが存在しない場合は、None
    pub fn find_task_from_id(&self, id: Uuid) -> Option<&ValidatedTask> {
        self.tasks().find(|&task| *task.id() == id)
    }

    /// `id`に対応するtaskが存在しない場合は、None
    pub fn find_task_mut_from_id(&mut self, id: Uuid) -> Option<&mut ValidatedTask> {
        self.tasks_mut().find(|task| *task.id() == id)
    }

    // ----------------------
    // プライベートメソッド
    // ----------------------
    /// 与えられたTrainPathのリストを適切にフォーマットする。
    /// ## Errors
    /// - 隣接するtrain_path同士のうち、前のtrain_pathの終了時間が次のtrain_pathの開始時間よりも未来の日時であれば、`ValidationError::NotConsistentSchedule`エラーを返す。隣接するtrain_path同士の空白時間は許容する。ここはtimeline_element同士の整合性チェックと異なる部分。
    fn format_train_paths(train_paths: &mut [ValidatedTrainPath]) -> Result<(), CoreError> {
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
            }
            .into());
        }
        Ok(())
    }
}

impl TryFrom<RawSchedule> for ValidatedSchedule {
    type Error = CoreError;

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
            ScheduleKey::from_raw_parts(raw.id, raw.version),
            raw.name,
            raw.note,
            raw.is_archived,
            raw.updated_at,
            train_paths,
            tasks,
        )
    }
}
