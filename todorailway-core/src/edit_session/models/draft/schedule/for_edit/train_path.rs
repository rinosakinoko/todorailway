use chrono::TimeDelta;
use nonempty_collections::NonEmptyIterator;
use todorailway_types::{DraftId, DraftVersionId, TimelineElementId, TrainPathId, TrainType};

use crate::edit_session::{
    error::InvalidOperationError,
    models::draft::schedule::{
        for_edit::DraftTimelineElement,
        mapping::{DraftTrainPathMapping, DraftTrainPathOrSpaceTimeMapping},
    },
    CoreEditError, TemplateTrainPath, TemplateTrainPathOrSpaceTime,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum DraftTrainPathOrSpaceTime {
    TrainPath(DraftTrainPath),
    SpaceTime(TimeDelta),
}

impl DraftTrainPathOrSpaceTime {
    pub(crate) fn restore(mapping: DraftTrainPathOrSpaceTimeMapping) -> Self {
        match mapping {
            DraftTrainPathOrSpaceTimeMapping::TrainPath(train_path_mapping) => {
                DraftTrainPathOrSpaceTime::TrainPath(DraftTrainPath::restore(train_path_mapping))
            }
            DraftTrainPathOrSpaceTimeMapping::SpaceTime(duration) => {
                DraftTrainPathOrSpaceTime::SpaceTime(duration)
            }
        }
    }
    pub(crate) fn new_with_template(template: &TemplateTrainPathOrSpaceTime) -> Self {
        match template {
            TemplateTrainPathOrSpaceTime::TrainPath(train_path) => {
                DraftTrainPathOrSpaceTime::TrainPath(DraftTrainPath::new_with_template(train_path))
            }
            TemplateTrainPathOrSpaceTime::SpaceTime(duration) => {
                DraftTrainPathOrSpaceTime::SpaceTime(duration.as_time_delta())
            }
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTrainPath {
    train_path_id: TrainPathId,
    draft_id: DraftId,
    draft_version: DraftVersionId,
    name: Option<String>,
    train_type: Option<TrainType>,
    timeline_elements: Vec<DraftTimelineElement>,
}
impl Default for DraftTrainPath {
    fn default() -> Self {
        Self {
            train_path_id: TrainPathId::new_v4(),
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: None,
            train_type: None,
            timeline_elements: Vec::new(),
        }
    }
}
impl DraftTrainPath {
    pub(crate) fn restore(mapping: DraftTrainPathMapping) -> Self {
        Self {
            train_path_id: mapping.train_path_id,
            draft_id: mapping.draft_id,
            draft_version: mapping.draft_version,
            name: mapping.name,
            train_type: mapping.train_type,
            timeline_elements: mapping
                .timeline_elements
                .into_iter()
                .map(DraftTimelineElement::restore)
                .collect(),
        }
    }

    pub(crate) fn new_with_template(template: &TemplateTrainPath) -> Self {
        Self {
            train_path_id: TrainPathId::new_v4(),
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: template.name().to_string().into(),
            train_type: template.train_type().clone().into(),
            timeline_elements: template
                .timeline_elements()
                .map(DraftTimelineElement::new_with_template)
                .collect(),
        }
    }

    pub(crate) fn train_path_id(&self) -> TrainPathId {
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
    pub(crate) fn timeline_elements(&self) -> impl Iterator<Item = &DraftTimelineElement> {
        self.timeline_elements.iter()
    }
    pub(crate) fn timeline_elements_len(&self) -> usize {
        self.timeline_elements.len()
    }
    pub(crate) fn segment_ids<'a>(
        &'a self,
    ) -> impl Iterator<Item = TimelineElementId> + 'a + Clone {
        self.timeline_elements.iter().map(|e| e.segment().id())
    }
    pub(crate) fn duration(&self) -> TimeDelta {
        self.timeline_elements
            .iter()
            .map(|e| e.segment().duration() + e.buffer().duration())
            .sum()
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }
    pub(crate) fn set_train_type(&mut self, train_type: TrainType) {
        self.train_type = Some(train_type);
    }
    pub(crate) fn push_timeline_element(&mut self) {
        self.timeline_elements.push(DraftTimelineElement::default());
    }
    pub(crate) fn timeline_elements_mut(
        &mut self,
    ) -> impl Iterator<Item = &mut DraftTimelineElement> {
        self.timeline_elements.iter_mut()
    }
    pub(crate) fn insert_timeline_element(&mut self, index: usize) -> Result<(), CoreEditError> {
        if index > self.timeline_elements.len() {
            return Err(InvalidOperationError::InvalidIndexForTimelineElements {
                length: self.timeline_elements.len(),
                index,
            }
            .into());
        }
        self.timeline_elements
            .insert(index, DraftTimelineElement::default());
        Ok(())
    }
    pub(crate) fn remove_timeline_element(&mut self, index: usize) -> Result<(), CoreEditError> {
        if index >= self.timeline_elements.len() {
            return Err(InvalidOperationError::InvalidIndexForTimelineElements {
                length: self.timeline_elements.len(),
                index,
            }
            .into());
        }
        self.timeline_elements.remove(index);
        Ok(())
    }
    pub(crate) fn reorder_timeline_element(
        &mut self,
        from: usize,
        to: usize,
    ) -> Result<(), CoreEditError> {
        if from >= self.timeline_elements.len() || to >= self.timeline_elements.len() {
            return Err(InvalidOperationError::InvalidIndexForTimelineElements {
                length: self.timeline_elements.len(),
                index: from.max(to),
            }
            .into());
        }
        let element = self.timeline_elements.remove(from);
        self.timeline_elements.insert(to, element);
        Ok(())
    }
}
