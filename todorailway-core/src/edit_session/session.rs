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
        draft::Draft,
        persistence_request::PersistenceRequestBuilder,
        CoreEditError, EditPersistOp, EditPersistenceRequest,
    },
    models::{
        warnings_for_schedule, warnings_for_template_schedule, warnings_for_template_train_path,
        DraftSchedule, DraftScheduleMapping, DraftScheduleView, DraftScheduleWarning,
        DraftTemplateSchedule, DraftTemplateScheduleView, DraftTemplateScheduleWarning,
        DraftTemplateTrainPath, DraftTemplateTrainPathView, DraftTemplateTrainPathWarning,
        IntoMEReult, Schedule, TemplateSchedule, TemplateTrainPath, ValidatedSchedule,
        ValidatedTemplateSchedule, ValidatedTemplateTrainPath, ValidationError,
    },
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
    pub fn new(
        option: EditSessionInitOption,
    ) -> Result<(Self, EditPersistenceRequest), CoreEditError> {
        type Op = EditSessionInitOption;
        let draft = match option {
            Op::NewTemplateSchedule { name, start_time } => {
                Draft::new_template_schedule(start_time, name)
            }
            Op::DraftTemplateSchedule(mapping) => Draft::from_template_schedule_mapping(mapping)?,

            Op::NewTemplateTrainPath { name, train_type } => {
                Draft::new_template_train_path(name, train_type)
            }
            Op::DraftTemplateTrainPath(mapping) => Draft::from_template_train_path_mapping(mapping),
            Op::ReEditTemplateTrainPath(mapping) => {
                Draft::from_template_train_path_mapping(mapping.into())
            }

            Op::NewSchedule { name, start_time } => Draft::new_schedule(start_time, name),
            Op::NewScheduleFromTemplate(template, date) => {
                Draft::new_schedule_from_template(template, date)?
            }
            Op::DraftSchedule(mapping) => Draft::from_schedule_mapping(mapping),
            Op::ReEditSchedule(schedule) => Draft::from_schedule_mapping(
                DraftScheduleMapping::from_domain_with_version_incremention(schedule),
            ),
        };

        let req = persist_current_draft(&draft);

        Ok((
            Self {
                session_id: EditSessionId::new_v4(),
                draft,
            },
            req,
        ))
    }

    pub fn session_id(&self) -> &EditSessionId {
        &self.session_id
    }

    pub fn inspect(&self) -> DraftInspection {
        type I = DraftInspection;
        match self.draft {
            Draft::Schedule(ref draft) => I::Schedule {
                view: DraftScheduleView::from(draft),
                warnings: warnings_for_schedule(draft),
            },
            Draft::TemplateSchedule(ref draft) => I::TemplateSchedule {
                view: DraftTemplateScheduleView::from(draft),
                warnings: warnings_for_template_schedule(draft),
            },
            Draft::TemplateTrainPath(ref draft) => I::TemplateTrainPath {
                view: DraftTemplateTrainPathView::from(draft),
                warnings: warnings_for_template_train_path(draft),
            },
        }
    }

    pub fn finalize(&self) -> Result<EditPersistenceRequest, CoreEditError> {
        let finalized_persist_op = match &self.draft {
            Draft::Schedule(d) => gen_finalized_schedule_persist_op(d)?,
            Draft::TemplateSchedule(d) => gen_finalized_template_schedule_persist_op(d)?,
            Draft::TemplateTrainPath(d) => gen_finalized_template_train_path_persist_op(d)?,
        };

        let delete_draft_op = match &self.draft {
            Draft::Schedule(d) => EditPersistOp::DeleteDraftSchedule {
                draft_id: d.draft_id(),
            },
            Draft::TemplateSchedule(d) => EditPersistOp::DeleteDraftTemplateSchedule {
                draft_id: d.draft_id(),
            },
            Draft::TemplateTrainPath(d) => EditPersistOp::DeleteDraftTemplateTrainPath {
                draft_id: d.draft_id(),
            },
        };

        let request = {
            let mut b = PersistenceRequestBuilder::new();
            b.add_op(finalized_persist_op);
            b.add_op(delete_draft_op);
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

    Ok(EditPersistOp::UpsertTemplateSchedule { schedule })
}
fn gen_finalized_template_train_path_persist_op(
    draft: &DraftTemplateTrainPath,
) -> Result<EditPersistOp, CoreEditError> {
    let train_path = ValidatedTemplateTrainPath::from_draft(draft)
        .into_meresult()
        .map(Into::<TemplateTrainPath>::into)
        .map(Into::into)
        .map_err(Into::<ValidationError>::into)?;

    Ok(EditPersistOp::UpsertTemplateTrainPath { train_path })
}
fn persist_current_draft(draft: &Draft) -> EditPersistenceRequest {
    let persist_op = match draft {
        Draft::Schedule(ref d) => EditPersistOp::UpsertDraftSchedule { draft: d.into() },
        Draft::TemplateSchedule(ref d) => {
            EditPersistOp::UpsertDraftTemplateSchedule { draft: d.into() }
        }
        Draft::TemplateTrainPath(ref d) => {
            EditPersistOp::UpsertDraftTemplateTrainPath { draft: d.into() }
        }
    };

    let mut b = PersistenceRequestBuilder::new();
    b.add_op(persist_op);
    b.build()
}

pub struct EditResponse {
    pub draft: DraftInspection,
    pub persistence_request: EditPersistenceRequest,
}

pub enum DraftInspection {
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

#[cfg(test)]
mod _test;
