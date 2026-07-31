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
    pub schedule_id: Option<TemplateScheduleId>,
    pub draft_id: DraftTemplateScheduleId,
    pub name: Option<String>,
    pub note: Option<String>,
    pub start_time: Option<NaiveTime>,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimeForDraftView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TemplateTrainPathOrSpaceTimeForDraftView {
    TrainPath(TemplateTrainPathViewForDraft),
    DeletedTrainPath(TemplateTrainPathId),
    SpaceTime(TimeDelta),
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
            TemplateTrainPathOrSpaceTimeForDraft::SpaceTime(duration) => {
                TemplateTrainPathOrSpaceTimeForDraftView::SpaceTime(*duration)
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
                TemplateTrainPathOrSpaceTimeForDraftView::SpaceTime(_) => None,
            })
            .collect()
    }
}

impl From<&DraftTemplateSchedule> for DraftTemplateScheduleView {
    fn from(value: &DraftTemplateSchedule) -> Self {
        Self {
            schedule_id: value.schedule_id(),
            draft_id: value.draft_id(),
            name: value.name().map(|n| n.to_string()),
            note: value.note().map(|n| n.to_string()),
            start_time: value.start_time(),
            train_paths: value
                .train_paths()
                .map(|train_path| match train_path {
                    TemplateTrainPathOrSpaceTimeForDraft::TrainPath(train_path) => {
                        TemplateTrainPathOrSpaceTimeForDraftView::TrainPath(train_path.into())
                    }
                    TemplateTrainPathOrSpaceTimeForDraft::SpaceTime(duration) => {
                        TemplateTrainPathOrSpaceTimeForDraftView::SpaceTime(*duration)
                    }
                    TemplateTrainPathOrSpaceTimeForDraft::DeletedTrainPath(train_path_id) => {
                        TemplateTrainPathOrSpaceTimeForDraftView::DeletedTrainPath(*train_path_id)
                    }
                })
                .collect(),
        }
    }
}
