use chrono::TimeDelta;
use todorailway_types::{DraftTemplateTrainPathId, TemplateTrainPathId, TrainType};
use uuid::Uuid;

use crate::edit_session::{
    error::InvalidOperationError,
    models::draft::{
        helper::{insert, reorder},
        template_train_path::mapping::DraftTemplateTrainPathMapping,
    },
    CoreEditError, DraftTemplateTimelineElement, DraftTemplateTrainPathView,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateTrainPath {
    draft_id: DraftTemplateTrainPathId,
    id_source: TemplateTrainPathId,
    name: String,
    train_type: TrainType,
    timeline_elements: Vec<DraftTemplateTimelineElement>,
}
#[cfg(test)]
impl Default for DraftTemplateTrainPath {
    fn default() -> Self {
        Self {
            id_source: TemplateTrainPathId::new_v4(),
            draft_id: DraftTemplateTrainPathId::new_v4(),
            name: String::new(),
            train_type: TrainType::Local,
            timeline_elements: Vec::new(),
        }
    }
}
impl DraftTemplateTrainPath {
    pub(crate) fn new(name: String, train_type: TrainType) -> Self {
        Self {
            id_source: TemplateTrainPathId::new_v4(),
            draft_id: DraftTemplateTrainPathId::new_v4(),
            name,
            train_type,
            timeline_elements: Vec::new(),
        }
    }
    pub(crate) fn restore(mapping: DraftTemplateTrainPathMapping) -> Self {
        Self {
            id_source: mapping.id_source,
            draft_id: mapping.draft_id,
            name: mapping.name,
            train_type: mapping.train_type,
            timeline_elements: mapping
                .timeline_elements
                .into_iter()
                .map(Into::into)
                .collect(),
        }
    }

    pub(crate) fn id_source(&self) -> TemplateTrainPathId {
        self.id_source
    }
    pub(crate) fn draft_id(&self) -> DraftTemplateTrainPathId {
        self.draft_id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn train_type(&self) -> &TrainType {
        &self.train_type
    }
    pub(crate) fn timeline_elements(&self) -> impl Iterator<Item = &DraftTemplateTimelineElement> {
        self.timeline_elements.iter()
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = name;
    }
    pub(crate) fn set_train_type(&mut self, train_type: TrainType) {
        self.train_type = train_type;
    }
    pub(crate) fn push_timeline_element(
        &mut self,
        name: String,
        segment: TimeDelta,
        buffer: TimeDelta,
    ) {
        self.timeline_elements
            .push(DraftTemplateTimelineElement::new(name, segment, buffer));
    }
    pub(crate) fn timeline_elements_mut(
        &mut self,
    ) -> impl Iterator<Item = &mut DraftTemplateTimelineElement> {
        self.timeline_elements.iter_mut()
    }
    pub(crate) fn insert_timeline_element(
        &mut self,
        index: usize,
        name: String,
        segment: TimeDelta,
        buffer: TimeDelta,
    ) -> Result<(), CoreEditError> {
        let elem = DraftTemplateTimelineElement::new(name, segment, buffer);
        insert(&mut self.timeline_elements, index, elem, elem_index_error)
    }
    pub(crate) fn remove_timeline_element(&mut self, id_key: Uuid) -> Result<(), CoreEditError> {
        let old_len = self.timeline_elements.len();
        self.timeline_elements.retain(|e| e.id_key() != id_key);
        let new_len = self.timeline_elements.len();
        if new_len == old_len {
            Err(InvalidOperationError::TemplateTimelineElementIdNotFound { id_key }.into())
        } else {
            Ok(())
        }
    }
    pub(crate) fn reorder_timeline_element(
        &mut self,
        from: usize,
        to: usize,
    ) -> Result<(), CoreEditError> {
        reorder(&mut self.timeline_elements, from, to, elem_index_error)
    }
}
fn elem_index_error(len: usize, index: usize) -> CoreEditError {
    InvalidOperationError::InvalidIndexForTimelineElements { length: len, index }.into()
}

impl From<&DraftTemplateTrainPath> for DraftTemplateTrainPathMapping {
    fn from(train_path: &DraftTemplateTrainPath) -> Self {
        Self {
            id_source: train_path.id_source(),
            draft_id: train_path.draft_id(),
            name: train_path.name.clone(),
            train_type: train_path.train_type.clone(),
            timeline_elements: train_path.timeline_elements().map(Into::into).collect(),
        }
    }
}

impl From<&DraftTemplateTrainPath> for DraftTemplateTrainPathView {
    fn from(train_path: &DraftTemplateTrainPath) -> Self {
        Self {
            id_source: train_path.id_source(),
            draft_id: train_path.draft_id(),
            name: train_path.name.clone(),
            train_type: train_path.train_type.clone(),
            timeline_elements: train_path.timeline_elements().map(Into::into).collect(),
        }
    }
}

impl From<DraftTemplateTrainPathMapping> for DraftTemplateTrainPath {
    fn from(mapping: DraftTemplateTrainPathMapping) -> Self {
        Self {
            id_source: mapping.id_source,
            draft_id: mapping.draft_id,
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
