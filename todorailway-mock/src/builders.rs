use chrono::{DateTime, Duration, TimeZone, Utc};
use todorailway_contracts::{
    RawBuffer, RawSchedule, RawSegment, RawTask, RawTimelineElement, RawTrainPath,
};

use todorailway_types::{TaskStatus, TimelineElementStatus, TrainType};
use uuid::Uuid;

pub struct RawScheduleBuilder {
    id: Uuid,
    name: String,
    note: Option<String>,
    is_archived: bool,
    updated_at: Option<DateTime<Utc>>,
    train_paths: Vec<RawTrainPath>,
    tasks: Vec<RawTask>,
}

// 学習メモ：Builderパターン
// 1. まず適当なデフォルト値で初期化`new()->Self`
// 2. 変更したいフィールドだけ変更できるメソッドを作成する`field(mut self)->Self`
//    フィールド変更メソッドは、自分自身を所有権ごとmutで引き取って、変更後の自分を返す。
// 3. 目的の構造体へ変換する関数で変換`build(self)->TargetStruct`

impl RawScheduleBuilder {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::from("Untitled Schedule"),
            note: None,
            is_archived: false,
            updated_at: None,
            train_paths: Vec::<RawTrainPath>::new(),
            tasks: Vec::<RawTask>::new(),
        }
    }
    pub fn id(mut self, id: Uuid) -> Self {
        self.id = id;
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn is_archived(mut self, is_archived: bool) -> Self {
        self.is_archived = is_archived;
        self
    }
    pub fn updated_at(mut self, updated_at: DateTime<Utc>) -> Self {
        self.updated_at = Some(updated_at);
        self
    }

    pub fn train_paths(mut self, train_path: Vec<RawTrainPath>) -> Self {
        self.train_paths = train_path;
        self
    }

    pub fn push_train_path(mut self, path: RawTrainPath) -> Self {
        self.train_paths.push(path);
        self
    }

    pub fn push_train_path_from_builder(mut self, builder: RawTrainPathBuilder) -> Self {
        self.train_paths.push(builder.build());
        self
    }

    pub fn push_task(mut self, task: RawTask) -> Self {
        self.tasks.push(task);
        self
    }

    pub fn push_task_from_builder(mut self, builder: RawTaskBuilder) -> Self {
        self.tasks.push(builder.build());
        self
    }

    pub fn tasks_from_builder(mut self, builder: Vec<RawTaskBuilder>) -> Self {
        self.tasks.extend(builder.into_iter().map(|b| b.build()));
        self
    }

    pub fn tasks(mut self, task: Vec<RawTask>) -> Self {
        self.tasks.extend(task);
        self
    }

    pub fn build(self) -> RawSchedule {
        RawSchedule {
            id: self.id,
            name: self.name,
            note: self.note,
            is_archived: self.is_archived,
            updated_at: self.updated_at,
            train_paths: self.train_paths,
            tasks: self.tasks,
        }
    }
}

impl Default for RawScheduleBuilder {
    fn default() -> Self {
        Self::new()
    }
}

pub struct RawTrainPathBuilder {
    id: Uuid,
    name: String,
    train_type: TrainType,
    updated_at: Option<DateTime<Utc>>,
    timeline_elements: Vec<RawTimelineElement>,
}
impl RawTrainPathBuilder {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::from("Untitled Train Path"),
            train_type: TrainType::Local,
            updated_at: None,
            timeline_elements: Vec::<RawTimelineElement>::new(),
        }
    }

    pub fn id(mut self, id: Uuid) -> Self {
        self.id = id;
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
    pub fn train_type(mut self, train_type: TrainType) -> Self {
        self.train_type = train_type;
        self
    }
    pub fn updated_at(mut self, updated_at: DateTime<Utc>) -> Self {
        self.updated_at = Some(updated_at);
        self
    }
    pub fn timeline_elements(mut self, timeline_elements: Vec<RawTimelineElement>) -> Self {
        self.timeline_elements = timeline_elements;
        self
    }
    pub fn push_segment_element_from_builder(mut self, builder: RawSegmentElementBuilder) -> Self {
        self.timeline_elements.push(builder.build());
        self
    }
    pub fn push_buffer_element_from_builder(mut self, builder: RawBufferElementBuilder) -> Self {
        self.timeline_elements.push(builder.build());
        self
    }

    pub fn build(self) -> RawTrainPath {
        RawTrainPath {
            id: self.id,
            name: self.name,
            train_type: self.train_type,
            updated_at: self.updated_at,
            timeline_elements: self.timeline_elements,
        }
    }
}
impl Default for RawTrainPathBuilder {
    fn default() -> Self {
        Self::new()
    }
}

