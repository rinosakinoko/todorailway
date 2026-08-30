pub(crate) use core_to_contracts::*;

use todorailway_contracts as cont;
use todorailway_core::edit_session as core;
mod core_to_contracts {
    use super::*;

    pub(crate) fn draft_template_schedule_view_core_to_contract(
        core: core::DraftTemplateScheduleView,
    ) -> cont::DraftTemplateScheduleView {
        cont::DraftTemplateScheduleView {
            schedule_id: *core.id_source.as_uuid(),
            draft_id: *core.draft_id.as_uuid(),
            name: core.name,
            note: core.note,
            start_time: core.start_time,
            train_paths: core
                .train_paths
                .into_iter()
                .map(template_train_path_or_space_time_for_draft_view_core_to_contract)
                .collect(),
        }
    }

    pub(crate) fn template_train_path_or_space_time_for_draft_view_core_to_contract(
        core: core::TemplateTrainPathOrSpaceTimeForDraftView,
    ) -> cont::TemplateTrainPathOrSpaceTimeForDraftView {
        type V = core::TemplateTrainPathOrSpaceTimeForDraftView;
        match core {
            V::TrainPath(train_path) => cont::TemplateTrainPathOrSpaceTimeForDraftView::TrainPath {
                view: template_train_path_for_draft_view_core_to_contract(train_path),
            },
            V::DeletedTrainPath(train_path_id) => {
                cont::TemplateTrainPathOrSpaceTimeForDraftView::DeletedTrainPath {
                    id: *train_path_id.as_uuid(),
                }
            }
            V::SpaceTime { duration, id_key } => {
                cont::TemplateTrainPathOrSpaceTimeForDraftView::SpaceTime {
                    duration_sec: duration.into(),
                    id_key,
                }
            }
        }
    }

    pub(crate) fn template_train_path_for_draft_view_core_to_contract(
        core: core::TemplateTrainPathViewForDraft,
    ) -> cont::TemplateTrainPathViewForDraft {
        cont::TemplateTrainPathViewForDraft {
            id: *core.id.as_uuid(),
            name: core.name,
            train_type: core.train_type,
            timeline_elements: core
                .timeline_elements
                .into_iter()
                .map(template_timeline_element_for_draft_view_core_to_contract)
                .collect(),
            cached_duration_sec: core.cached_duration.into(),
        }
    }
    pub(crate) fn template_timeline_element_for_draft_view_core_to_contract(
        core: core::TemplateTimelineElementViewForDraft,
    ) -> cont::TemplateTimelineElementViewForDraft {
        cont::TemplateTimelineElementViewForDraft {
            name: core.name,
            note: core.note,
            segment: core.segment.into(),
            buffer: core.buffer.into(),
        }
    }
}
