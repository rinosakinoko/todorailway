use chrono::{DateTime, Utc};

use nonempty_collections::NEVec;
use todorailway_types::ScheduleKey;

use crate::edit_session::models::validated::{
    error::ScheduleValidationError,
    schedule::{task::ValidatedTask, train_path::ValidatedTrainPath},
};

mod task;
mod train_path;

#[derive(Debug, Clone)]
pub struct ValidatedSchedule {
    key: ScheduleKey,
    name: String,
    note: Option<String>,
    is_archived: bool,
    start_time: DateTime<Utc>,
    train_paths: NEVec<ValidatedTrainPath>,
    tasks: Vec<ValidatedTask>,
}
impl ValidatedSchedule {
    pub fn try_new(
        key: ScheduleKey,
        name: String,
        note: Option<String>,
        is_archived: bool,
        start_time: DateTime<Utc>,
        train_paths: Vec<ValidatedTrainPath>,
        tasks: Vec<ValidatedTask>,
    ) -> Result<Self, ScheduleValidationError> {
        // 1. Path同士の整合性をチェク
        Self::format_train_path(&mut train_paths)?;
        let train_paths = NEVec::from_vec(train_paths).ok_or(ValidationError::EmptySchedule {
            name: name.clone(),
            key,
        })?;

        // ソート済みだから最初の要素の開始時間、最後の要素の終了時間を取得するだけで足る
        let start = train_paths.first().time_range().start_and_end().0;
        let end = train_paths.last().time_range().start_and_end().1;

        // TODO: サマータイムの切り替わり日をまたぐとバグが発生する可能性。修正しよう。=> 開始時一点固定、残りはTimeDeltaで計算するように変更したので、サマータイムの切り替わり日をまたぐ場合でも正しく動作するようになった。
        if (end - start).num_hours() > 24 {
            return Err(ValidationError::TooLongSchedule { start, end, key });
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
                    });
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
        // 学習メモ：イテレータを返すことで、内部のNEVecを隠蔽し、カプセル化を強固にすることができる。それに使い手からしてもVecにもNEVecにもcollectできるから便利。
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
}

mod domain_rules {
    use super::*;
}

#[cfg(test)]
mod validation_tests;
