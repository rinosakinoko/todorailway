use chrono::{DateTime, Utc};
use nonempty::NonEmpty;
use todorailway_contracts::RawSchedule;
use uuid::Uuid;

use crate::{
    error::{CoreError, ScheduleError, ValidationError},
    models::{
        time::TimeRange,
        validated::{ValidatedTask, ValidatedTrainPath},
    },
};
#[derive(Debug, Clone)]
pub(crate) struct ValidatedSchedule {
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
        // impl Iterator<Item = T>という書き方は比較新西なもの。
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
    ) -> Result<&ValidatedTrainPath, CoreError> {
        self.train_paths()
            .find(|&path| *path.id() == id)
            .ok_or(ScheduleError::TrainPathNotFound { path_id: id }.into())
    }
    pub(crate) fn find_train_path_mut_from_id(
        &mut self,
        id: Uuid,
    ) -> Result<&mut ValidatedTrainPath, CoreError> {
        self.train_paths_mut()
            .find(|path| *path.id() == id)
            .ok_or(ScheduleError::TrainPathNotFound { path_id: id }.into())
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
    ) -> Result<Option<&ValidatedTrainPath>, CoreError> {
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
    ) -> Result<Option<&mut ValidatedTrainPath>, CoreError> {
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

impl From<&ValidatedSchedule> for RawSchedule {
    fn from(validated: &ValidatedSchedule) -> Self {
        Self {
            id: *validated.id(),
            name: validated.name().to_string(),
            note: validated.note().map(|note| note.to_string()),
            is_archived: validated.is_archived(),
            updated_at: validated.updated_at().copied(),
            train_paths: validated.train_paths().map(Into::into).collect(),
            tasks: validated.tasks().map(Into::into).collect(),
        }
    }
}
