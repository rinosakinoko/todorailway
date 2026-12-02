use chrono::TimeDelta;
use todorailway_contracts as cont;
use todorailway_io as io;

use crate::adapter::helper::{
    try_naivetime_from_string, try_string_into_uuid, try_timestamp_millis_into_datetime,
    try_train_type_from_str,
};

pub(crate) fn try_schedule_list_io_to_contract(
    io: io::IoScheduleList,
) -> Result<cont::ScheduleList, crate::error::EngineError> {
    let schedules = io
        .schedules
        .into_iter()
        .map(try_schedule_summary_io_to_contract)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(cont::ScheduleList { schedules })
}
fn try_schedule_summary_io_to_contract(
    io: io::IoScheduleSummary,
) -> Result<cont::ScheduleSummary, crate::error::EngineError> {
    Ok(cont::ScheduleSummary {
        schedule_id: try_string_into_uuid(io.schedule_id, "schedule_id")?,
        version: io.version,
        is_archived: io.is_archived,
        name: io.name,
        start_time: try_timestamp_millis_into_datetime(
            io.start_time_unix_ms,
            "start_time_unix_ms",
        )?
        .into(),
        cached_duration_sec: TimeDelta::milliseconds(io.cashed_duration_ms).into(),
    })
}

pub(crate) fn try_template_schedule_list_io_to_contract(
    io: io::IoTemplateScheduleList,
) -> Result<cont::TemplateScheduleList, crate::error::EngineError> {
    let schedules = io
        .template_schedules
        .into_iter()
        .map(try_template_schedule_summary_io_to_contract)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(cont::TemplateScheduleList {
        template_schedules: schedules,
    })
}
fn try_template_schedule_summary_io_to_contract(
    io: io::IoTemplateScheduleSummary,
) -> Result<cont::TemplateScheduleSummary, crate::error::EngineError> {
    Ok(cont::TemplateScheduleSummary {
        name: io.name,
        template_schedule_id: try_string_into_uuid(
            io.template_schedule_id,
            "template_schedule_id",
        )?,
        start_time: try_naivetime_from_string(&io.start_time)?,
    })
}

pub(crate) fn try_template_train_path_list_io_to_contract(
    io: io::IoTemplateTrainPathList,
) -> Result<cont::TemplateTrainPathList, crate::error::EngineError> {
    let train_paths = io
        .template_train_paths
        .into_iter()
        .map(try_template_train_path_summary_io_to_contract)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(cont::TemplateTrainPathList {
        template_train_paths: train_paths,
    })
}

fn try_template_train_path_summary_io_to_contract(
    io: io::IoTemplateTrainPathSummary,
) -> Result<cont::TemplateTrainPathSummary, crate::error::EngineError> {
    Ok(cont::TemplateTrainPathSummary {
        name: io.name,
        template_train_path_id: try_string_into_uuid(
            io.template_train_path_id,
            "template_train_path_id",
        )?,
        train_type: try_train_type_from_str(&io.train_type)?,
        cached_duration_sec: TimeDelta::milliseconds(io.cashed_duration_ms).into(),
    })
}
pub(crate) fn try_draft_schedule_list_io_to_contract(
    io: io::IoDraftScheduleList,
) -> Result<cont::DraftScheduleList, crate::error::EngineError> {
    let draft_schedules = io
        .draft_schedules
        .into_iter()
        .map(try_draft_schedule_summary_io_to_contract)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(cont::DraftScheduleList { draft_schedules })
}

fn try_draft_schedule_summary_io_to_contract(
    io: io::IoDraftScheduleSummary,
) -> Result<cont::DraftScheduleSummary, crate::error::EngineError> {
    Ok(cont::DraftScheduleSummary {
        draft_schedule_id: try_string_into_uuid(io.draft_schedule_id, "draft_schedule_id")?,
        schedule_id_source: try_string_into_uuid(io.schedule_id_source, "schedule_id_source")?,
        version: io.version,
        name: io.name,
        start_time: try_timestamp_millis_into_datetime(
            io.start_time_unix_ms,
            "start_time_unix_ms",
        )?
        .into(),
    })
}

pub(crate) fn try_draft_template_schedule_list_io_to_contract(
    io: io::IoDraftTemplateScheduleList,
) -> Result<cont::DraftTemplateScheduleList, crate::error::EngineError> {
    let draft_template_schedules = io
        .draft_template_schedules
        .into_iter()
        .map(try_draft_template_schedule_summary_io_to_contract)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(cont::DraftTemplateScheduleList {
        draft_template_schedules,
    })
}

fn try_draft_template_schedule_summary_io_to_contract(
    io: io::IoDraftTemplateScheduleSummary,
) -> Result<cont::DraftTemplateScheduleSummary, crate::error::EngineError> {
    Ok(cont::DraftTemplateScheduleSummary {
        draft_template_schedule_id: try_string_into_uuid(
            io.draft_template_schedule_id,
            "draft_template_schedule_id",
        )?,
        template_schedule_id_source: try_string_into_uuid(
            io.template_schedule_id_source,
            "template_schedule_id_source",
        )?,
        name: io.name,
        start_time: try_naivetime_from_string(&io.start_time)?,
    })
}
pub(crate) fn try_draft_template_train_path_list_io_to_contract(
    io: io::IoDraftTemplateTrainPathList,
) -> Result<cont::DraftTemplateTrainPathList, crate::error::EngineError> {
    let draft_template_train_paths = io
        .draft_template_train_paths
        .into_iter()
        .map(try_draft_template_train_path_summary_io_to_contract)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(cont::DraftTemplateTrainPathList {
        draft_template_train_paths,
    })
}

fn try_draft_template_train_path_summary_io_to_contract(
    io: io::IoDraftTemplateTrainPathSummary,
) -> Result<cont::DraftTemplateTrainPathSummary, crate::error::EngineError> {
    Ok(cont::DraftTemplateTrainPathSummary {
        draft_template_train_path_id: try_string_into_uuid(
            io.draft_template_train_path_id,
            "draft_template_train_path_id",
        )?,
        template_train_path_id_source: try_string_into_uuid(
            io.template_train_path_id_source,
            "template_train_path_id_source",
        )?,
        name: io.name,
        train_type: try_train_type_from_str(&io.train_type)?,
    })
}
