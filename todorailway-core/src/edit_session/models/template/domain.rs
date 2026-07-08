use chrono::NaiveTime;
use nonempty_collections::{vector::Iter, IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::{TemplateScheduleId, TemplateTrainPathId, TrainType};

use crate::{
    edit_session::{
        CheckedTemplateBufferMapping, CheckedTemplateScheduleMapping,
        CheckedTemplateSegmentMapping, CheckedTemplateTimelineElementMapping,
        CheckedTemplateTrainPathMapping, CheckedTemplateTrainPathOrSpaceTimeMapping,
        TemplateBufferPersistMap, TemplateSchedulePersistMap, TemplateSegmentPersistMap,
        TemplateTimelineElementPersistMap, TemplateTrainPathOrSpaceTimePersistMap,
        TemplateTrainPathPersistMap,
    },
    models::PositiveTimeDelta,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct TemplateSchedule {
    id: TemplateScheduleId,
    name: String,
    note: Option<String>,
    start_time: NaiveTime,
    train_paths: NEVec<TemplateTrainPathOrSpaceTime>,
    cached_duration: PositiveTimeDelta,
}
impl TemplateSchedule {
    pub(crate) fn id(&self) -> TemplateScheduleId {
        self.id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn start_time(&self) -> NaiveTime {
        self.start_time
    }
    pub(crate) fn train_paths(&self) -> Iter<'_, TemplateTrainPathOrSpaceTime> {
        self.train_paths.nonempty_iter()
    }
    pub(crate) fn duration(&self) -> PositiveTimeDelta {
        self.cached_duration
    }
}
impl From<CheckedTemplateScheduleMapping> for TemplateSchedule {
    fn from(checked_schedule: CheckedTemplateScheduleMapping) -> Self {
        Self {
            id: checked_schedule.id,
            name: checked_schedule.name,
            note: checked_schedule.note,
            start_time: checked_schedule.start_time,
            train_paths: checked_schedule
                .train_paths
                .into_nonempty_iter()
                .map(|mapping| mapping.into())
                .collect(),
            cached_duration: checked_schedule.cached_duration,
        }
    }
}
impl From<TemplateSchedule> for TemplateSchedulePersistMap {
    fn from(schedule: TemplateSchedule) -> Self {
        Self {
            id: schedule.id,
            name: schedule.name,
            note: schedule.note,
            start_time: schedule.start_time,
            train_paths: schedule
                .train_paths
                .into_nonempty_iter()
                .map(|train_path| train_path.into())
                .collect(),
            cached_duration: schedule.cached_duration.as_time_delta(),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum TemplateTrainPathOrSpaceTime {
    TrainPath(TemplateTrainPath),
    SpaceTime(PositiveTimeDelta),
}
impl From<CheckedTemplateTrainPathOrSpaceTimeMapping> for TemplateTrainPathOrSpaceTime {
    fn from(checked_train_path: CheckedTemplateTrainPathOrSpaceTimeMapping) -> Self {
        match checked_train_path {
            CheckedTemplateTrainPathOrSpaceTimeMapping::TrainPath(train_path) => {
                Self::TrainPath(train_path)
            }
            CheckedTemplateTrainPathOrSpaceTimeMapping::SpaceTime(duration) => {
                Self::SpaceTime(duration)
            }
        }
    }
}
impl From<TemplateTrainPathOrSpaceTime> for TemplateTrainPathOrSpaceTimePersistMap {
    fn from(train_path: TemplateTrainPathOrSpaceTime) -> Self {
        match train_path {
            TemplateTrainPathOrSpaceTime::TrainPath(train_path) => {
                Self::TrainPath(train_path.into())
            }
            TemplateTrainPathOrSpaceTime::SpaceTime(duration) => {
                Self::SpaceTime(duration.as_time_delta())
            }
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct TemplateTrainPath {
    id: TemplateTrainPathId,
    name: String,
    train_type: TrainType,
    timeline_elements: NEVec<TemplateTimelineElement>,
    cached_duration: PositiveTimeDelta,
}
impl TemplateTrainPath {
    pub(crate) fn id(&self) -> TemplateTrainPathId {
        self.id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn train_type(&self) -> &TrainType {
        &self.train_type
    }
    pub(crate) fn timeline_elements(&self) -> Iter<'_, TemplateTimelineElement> {
        self.timeline_elements.nonempty_iter()
    }
    pub(crate) fn duration(&self) -> PositiveTimeDelta {
        self.cached_duration
    }
}
impl From<CheckedTemplateTrainPathMapping> for TemplateTrainPath {
    fn from(checked_train_path: CheckedTemplateTrainPathMapping) -> Self {
        Self {
            id: checked_train_path.id,
            name: checked_train_path.name,
            train_type: checked_train_path.train_type,
            timeline_elements: checked_train_path
                .timeline_elements
                .into_nonempty_iter()
                .map(|mapping| mapping.into())
                .collect(),
            cached_duration: checked_train_path.cached_duration,
        }
    }
}
impl From<TemplateTrainPath> for TemplateTrainPathPersistMap {
    fn from(train_path: TemplateTrainPath) -> Self {
        Self {
            id: train_path.id,
            name: train_path.name,
            train_type: train_path.train_type,
            timeline_elements: train_path
                .timeline_elements
                .into_nonempty_iter()
                .map(|timeline_element| timeline_element.into())
                .collect(),
            cached_duration: train_path.cached_duration.as_time_delta(),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct TemplateTimelineElement(TemplateSegment, TemplateBuffer);
impl TemplateTimelineElement {
    pub(crate) fn segment(&self) -> &TemplateSegment {
        &self.0
    }
    pub(crate) fn buffer(&self) -> &TemplateBuffer {
        &self.1
    }
}
impl From<CheckedTemplateTimelineElementMapping> for TemplateTimelineElement {
    fn from(checked_timeline_element: CheckedTemplateTimelineElementMapping) -> Self {
        Self(
            checked_timeline_element.0.into(),
            checked_timeline_element.1.into(),
        )
    }
}

impl From<TemplateTimelineElement> for TemplateTimelineElementPersistMap {
    fn from(timeline_element: TemplateTimelineElement) -> Self {
        Self(timeline_element.0.into(), timeline_element.1.into())
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct TemplateSegment {
    name: String,
    note: Option<String>,
    duration: PositiveTimeDelta,
}

impl TemplateSegment {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn duration(&self) -> PositiveTimeDelta {
        self.duration
    }
}
impl From<CheckedTemplateSegmentMapping> for TemplateSegment {
    fn from(checked_segment: CheckedTemplateSegmentMapping) -> Self {
        Self {
            name: checked_segment.name,
            note: checked_segment.note,
            duration: checked_segment.duration,
        }
    }
}
impl From<TemplateSegment> for TemplateSegmentPersistMap {
    fn from(segment: TemplateSegment) -> Self {
        Self {
            name: segment.name,
            note: segment.note,
            duration: segment.duration.as_time_delta(),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct TemplateBuffer {
    name: Option<String>,
    duration: PositiveTimeDelta,
}
impl TemplateBuffer {
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub(crate) fn duration(&self) -> PositiveTimeDelta {
        self.duration
    }
}
impl From<CheckedTemplateBufferMapping> for TemplateBuffer {
    fn from(checked_buffer: CheckedTemplateBufferMapping) -> Self {
        Self {
            name: checked_buffer.name,
            duration: checked_buffer.duration,
        }
    }
}
impl From<TemplateBuffer> for TemplateBufferPersistMap {
    fn from(buffer: TemplateBuffer) -> Self {
        Self {
            name: buffer.name,
            duration: buffer.duration.as_time_delta(),
        }
    }
}
