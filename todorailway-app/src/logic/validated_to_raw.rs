// ----------------------
// Raw書き出し
// ----------------------

use todorailway_contracts::RawSchedule;
use todorailway_core::validated::ValidatedSchedule;

/// こんなイメージで他の関数も実装していこうぜ
/// 所有権奪わない版
pub fn validated_schedule_to_raw(validated: &ValidatedSchedule) -> RawSchedule {
    RawSchedule {
        id: *validated.id(),
        name: validated.name().to_string(),
        note: validated.note().map(|note| note.to_string()),
        is_archived: validated.is_archived(),
        updated_at: validated.updated_at().copied(),
        train_paths: validated
            .train_paths()
            .map(validated_train_path_to_raw)
            .collect(),
        tasks: validated.tasks().map(validated_task_to_raw).collect(),
    }
}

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

impl From<&ValidatedTask> for RawTask {
    fn from(validated: &ValidatedTask) -> Self {
        Self {
            id: *validated.id(),
            title: validated.title().to_string(),
            note: validated.note().map(|note| note.to_string()),
            task_status: validated.task_status().clone(),
            category_tag: validated.category_tag().copied(),
            updated_at: validated.updated_at().copied(),
            segment_id: validated.segment_id().copied(),
        }
    }
}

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

impl From<&ValidatedTimelineElement> for RawTimelineElement {
    fn from(validated: &ValidatedTimelineElement) -> Self {
        match validated {
            ValidatedTimelineElement::Segment(s) => {
                let tm = s.time_manager();

                Self::Segment(RawSegment {
                    id: *s.id(),
                    name: s.name().to_string(),
                    note: s.note().map(|note| note.to_string()),
                    planned_start_time: tm.planned().start_and_end().0,
                    planned_end_time: tm.planned().start_and_end().1,
                    actual_start_time: tm.actual().map(|t| t.start_and_end().0),
                    actual_end_time: tm.actual().map(|t| t.start_and_end().1),
                    delay_reason: tm.delay_reason().map(|r| r.to_string()),
                    timeline_element_status: s.timeline_element_status().clone(),
                    updated_at: s.updated_at().copied(),
                })
            }
            ValidatedTimelineElement::Buffer(b) => Self::Buffer(RawBuffer {
                id: *b.id(),
                name: b.name().map(|name| name.to_string()),
                timeline_element_status: b.timeline_element_status().clone(),
                planned_start_time: b.planned_time_range().start_and_end().0,
                planned_end_time: b.planned_time_range().start_and_end().1,
            }),
        }
    }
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