pub struct RawTimelineElementVecGenerator {
    start: DateTime<Utc>,
    timeline_elements: Vec<RawTimelineElement>,
}

impl RawTimelineElementVecGenerator {
    pub fn new(start: DateTime<Utc>) -> Self {
        Self {
            start,
            timeline_elements: Vec::new(),
        }
    }

    // segmentとbufferを交互に生成する。segmentが先。train_typeによってdurationが変わる。
    pub fn generate_element_vec_from_train_type(
        &mut self,
        train_type: TrainType,
        seg_number: usize,
    ) -> &mut Self {
        let (seg_duration, buf_duration) = match train_type {
            TrainType::LimitedExpress => (75, 15),
            TrainType::RapidExpress => (50, 10),
            TrainType::Express => (25, 5),
            _ => (10, 5),
        };

        for _ in 0..seg_number {
            self.push_segment_builder_with_duration(seg_duration, RawSegmentElementBuilder::new());
            self.push_buffer_builder_with_duration(buf_duration, RawBufferElementBuilder::new());
        }

        self
    }

    /// planned_start_timeとplanned_end_timeは上書きされます。
    pub fn push_segment_builder_with_duration(
        &mut self,
        minutes: i64,
        segment_builder: RawSegmentElementBuilder,
    ) -> &mut Self {
        let duration = Duration::minutes(minutes);
        // なければstartから、start+durationまで
        // あればendからend+durationまで
        if let Some(last_seg) = self.timeline_elements.last() {
            let last_seg_end = last_seg.get_planned().1;
            let segment = segment_builder
                .planned_start_time(last_seg_end)
                .planned_end_time(last_seg_end + duration)
                .build();
            self.timeline_elements.push(segment);
        } else {
            let segment = segment_builder
                .planned_start_time(self.start)
                .planned_end_time(self.start + duration)
                .build();
            self.timeline_elements.push(segment);
        }
        self
    }

    /// planned_start_timeとplanned_end_timeは上書きされます。
    pub fn push_buffer_builder_with_duration(
        &mut self,
        minutes: i64,
        buffer_builder: RawBufferElementBuilder,
    ) -> &mut Self {
        let duration = Duration::minutes(minutes);
        // なければstartから、start+durationまで
        // あればendからend+durationまで
        if let Some(last_buf) = self.timeline_elements.last() {
            let last_buf_end = last_buf.get_planned().1;
            let buffer = buffer_builder
                .planned_start_time(last_buf_end)
                .planned_end_time(last_buf_end + duration)
                .build();
            self.timeline_elements.push(buffer);
        } else {
            let buffer = buffer_builder
                .planned_start_time(self.start)
                .planned_end_time(self.start + duration)
                .build();
            self.timeline_elements.push(buffer);
        }
        self
    }

    pub fn finish(&mut self) -> Vec<RawTimelineElement> {
        // 学習メモ: `std::mem::take`は、引数に与えた値をデフォルト値に置き換えて、その元の値を返す関数。self.timeline_elementsから、元の値の所有権を奪って、代わりにVec::new()を入れるイメージ。
        std::mem::take(&mut self.timeline_elements)
    }
}

pub struct RawSegmentElementBuilder {
    id: Uuid,
    name: String,
    note: Option<String>,
    planned_start_time: DateTime<Utc>,
    planned_end_time: DateTime<Utc>,
    actual_start_time: Option<DateTime<Utc>>,
    actual_end_time: Option<DateTime<Utc>>,
    delay_reason: Option<String>,
    timeline_element_status: TimelineElementStatus,
    updated_at: Option<DateTime<Utc>>,
}

