use serde::{Deserialize, Serialize};
use uuid::Uuid;
mod impl_edit_schedule;
mod impl_edit_temp_path;
mod impl_edit_temp_schedule;

use crate::{
    edit_session::{
        commands::{
            EditCommandForTemplateTimelineElement, EditCommandForTemplateTrainPath,
            EditSessionInitOption,
        },
        models::Draft,
        persistence_request::PersistenceRequestBuilder,
        warnings_for_schedule, warnings_for_template_schedule, warnings_for_template_train_path,
        AvailableCommands, CoreEditError, DraftSchedule, DraftScheduleMapping, DraftScheduleView,
        DraftScheduleWarning, DraftTemplateSchedule, DraftTemplateScheduleView,
        DraftTemplateScheduleWarning, DraftTemplateTrainPath, DraftTemplateTrainPathView,
        DraftTemplateTrainPathWarning, EditPersistOp, EditPersistenceRequest, IntoMEReult,
        TemplateSchedule, TemplateTrainPath, ValidatedSchedule, ValidatedTemplateSchedule,
        ValidatedTemplateTrainPath, ValidationError,
    },
    models::Schedule,
};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct EditSessionId(Uuid);
impl EditSessionId {
    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug)]
pub struct CoreEditSession {
    session_id: EditSessionId,
    draft: Draft,
}
// 編集ロジックは、Draftの型ごとに分けて子モジュール内に実装しています
impl CoreEditSession {
    pub fn new(option: EditSessionInitOption) -> Result<Self, CoreEditError> {
        let draft = match option {
            EditSessionInitOption::NewTemplateSchedule => Draft::new_template_schedule(),
            EditSessionInitOption::RestoreTemplateSchedule(mapping) => {
                Draft::from_template_schedule_mapping(mapping)?
            }

            EditSessionInitOption::NewTemplateTrainPath => Draft::new_template_train_path(),
            EditSessionInitOption::RestoreTemplateTrainPath(mapping) => {
                Draft::from_template_train_path_mapping(mapping)
            }

            EditSessionInitOption::NewSchedule(start_time) => Draft::new_schedule(start_time),
            EditSessionInitOption::NewScheduleFromTemplate(template, date) => {
                Draft::new_schedule_from_template(template, date)?
            }
            EditSessionInitOption::RestoreSchedule(mapping) => {
                Draft::from_schedule_mapping(mapping)
            }
            EditSessionInitOption::ReEditSchedule(schedule) => Draft::from_schedule_mapping(
                DraftScheduleMapping::from_domain_with_version_incremention(schedule),
            ),
        };
        Ok(Self {
            session_id: EditSessionId::new_v4(),
            draft,
        })
    }

    pub fn session_id(&self) -> &EditSessionId {
        &self.session_id
    }

    pub fn inspect(&self) -> EditSessionInspection {
        match self.draft {
            Draft::Schedule(ref draft) => EditSessionInspection {
                draft: DraftDetails::Schedule {
                    view: DraftScheduleView::from(draft),
                    warnings: warnings_for_schedule(draft),
                },
                available_commands: self.draft.available_commands(),
            },
            Draft::TemplateSchedule(ref draft) => EditSessionInspection {
                draft: DraftDetails::TemplateSchedule {
                    view: DraftTemplateScheduleView::from(draft),
                    warnings: warnings_for_template_schedule(draft),
                },
                available_commands: self.draft.available_commands(),
            },
            Draft::TemplateTrainPath(ref draft) => EditSessionInspection {
                draft: DraftDetails::TemplateTrainPath {
                    view: DraftTemplateTrainPathView::from(draft),
                    warnings: warnings_for_template_train_path(draft),
                },
                available_commands: self.draft.available_commands(),
            },
        }
    }

    pub fn finalize(&self) -> Result<EditPersistenceRequest, CoreEditError> {
        let finalized_persist_op = match &self.draft {
            Draft::Schedule(d) => gen_finalized_schedule_persist_op(d)?,
            Draft::TemplateSchedule(d) => gen_finalized_template_schedule_persist_op(d)?,
            Draft::TemplateTrainPath(d) => gen_finalized_template_train_path_persist_op(d)?,
        };

        let request = {
            let mut b = PersistenceRequestBuilder::new();
            b.add_op(finalized_persist_op);
            b.add_op(EditPersistOp::DeleteDraft {
                draft_id: self.draft.draft_id(),
            });
            b.build()
        };

        Ok(request)
    }
}

fn gen_finalized_schedule_persist_op(
    draft: &DraftSchedule,
) -> Result<EditPersistOp, CoreEditError> {
    let schedule = ValidatedSchedule::from_draft(draft)
        .into_meresult()
        .map(Into::<Schedule>::into)
        .map(Into::into)
        .map_err(Into::<ValidationError>::into)?;

    Ok(EditPersistOp::SaveSchedule { schedule })
}
fn gen_finalized_template_schedule_persist_op(
    draft: &DraftTemplateSchedule,
) -> Result<EditPersistOp, CoreEditError> {
    let schedule = ValidatedTemplateSchedule::from_draft(draft)
        .into_meresult()
        .map(Into::<TemplateSchedule>::into)
        .map(Into::into)
        .map_err(Into::<ValidationError>::into)?;

    Ok(EditPersistOp::SaveTemplateSchedule { schedule })
}
fn gen_finalized_template_train_path_persist_op(
    draft: &DraftTemplateTrainPath,
) -> Result<EditPersistOp, CoreEditError> {
    let train_path = ValidatedTemplateTrainPath::from_draft(draft)
        .into_meresult()
        .map(Into::<TemplateTrainPath>::into)
        .map(Into::into)
        .map_err(Into::<ValidationError>::into)?;

    Ok(EditPersistOp::SaveTemplateTrainPath { train_path })
}

pub struct EditResponse<V, W> {
    pub draft_view: V,
    pub warnings: Vec<W>,
    pub available_commands: AvailableCommands,
    pub persistence_request: EditPersistenceRequest,
}

pub struct EditSessionInspection {
    pub draft: DraftDetails,
    pub available_commands: AvailableCommands,
}
pub enum DraftDetails {
    Schedule {
        view: DraftScheduleView,
        warnings: Vec<DraftScheduleWarning>,
    },
    TemplateSchedule {
        view: DraftTemplateScheduleView,
        warnings: Vec<DraftTemplateScheduleWarning>,
    },
    TemplateTrainPath {
        view: DraftTemplateTrainPathView,
        warnings: Vec<DraftTemplateTrainPathWarning>,
    },
}
