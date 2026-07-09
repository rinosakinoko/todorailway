use todorailway_types::{DraftId, DraftVersionId, TemplateTrainPathId, TrainType};

use crate::edit_session::{
    error::InvalidOperationError,
    models::draft::template_train_path::mapping::DraftTemplateTrainPathMapping, CoreEditError,
    DraftTemplateTimelineElement, DraftTemplateTrainPathView,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateTrainPath {
    train_path_id: TemplateTrainPathId,
    draft_id: DraftId,
    draft_version: DraftVersionId,
    name: Option<String>,
    train_type: Option<TrainType>,
    timeline_elements: Vec<DraftTemplateTimelineElement>,
}
impl Default for DraftTemplateTrainPath {
    fn default() -> Self {
        Self {
            train_path_id: TemplateTrainPathId::new_v4(),
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: None,
            train_type: None,
            timeline_elements: Vec::new(),
        }
    }
}
impl DraftTemplateTrainPath {
    pub(crate) fn restore(mapping: DraftTemplateTrainPathMapping) -> Self {
        Self {
            train_path_id: mapping.train_path_id,
            draft_id: mapping.draft_id,
            draft_version: mapping.draft_version,
            name: mapping.name,
            train_type: mapping.train_type,
            timeline_elements: mapping
                .timeline_elements
                .into_iter()
                .map(Into::into)
                .collect(),
        }
    }

    pub(crate) fn train_path_id(&self) -> TemplateTrainPathId {
        self.train_path_id
    }
    pub(crate) fn draft_id(&self) -> DraftId {
        self.draft_id
    }
    pub(crate) fn draft_version(&self) -> DraftVersionId {
        self.draft_version
    }
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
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
    pub(crate) fn insert_timeline_element(&mut self, index: usize) -> Result<(), CoreEditError> {
        if index > self.timeline_elements.len() {
            return Err(InvalidOperationError::InvalidIndexForTimelineElements {
                length: self.timeline_elements.len(),
                index,
            }
            .into());
        }
        self.timeline_elements
            .insert(index, DraftTemplateTimelineElement::default());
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

impl From<&DraftTemplateTrainPath> for DraftTemplateTrainPathMapping {
    fn from(train_path: &DraftTemplateTrainPath) -> Self {
        Self {
            train_path_id: train_path.train_path_id(),
            draft_id: train_path.draft_id(),
            draft_version: train_path.draft_version(),
            name: train_path.name.clone(),
            train_type: train_path.train_type.clone(),
            timeline_elements: train_path.timeline_elements().map(Into::into).collect(),
        }
    }
}

impl From<&DraftTemplateTrainPath> for DraftTemplateTrainPathView {
    fn from(train_path: &DraftTemplateTrainPath) -> Self {
        Self {
            train_path_id: train_path.train_path_id(),
            draft_id: train_path.draft_id(),
            draft_version: train_path.draft_version(),
            name: train_path.name.clone(),
            train_type: train_path.train_type.clone(),
            timeline_elements: train_path.timeline_elements().map(Into::into).collect(),
        }
    }
}

impl From<DraftTemplateTrainPathMapping> for DraftTemplateTrainPath {
    fn from(mapping: DraftTemplateTrainPathMapping) -> Self {
        Self {
            train_path_id: mapping.train_path_id,
            draft_id: mapping.draft_id,
            draft_version: mapping.draft_version,
            name: mapping.name,
            train_type: mapping.train_type,
            timeline_elements: mapping
                .timeline_elements
                .into_iter()
                .map(Into::into)
                .collect(),
        }
    }
}