impl RawSegmentElementBuilder {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::from("Untitled Segment"),
            note: None,
            planned_start_time: Utc.with_ymd_and_hms(2026, 1, 1, 8, 00, 00).unwrap(),
            planned_end_time: Utc.with_ymd_and_hms(2026, 1, 1, 9, 00, 00).unwrap(),
            actual_start_time: None,
            actual_end_time: None,
            delay_reason: None,
            timeline_element_status: TimelineElementStatus::Idle,
            updated_at: None,
        }
    }
    pub fn id(mut self, id: Uuid) -> Self {
        self.id = id;
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn planned_start_time(mut self, planned_start_time: DateTime<Utc>) -> Self {
        self.planned_start_time = planned_start_time;
        self
    }

    pub fn planned_end_time(mut self, planned_end_time: DateTime<Utc>) -> Self {
        self.planned_end_time = planned_end_time;
        self
    }

    pub fn actual_start_time(mut self, actual_start_time: DateTime<Utc>) -> Self {
        self.actual_start_time = Some(actual_start_time);
        self
    }

    pub fn actual_end_time(mut self, actual_end_time: DateTime<Utc>) -> Self {
        self.actual_end_time = Some(actual_end_time);
        self
    }
    pub fn delay_reason(mut self, delay_reason: impl Into<String>) -> Self {
        self.delay_reason = Some(delay_reason.into());
        self
    }
    pub fn timeline_element_status(
        mut self,
        timeline_element_status: TimelineElementStatus,
    ) -> Self {
        self.timeline_element_status = timeline_element_status;
        self
    }
    pub fn updated_at(mut self, updated_at: DateTime<Utc>) -> Self {
        self.updated_at = Some(updated_at);
        self
    }
    pub fn build(self) -> RawTimelineElement {
        RawTimelineElement::Segment(RawSegment {
            id: self.id,
            name: self.name,
            note: self.note,
            planned_start_time: self.planned_start_time,
            planned_end_time: self.planned_end_time,
            actual_start_time: self.actual_start_time,
            actual_end_time: self.actual_end_time,
            delay_reason: self.delay_reason,
            timeline_element_status: self.timeline_element_status,
            updated_at: self.updated_at,
        })
    }
}
impl Default for RawSegmentElementBuilder {
    fn default() -> Self {
        Self::new()
    }
}
pub struct RawBufferElementBuilder {
    id: Uuid,
    name: Option<String>,
    timeline_element_status: TimelineElementStatus,
    planned_start_time: DateTime<Utc>,
    planned_end_time: DateTime<Utc>,
}
impl RawBufferElementBuilder {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: None,
            timeline_element_status: TimelineElementStatus::Idle,
            planned_start_time: Utc.with_ymd_and_hms(2026, 1, 1, 8, 00, 00).unwrap(),
            planned_end_time: Utc.with_ymd_and_hms(2026, 1, 1, 9, 00, 00).unwrap(),
        }
    }

    pub fn id(mut self, id: Uuid) -> Self {
        self.id = id;
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn planned_start_time(mut self, planned_start_time: DateTime<Utc>) -> Self {
        self.planned_start_time = planned_start_time;
        self
    }

    pub fn planned_end_time(mut self, planned_end_time: DateTime<Utc>) -> Self {
        self.planned_end_time = planned_end_time;
        self
    }

    pub fn build(self) -> RawTimelineElement {
        RawTimelineElement::Buffer(RawBuffer {
            id: self.id,
            name: self.name,
            timeline_element_status: self.timeline_element_status,
            planned_start_time: self.planned_start_time,
            planned_end_time: self.planned_end_time,
        })
    }
}

impl Default for RawBufferElementBuilder {
    fn default() -> Self {
        Self::new()
    }
}
pub struct RawTaskBuilder {
    id: Uuid,
    title: String,
    note: Option<String>,
    task_status: TaskStatus,
    category_tag: Option<i32>, // 準備工事
    updated_at: Option<DateTime<Utc>>,
    segment_id: Option<Uuid>,
}
impl RawTaskBuilder {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            title: String::from("Untitled Task"),
            note: None,
            task_status: TaskStatus::Idle,
            category_tag: None,
            updated_at: None,
            segment_id: None,
        }
    }

    pub fn id(mut self, id: Uuid) -> Self {
        self.id = id;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn task_status(mut self, task_status: TaskStatus) -> Self {
        self.task_status = task_status;
        self
    }
    pub fn category_tag(mut self, category_tag: i32) -> Self {
        self.category_tag = Some(category_tag);
        self
    }
    pub fn updated_at(mut self, updated_at: DateTime<Utc>) -> Self {
        self.updated_at = Some(updated_at);
        self
    }
    pub fn segment_id(mut self, segment_id: Uuid) -> Self {
        self.segment_id = Some(segment_id);
        self
    }
    pub fn build(self) -> RawTask {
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
}

impl Default for RawTaskBuilder {
    fn default() -> Self {
        Self::new()
    }
}
