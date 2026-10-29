use todorailway_contracts as cont;
use todorailway_core::models as core;
use todorailway_io as io;

pub(crate) mod io_to_contract {

    use crate::{
        EngineError, EngineOp,
        adapter::{
            try_from_json_string, try_io_schedule_into_mapping, try_string_into_uuid,
            try_timedelta_millis_into_timedelta, try_timestamp_millis_into_datetime,
            try_train_type_from_str,
        },
        error::MapErrIntoEngine,
    };

    use super::*;

    pub(crate) fn schedule_io_to_contract_view(
        io: io::IoSchedule,
    ) -> Result<cont::ScheduleView, EngineError> {
        let map = try_io_schedule_into_mapping(io)?;

        let view: core::ScheduleView = TryInto::<core::ScheduleView>::try_into(map)
            .map_err_into_engine(EngineOp::LoadSchedule)?;

        Ok(cont::ScheduleView {
            schedule_id: *view.key.id().as_uuid(),
            version: view.key.version().value(),
            name: view.name,
            note: view.note,
            is_archived: view.is_archived,
            start_time: view.start_time.into(),
            cached_duration_sec: view.cached_duration.into(),
            train_paths: view
                .train_paths
                .into_iter()
                .map(train_path_view_core_to_contract)
                .collect(),
            tasks: view
                .tasks
                .into_iter()
                .map(task_view_core_to_contract)
                .collect(),
        })
    }

    fn train_path_view_core_to_contract(core: core::TrainPathView) -> cont::TrainPathView {
        cont::TrainPathView {
            id: *core.id.as_uuid(),
            name: core.name,
            train_type: core.train_type,
            timeline_elements: core
                .timeline_elements
                .into_iter()
                .map(timeline_element_view_core_to_contract)
                .collect(),
            cached_duration_sec: core.cached_duration.into(),
            cached_start_time: core.cached_start_time.into(),
            interval_from_previous: core.interval_from_previous.map(|i| i.into()),
        }
    }
    fn timeline_element_view_core_to_contract(
        core: core::TimelineElementView,
    ) -> cont::TimelineElementView {
        cont::TimelineElementView {
            id: *core.id.as_uuid(),
            name: core.name,
            note: core.note,
            segment_sec: core.segment.into(),
            buffer_sec: core.buffer.into(),
        }
    }
    fn task_view_core_to_contract(core: core::TaskView) -> cont::TaskView {
        cont::TaskView {
            id: *core.id.as_uuid(),
            title: core.title,
            note: core.note,
            element_id: core.element_id.map(|i| *i.as_uuid()),
        }
    }

    pub(crate) fn draft_schedule_io_to_contract_view(
        io: io::IoDraftSchedule,
    ) -> Result<cont::DraftScheduleView, EngineError> {
        Ok(cont::DraftScheduleView {
            schedule_key: (
                try_string_into_uuid(io.id_source, "draft_schedule.schedule_id")?,
                io.version,
            ),
            draft_id: try_string_into_uuid(io.draft_id, "draft_schedule.draft_id")?,
            name: io.name,
            note: io.note,
            is_archived: io.is_archived,
            start_time: try_timestamp_millis_into_datetime(
                io.start_time,
                "draft_schedule.start_time",
            )?
            .into(),
            train_paths: try_from_json_string(&io.train_paths_json)?,
            tasks: try_from_json_string(&io.tasks_json)?,
        })
    }

    pub(crate) fn template_train_path_io_to_contract_view(
        io: io::IoTemplateTrainPath,
    ) -> Result<cont::TemplateTrainPathView, EngineError> {
        Ok(cont::TemplateTrainPathView {
            id: try_string_into_uuid(io.id, "template_train_path.train_path_id")?,
            cached_duration: try_timedelta_millis_into_timedelta(
                io.cached_duration_ms,
                "template_train_path.cached_duration_ms",
            )?
            .into(),
            name: io.name,
            train_type: try_train_type_from_str(&io.train_type)?,
            timeline_elements: try_from_json_string(&io.timeline_elements_json)?,
        })
    }

    pub(crate) fn draft_template_train_path_io_to_contract_view(
        io: io::IoDraftTemplateTrainPath,
    ) -> Result<cont::DraftTemplateTrainPathView, EngineError> {
        Ok(cont::DraftTemplateTrainPathView {
            draft_id: try_string_into_uuid(io.draft_id, "draft_template_train_path.draft_id")?,
            train_path_id: try_string_into_uuid(
                io.id_source,
                "draft_template_train_path.train_path_id",
            )?,
            name: io.name,
            train_type: try_train_type_from_str(&io.train_type)?,
            timeline_elements: try_from_json_string(&io.timeline_elements_json)?,
        })
    }
}
