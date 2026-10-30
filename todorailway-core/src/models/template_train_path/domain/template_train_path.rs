use crate::models::{
    CheckedTemplateTimelineElementMapping, CheckedTemplateTrainPathMapping, PositiveTimeDelta,
    RestoreError, TemplateTimelineElementPersistMap, TemplateTimelineElementRestoreMap,
    TemplateTimelineElementView, TemplateTrainPathPersistMap, TemplateTrainPathRestoreMap,
    TemplateTrainPathView,
};
use nonempty_collections::{vector::Iter, IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::{TemplateTrainPathId, TrainType};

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

impl From<TemplateTrainPath> for TemplateTrainPathView {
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
impl TryFrom<TemplateTrainPathRestoreMap> for TemplateTrainPath {
    type Error = RestoreError;

    fn try_from(restore_map: TemplateTrainPathRestoreMap) -> Result<Self, Self::Error> {
        let timeline_elements = {
            let elems = restore_map
                .timeline_elements
                .into_iter()
                .map(TemplateTimelineElement::try_from)
                .collect::<Result<Vec<_>, _>>()?;

            NEVec::try_from_vec(elems).ok_or(RestoreError::EmptyTrainPath)?
        };

        let duration = PositiveTimeDelta::new(restore_map.cached_duration).ok_or(
            RestoreError::NotPositiveTimeDelta {
                details: format!(
                    "cached duration in TemplateTrainPathRestoreMap is not positive: {}",
                    restore_map.cached_duration
                ),
            },
        )?;

        Ok(Self {
            id: restore_map.id,
            name: restore_map.name,
            train_type: restore_map.train_type,
            timeline_elements,
            cached_duration: duration,
        })
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct TemplateTimelineElement {
    name: String,
    note: Option<String>,
    segment: PositiveTimeDelta,
    buffer: PositiveTimeDelta,
}
impl TemplateTimelineElement {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn segment(&self) -> PositiveTimeDelta {
        self.segment
    }
    pub(crate) fn buffer(&self) -> PositiveTimeDelta {
        self.buffer
    }
}
impl From<CheckedTemplateTimelineElementMapping> for TemplateTimelineElement {
    fn from(checked_timeline_element: CheckedTemplateTimelineElementMapping) -> Self {
        Self {
            name: checked_timeline_element.name,
            note: checked_timeline_element.note,
            segment: checked_timeline_element.segment,
            buffer: checked_timeline_element.buffer,
        }
    }
}

impl From<TemplateTimelineElement> for TemplateTimelineElementPersistMap {
    fn from(timeline_element: TemplateTimelineElement) -> Self {
        Self {
            name: timeline_element.name,
            note: timeline_element.note,
            segment: timeline_element.segment.as_time_delta(),
            buffer: timeline_element.buffer.as_time_delta(),
        }
    }
}
impl From<TemplateTimelineElement> for TemplateTimelineElementView {
    fn from(timeline_element: TemplateTimelineElement) -> Self {
        Self {
            name: timeline_element.name,
            note: timeline_element.note,
            segment: timeline_element.segment.as_time_delta(),
            buffer: timeline_element.buffer.as_time_delta(),
        }
    }
}

impl TryFrom<TemplateTimelineElementRestoreMap> for TemplateTimelineElement {
    type Error = RestoreError;

    fn try_from(persist_map: TemplateTimelineElementRestoreMap) -> Result<Self, Self::Error> {
        let segment = PositiveTimeDelta::new(persist_map.segment).ok_or(
            RestoreError::NotPositiveTimeDelta {
                details: format!(
                    "segment duration in TemplateTimelineElementRestoreMap is not positive: {}",
                    persist_map.segment
                ),
            },
        )?;
        let buffer = PositiveTimeDelta::new(persist_map.buffer).ok_or(
            RestoreError::NotPositiveTimeDelta {
                details: format!(
                    "buffer duration in TemplateTimelineElementRestoreMap is not positive: {}",
                    persist_map.buffer
                ),
            },
        )?;

        Ok(Self {
            name: persist_map.name,
            note: persist_map.note,
            segment,
            buffer,
        })
    }
}
