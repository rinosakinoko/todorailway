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
        .map(|s| try_schedule_summary_io_to_contract(s))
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
    })
}

pub(crate) fn try_template_schedule_list_io_to_contract(
    io: io::IoTemplateScheduleList,
) -> Result<cont::TemplateScheduleList, crate::error::EngineError> {
    let schedules = io
        .schedules
        .into_iter()
        .map(|s| try_template_schedule_summary_io_to_contract(s))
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
        .train_paths
        .into_iter()
        .map(|s| try_template_train_path_summary_io_to_contract(s))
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
    })
}
