use chrono::TimeDelta;
use nonempty_collections::NonEmptyIterator;
use todorailway_types::{TimelineElementId, TrainPathId, TrainType};
use uuid::Uuid;

use crate::edit_session::{
    error::InvalidOperationError,
    models::draft::{
        helper::{insert, reorder},
        schedule::{
            for_edit::DraftTimelineElement,
            mapping::{DraftTrainPathMapping, DraftTrainPathOrSpaceTimeMapping},
        },
    },
    CoreEditError, TemplateTrainPath, TemplateTrainPathOrSpaceTime,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum DraftTrainPathOrSpaceTime {
    TrainPath(DraftTrainPath),
    SpaceTime { duration: TimeDelta, id_key: Uuid },
}

impl DraftTrainPathOrSpaceTime {
    pub(crate) fn restore(mapping: DraftTrainPathOrSpaceTimeMapping) -> Self {
        match mapping {
            DraftTrainPathOrSpaceTimeMapping::TrainPath(train_path_mapping) => {
                DraftTrainPathOrSpaceTime::TrainPath(DraftTrainPath::restore(train_path_mapping))
            }
            DraftTrainPathOrSpaceTimeMapping::SpaceTime(duration) => {
                DraftTrainPathOrSpaceTime::SpaceTime {
                    duration,
                    id_key: Uuid::new_v4(),
                }
            }
        }
    }
    pub(crate) fn new_with_template(template: &TemplateTrainPathOrSpaceTime) -> Self {
        match template {
            TemplateTrainPathOrSpaceTime::TrainPath(train_path) => {
                DraftTrainPathOrSpaceTime::TrainPath(DraftTrainPath::new_with_template(train_path))
            }
            TemplateTrainPathOrSpaceTime::SpaceTime(duration) => {
                DraftTrainPathOrSpaceTime::SpaceTime {
                    duration: duration.as_time_delta(),
                    id_key: Uuid::new_v4(),
                }
            }
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTrainPath {
    train_path_id: TrainPathId,
    name: String,
    train_type: TrainType,
    timeline_elements: Vec<DraftTimelineElement>,
}

#[cfg(test)]
impl Default for DraftTrainPath {
    fn default() -> Self {
        Self {
            train_path_id: TrainPathId::new_v4(),
            name: String::new(),
            train_type: TrainType::Local,
            timeline_elements: Vec::new(),
        }
    }
}
impl DraftTrainPath {
    pub(crate) fn new(name: String, train_type: TrainType) -> Self {
        Self {
            train_path_id: TrainPathId::new_v4(),
            name,
            train_type,
            timeline_elements: Vec::new(),
        }
    }

    pub(crate) fn restore(mapping: DraftTrainPathMapping) -> Self {
        Self {
            train_path_id: mapping.train_path_id,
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
            name: template.name().to_string(),
            train_type: template.train_type().clone(),
            timeline_elements: template
                .timeline_elements()
                .map(DraftTimelineElement::new_with_template)
                .collect(),
        }
    }

    pub(crate) fn train_path_id(&self) -> TrainPathId {
        self.train_path_id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn train_type(&self) -> &TrainType {
        &self.train_type
    }
    pub(crate) fn timeline_elements(&self) -> impl Iterator<Item = &DraftTimelineElement> {
        self.timeline_elements.iter()
    }

    pub(crate) fn element_ids<'a>(
        &'a self,
    ) -> impl Iterator<Item = TimelineElementId> + 'a + Clone {
        self.timeline_elements.iter().map(|e| e.id())
    }
    pub(crate) fn duration(&self) -> TimeDelta {
        self.timeline_elements
            .iter()
            .map(|e| e.total_duration())
            .sum()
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
            .push(DraftTimelineElement::new(name, segment, buffer));
    }
    pub(crate) fn timeline_elements_mut(
        &mut self,
    ) -> impl Iterator<Item = &mut DraftTimelineElement> {
        self.timeline_elements.iter_mut()
    }
    pub(crate) fn insert_timeline_element(
        &mut self,
        index: usize,
        name: String,
        segment: TimeDelta,
        buffer: TimeDelta,
    ) -> Result<(), CoreEditError> {
        insert(
            &mut self.timeline_elements,
            index,
            DraftTimelineElement::new(name, segment, buffer),
            elem_index_error,
        )
    }

    #[cfg(test)]
    pub(crate) fn push_elem_default(&mut self) {
        self.timeline_elements.push(DraftTimelineElement::default());
    }

    pub(crate) fn remove_timeline_element(
        &mut self,
        id: TimelineElementId,
    ) -> Result<(), CoreEditError> {
        let old_len = self.timeline_elements.len();
        self.timeline_elements.retain(|e| e.id() != id);
        let new_len = self.timeline_elements.len();
        if new_len == old_len {
            Err(InvalidOperationError::TimelineElementIdNotFound { id }.into())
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
