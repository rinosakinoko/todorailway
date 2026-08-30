use chrono::{NaiveTime, TimeDelta};
use nonempty_collections::NonEmptyIterator;
use serde::{Deserialize, Serialize};
use todorailway_types::{
    DraftTemplateScheduleId, TemplateScheduleId, TemplateTrainPathId, TrainType,
};

use crate::edit_session::{
    models::draft::template_schedule::for_edit::{
        DraftTemplateSchedule, TemplateTrainPathOrSpaceTimeForDraft,
    },
    TemplateTimelineElement, TemplateTrainPath,
};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateScheduleView {
    pub id_source: TemplateScheduleId,
    pub draft_id: DraftTemplateScheduleId,
    pub name: String,
    pub note: Option<String>,
    pub start_time: NaiveTime,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimeForDraftView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TemplateTrainPathOrSpaceTimeForDraftView {
    TrainPath(TemplateTrainPathViewForDraft),
    DeletedTrainPath(TemplateTrainPathId),
    SpaceTime { duration: TimeDelta, id_key: String },
}

impl From<&TemplateTrainPathOrSpaceTimeForDraft> for TemplateTrainPathOrSpaceTimeForDraftView {
    fn from(value: &TemplateTrainPathOrSpaceTimeForDraft) -> Self {
        match value {
            TemplateTrainPathOrSpaceTimeForDraft::TrainPath(train_path) => {
                TemplateTrainPathOrSpaceTimeForDraftView::TrainPath(train_path.into())
            }
            TemplateTrainPathOrSpaceTimeForDraft::DeletedTrainPath(train_path_id) => {
                TemplateTrainPathOrSpaceTimeForDraftView::DeletedTrainPath(*train_path_id)
            }
            TemplateTrainPathOrSpaceTimeForDraft::SpaceTime { duration, id_key } => {
                TemplateTrainPathOrSpaceTimeForDraftView::SpaceTime {
                    duration: *duration,
                    id_key: id_key.to_string(),
                }
            }
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateTrainPathViewForDraft {
    pub id: TemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<TemplateTimelineElementViewForDraft>,
    pub cached_duration: TimeDelta,
}

impl From<&TemplateTrainPath> for TemplateTrainPathViewForDraft {
    fn from(value: &TemplateTrainPath) -> Self {
        Self {
            id: value.id(),
            name: value.name().to_string(),
            train_type: value.train_type().clone(),
            timeline_elements: value
                .timeline_elements()
                .map(TemplateTimelineElementViewForDraft::from)
                .collect(),
            cached_duration: value.duration().as_time_delta(),
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TemplateTimelineElementViewForDraft {
    pub name: String,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}

impl From<&TemplateTimelineElement> for TemplateTimelineElementViewForDraft {
    fn from(value: &TemplateTimelineElement) -> Self {
        Self {
            name: value.name().to_string(),
            note: value.note().map(|n| n.to_string()),
            segment: value.segment().as_time_delta(),
            buffer: value.buffer().as_time_delta(),
        }
    }
}

impl DraftTemplateScheduleView {
    pub fn train_path_ids(&self) -> Vec<TemplateTrainPathId> {
        self.train_paths
            .iter()
            .filter_map(|train_path| match train_path {
                TemplateTrainPathOrSpaceTimeForDraftView::TrainPath(train_path) => {
                    Some(train_path.id)
                }
                TemplateTrainPathOrSpaceTimeForDraftView::DeletedTrainPath(train_path_id) => {
                    Some(*train_path_id)
                }
                TemplateTrainPathOrSpaceTimeForDraftView::SpaceTime { .. } => None,
            })
            .collect()
    }
}

impl From<&DraftTemplateSchedule> for DraftTemplateScheduleView {
    fn from(value: &DraftTemplateSchedule) -> Self {
        Self {
            id_source: value.id_source(),
            draft_id: value.draft_id(),
            name: value.name().to_string(),
            note: value.note().map(|n| n.to_string()),
            start_time: value.start_time(),
            train_paths: value
                .train_paths()
                .map(|train_path| match train_path {
                    TemplateTrainPathOrSpaceTimeForDraft::TrainPath(train_path) => {
                        TemplateTrainPathOrSpaceTimeForDraftView::TrainPath(train_path.into())
                    }
                    TemplateTrainPathOrSpaceTimeForDraft::SpaceTime { duration, id_key } => {
                        TemplateTrainPathOrSpaceTimeForDraftView::SpaceTime {
                            duration: *duration,
                            id_key: id_key.to_string(),
                        }
                    }
                    TemplateTrainPathOrSpaceTimeForDraft::DeletedTrainPath(train_path_id) => {
                        TemplateTrainPathOrSpaceTimeForDraftView::DeletedTrainPath(*train_path_id)
                    }
                })
                .collect(),
        }
    }
}
