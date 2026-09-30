use todorailway_types::{DraftScheduleId, DraftTemplateScheduleId, DraftTemplateTrainPathId};

use crate::{
    edit_session::{
        DraftScheduleMapping, DraftTemplateSchedulePersistMap, DraftTemplateTrainPathMapping,
        TemplateSchedulePersistMap, TemplateTrainPathPersistMap,
    },
    models::ScheduleMapping,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistenceRequest {
    ops: Vec<PersistOp>,
}

impl PersistenceRequest {
    pub fn ops(&self) -> &[PersistOp] {
        &self.ops
    }

    pub fn into_parts(self) -> Vec<PersistOp> {
        self.ops
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersistOp {
    UpsertDraftSchedule {
        draft: DraftScheduleMapping,
    },
    UpsertDraftTemplateSchedule {
        draft: DraftTemplateSchedulePersistMap,
    },
    UpsertDraftTemplateTrainPath {
        draft: DraftTemplateTrainPathMapping,
    },

    SaveSchedule {
        schedule: ScheduleMapping,
    },
    UpsertTemplateSchedule {
        schedule: TemplateSchedulePersistMap,
    },
    UpsertTemplateTrainPath {
        train_path: TemplateTrainPathPersistMap,
    },

    DeleteDraftSchedule {
        draft_id: DraftScheduleId,
    },
    DeleteDraftTemplateSchedule {
        draft_id: DraftTemplateScheduleId,
    },
    DeleteDraftTemplateTrainPath {
        draft_id: DraftTemplateTrainPathId,
    },
}

#[derive(Debug)]
pub(crate) struct PersistenceRequestBuilder {
    ops: Vec<PersistOp>,
}

// builderだが、ループ内で使用しやすいように、メソッドチェーンは採用せず、単純に状態を更新していく形にする。
impl PersistenceRequestBuilder {
    pub(crate) fn new() -> Self {
        Self { ops: Vec::new() }
    }

    pub(crate) fn add_op(&mut self, op: PersistOp) {
        self.ops.push(op);
    }

    pub(crate) fn build(self) -> PersistenceRequest {
        PersistenceRequest { ops: self.ops }
    }
}
