use chrono::{DateTime, NaiveDate, NaiveTime, Utc};

use todorailway_types::TrainType;

use crate::edit_session::CoreEditError;
use crate::models::{
    CoreModelError, DraftSchedule, DraftScheduleMapping, DraftTemplateSchedule,
    DraftTemplateScheduleRestoreMap, DraftTemplateTrainPath, DraftTemplateTrainPathMapping,
    TemplateScheduleRestoreMap,
};

#[derive(Debug)]
pub(crate) enum Draft {
    Schedule(DraftSchedule),
    TemplateSchedule(DraftTemplateSchedule),
    TemplateTrainPath(DraftTemplateTrainPath),
}
impl Draft {
    pub(crate) fn new_schedule(start_time: DateTime<Utc>, name: String) -> Self {
        Self::Schedule(DraftSchedule::new(start_time, name))
    }
    pub(crate) fn new_schedule_from_template(
        template: TemplateScheduleRestoreMap,
        date: NaiveDate,
    ) -> Result<Self, CoreEditError> {
        Ok(Self::Schedule(DraftSchedule::new_with_template(
            &template.try_into().map_err(Into::<CoreModelError>::into)?,
            date,
        )))
    }
    pub(crate) fn from_schedule_mapping(mapping: DraftScheduleMapping) -> Self {
        Self::Schedule(DraftSchedule::restore(mapping))
    }

    pub(crate) fn new_template_schedule(start_time: NaiveTime, name: String) -> Self {
        Self::TemplateSchedule(DraftTemplateSchedule::new(start_time, name))
    }
    pub(crate) fn new_template_train_path(name: String, train_type: TrainType) -> Self {
        Self::TemplateTrainPath(DraftTemplateTrainPath::new(name, train_type))
    }

    pub(crate) fn from_template_schedule_mapping(
        mapping: DraftTemplateScheduleRestoreMap,
    ) -> Result<Self, CoreEditError> {
        Ok(Self::TemplateSchedule(DraftTemplateSchedule::restore(
            mapping,
        )?))
    }
    pub(crate) fn from_template_train_path_mapping(mapping: DraftTemplateTrainPathMapping) -> Self {
        Self::TemplateTrainPath(DraftTemplateTrainPath::restore(mapping))
    }
}
