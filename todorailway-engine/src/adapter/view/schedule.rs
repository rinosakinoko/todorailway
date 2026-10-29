use todorailway_contracts as cont;
use todorailway_io as io;

pub(crate) mod io_to_contract {
    use crate::{
        EngineError,
        adapter::{
            try_from_json_string, try_string_into_uuid, try_timedelta_millis_into_timedelta,
            try_timestamp_millis_into_datetime, try_train_type_from_str,
        },
    };

    use super::*;

    pub(crate) fn schedule_io_to_contract_view(
        io: io::IoSchedule,
    ) -> Result<cont::ScheduleView, EngineError> {
        Ok(cont::ScheduleView {
            schedule_id: try_string_into_uuid(io.id, "schedule_id")?,
            version: io.version,
            name: io.name,
            note: io.note,
            start_time: try_timestamp_millis_into_datetime(
                io.start_time,
                "rawschedule.start_time",
            )?
            .into(),
            train_paths: try_from_json_string(&io.train_paths_json)?,
            tasks: try_from_json_string(&io.tasks_json)?,
            cached_duration_sec: try_timedelta_millis_into_timedelta(
                io.cached_duration_ms,
                "rawschedule.cached_duration_ms",
            )?
            .into(),
            is_archived: io.is_archived,
        })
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
