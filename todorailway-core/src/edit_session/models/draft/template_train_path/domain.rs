use chrono::TimeDelta;
use todorailway_types::{DraftId, DraftVersionId, TemplateTrainPathId, TrainType};

use crate::{
    edit_session::models::draft::template_train_path::mapping::DraftTemplateTrainPathMapping,
    edit_session::EditError,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateTrainPath {
    train_path_id: Option<TemplateTrainPathId>,
    draft_id: DraftId,
    draft_version: DraftVersionId,
    name: Option<String>,
    train_type: Option<TrainType>,
    timeline_elements: Vec<DraftTemplateTimelineElement>,
}
impl Default for DraftTemplateTrainPath {
    fn default() -> Self {
        Self {
            train_path_id: None,
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: None,
            train_type: None,
            timeline_elements: Vec::new(),
        }
    }
}
impl DraftTemplateTrainPath {
    pub(crate) fn from_mapping(mapping: DraftTemplateTrainPathMapping) -> Self {
        Self {
            train_path_id: mapping.train_path_id,
            draft_id: mapping.draft_id,
            draft_version: mapping.draft_version,
            name: mapping.name,
            train_type: mapping.train_type,
            timeline_elements: mapping
                .timeline_elements
                .into_iter()
                .map(|mapping| {
                    DraftTemplateTimelineElement(
                        DraftTemplateSegment {
                            name: mapping.0.name,
                            note: mapping.0.note,
                            duration: mapping.0.duration,
                        },
                        DraftTemplateBuffer {
                            name: mapping.1.name,
                            duration: mapping.1.duration,
                        },
                    )
                })
                .collect(),
        }
    }

    pub(crate) fn train_path_id(&self) -> Option<TemplateTrainPathId> {
        self.train_path_id
    }
    pub(crate) fn draft_id(&self) -> DraftId {
        self.draft_id
    }
    pub(crate) fn draft_version(&self) -> DraftVersionId {
        self.draft_version
    }
    pub(crate) fn name(&self) -> Option<&String> {
        self.name.as_ref()
    }
    pub(crate) fn train_type(&self) -> Option<&TrainType> {
        self.train_type.as_ref()
    }
    pub(crate) fn timeline_elements(&self) -> impl Iterator<Item = &DraftTemplateTimelineElement> {
        self.timeline_elements.iter()
    }
    pub(crate) fn timeline_elements_len(&self) -> usize {
        self.timeline_elements.len()
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }
    pub(crate) fn set_train_type(&mut self, train_type: TrainType) {
        self.train_type = Some(train_type);
    }
    pub(crate) fn push_timeline_element(&mut self) {
        self.timeline_elements
            .push(DraftTemplateTimelineElement::default());
    }
    pub(crate) fn timeline_elements_mut(
        &mut self,
    ) -> impl Iterator<Item = &mut DraftTemplateTimelineElement> {
        self.timeline_elements.iter_mut()
    }
    pub(crate) fn insert_timeline_element(&mut self, index: usize) -> Result<(), EditError> {
        if index > self.timeline_elements.len() {
            return Err(EditError::InvalidIndexForTimelineElements {
                length: self.timeline_elements.len(),
                index,
            });
        }
        self.timeline_elements
            .insert(index, DraftTemplateTimelineElement::default());
        Ok(())
    }
    pub(crate) fn remove_timeline_element(&mut self, index: usize) -> Result<(), EditError> {
        if index >= self.timeline_elements.len() {
            return Err(EditError::InvalidIndexForTimelineElements {
                length: self.timeline_elements.len(),
                index,
            });
        }
        self.timeline_elements.remove(index);
        Ok(())
    }
    pub(crate) fn reorder_timeline_element(
        &mut self,
        from: usize,
        to: usize,
    ) -> Result<(), EditError> {
        if from >= self.timeline_elements.len() || to >= self.timeline_elements.len() {
            return Err(EditError::InvalidIndexForTimelineElements {
                length: self.timeline_elements.len(),
                index: from.max(to),
            });
        }
        let element = self.timeline_elements.remove(from);
        self.timeline_elements.insert(to, element);
        Ok(())
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub(crate) struct DraftTemplateTimelineElement(DraftTemplateSegment, DraftTemplateBuffer);
impl DraftTemplateTimelineElement {
    pub(crate) fn segment(&self) -> &DraftTemplateSegment {
        &self.0
    }
    pub(crate) fn segment_mut(&mut self) -> &mut DraftTemplateSegment {
        &mut self.0
    }
    pub(crate) fn buffer(&self) -> &DraftTemplateBuffer {
        &self.1
    }
    pub(crate) fn buffer_mut(&mut self) -> &mut DraftTemplateBuffer {
        &mut self.1
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateSegment {
    name: Option<String>,
    note: Option<String>,
    duration: TimeDelta,
}
impl DraftTemplateSegment {
    pub(crate) fn name(&self) -> Option<&String> {
        self.name.as_ref()
    }
    pub(crate) fn note(&self) -> Option<&String> {
        self.note.as_ref()
    }
    pub(crate) fn duration(&self) -> TimeDelta {
        self.duration
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }
    pub(crate) fn set_note(&mut self, note: Option<String>) {
        self.note = note;
    }
    pub(crate) fn set_duration(&mut self, duration: TimeDelta) {
        self.duration = duration;
    }
}
impl Default for DraftTemplateSegment {
    fn default() -> Self {
        Self {
            name: None,
            note: None,
            duration: TimeDelta::minutes(25),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateBuffer {
    name: Option<String>,
    duration: TimeDelta,
}
impl DraftTemplateBuffer {
    pub(crate) fn name(&self) -> Option<&String> {
        self.name.as_ref()
    }
    pub(crate) fn duration(&self) -> TimeDelta {
        self.duration
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }
    pub(crate) fn set_duration(&mut self, duration: TimeDelta) {
        self.duration = duration;
    }
}
impl Default for DraftTemplateBuffer {
    fn default() -> Self {
        Self {
            name: None,
            duration: TimeDelta::minutes(5),
        }
    }
}
