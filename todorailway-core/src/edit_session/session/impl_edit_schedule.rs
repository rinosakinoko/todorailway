use crate::{
    edit_session::{
        commands::{EditCommandForSchedule, EditCommandForTemplateSchedule},
        error::InvalidOperationError,
        models::{
            warnings_for_template_schedule, DraftTemplateScheduleWarning, ValidatedTemplateSchedule,
        },
        warnings_for_schedule, DraftSchedule, DraftScheduleMapping, DraftScheduleView,
        DraftScheduleWarning, DraftTemplateSchedule, DraftTemplateSchedulePersistMap,
        DraftTemplateScheduleView, IntoMEReult, TemplateSchedule, TemplateSchedulePersistMap,
        ValidatedSchedule, ValidationError,
    },
    models::{Schedule, ScheduleMapping},
};

use super::*;

impl CoreEditSession {
    pub fn edit_schedule(
        &mut self,
        command: EditCommandForSchedule,
    ) -> Result<
        (
            DraftScheduleView,
            Vec<DraftScheduleWarning>,
            DraftScheduleMapping,
        ),
        CoreEditError,
    > {
        let draft = match &mut self.draft {
            Draft::Schedule(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        apply_command_to_draft_schedule(draft, command)?;

        Ok((
            DraftScheduleView::from(&*draft),
            warnings_for_schedule(draft),
            DraftScheduleMapping::from(&*draft),
        ))
    }

    pub fn finalize_schedule(&self) -> Result<ScheduleMapping, CoreEditError> {
        let draft = match &self.draft {
            Draft::Schedule(draft) => draft,
            _ => return Err(InvalidOperationError::NotSupportedCommandForThisDraftType.into()),
        };

        ValidatedSchedule::from_draft(draft)
            .into_meresult()
            .map(Into::<Schedule>::into)
            .map(Into::into)
            .map_err(Into::<ValidationError>::into)
            .map_err(Into::into)
    }
}

fn apply_command_to_draft_schedule(
    draft: &mut DraftSchedule,
    command: EditCommandForSchedule,
) -> Result<(), CoreEditError> {
    match command {};
    Ok(())
}
