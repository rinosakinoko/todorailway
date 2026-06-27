use chrono::Duration;
use todorailway_types::{TemplateTrainPathId, TrainPathId, TrainType};
use uuid::Uuid;

use crate::{
    edit_session::EditError,
    models::draft::{DraftId, DraftVersionId},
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
impl DraftTemplateTrainPath {
    pub(crate) fn new() -> Self {
        Self {
            train_path_id: None,
            draft_id: DraftId(Uuid::new_v4()),
            draft_version: DraftVersionId(1),
            name: None,
            train_type: None,
            timeline_elements: vec![DraftTemplateTimelineElement::default()],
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
    pub(crate) fn timeline_elements_mut(
        &mut self,
    ) -> impl Iterator<Item = &mut DraftTemplateTimelineElement> {
        self.timeline_elements.iter_mut()
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }
    pub(crate) fn set_train_type(&mut self, train_type: TrainType) {
        self.train_type = Some(train_type);
    }
    pub(crate) fn reorder_timeline_elements(
        &mut self,
        from: usize,
        to: usize,
    ) -> Result<(), EditError> {
        if from >= self.timeline_elements.len() || to >= self.timeline_elements.len() {
            return Err(EditError::InvalidIndex);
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
    duration: Duration,
}
impl DraftTemplateSegment {
    pub(crate) fn name(&self) -> Option<&String> {
        self.name.as_ref()
    }
    pub(crate) fn note(&self) -> Option<&String> {
        self.note.as_ref()
    }
    pub(crate) fn duration(&self) -> Duration {
        self.duration
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }
    pub(crate) fn set_note(&mut self, note: Option<String>) {
        self.note = note;
    }
    pub(crate) fn set_duration(&mut self, duration: Duration) {
        self.duration = duration;
    }
}
impl Default for DraftTemplateSegment {
    fn default() -> Self {
        Self {
            name: None,
            note: None,
            duration: Duration::minutes(25),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateBuffer {
    name: Option<String>,
    duration: Duration,
}
impl DraftTemplateBuffer {
    pub(crate) fn name(&self) -> Option<&String> {
        self.name.as_ref()
    }
    pub(crate) fn duration(&self) -> Duration {
        self.duration
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }
    pub(crate) fn clear_name(&mut self) {
        self.name = None;
    }
    pub(crate) fn set_duration(&mut self, duration: Duration) {
        self.duration = duration;
    }
}
impl Default for DraftTemplateBuffer {
    fn default() -> Self {
        Self {
            name: None,
            duration: Duration::minutes(5),
        }
    }
}
