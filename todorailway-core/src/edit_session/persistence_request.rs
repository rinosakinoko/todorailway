use todorailway_types::ScheduleKey;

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
pub enum PersistOp {}

#[derive(Debug)]
pub(crate) struct PersistenceRequestBuilder {
    schedule_key: ScheduleKey,
    ops: Vec<PersistOp>,
}

// builderだが、ループ内で使用しやすいように、メソッドチェーンは採用せず、単純に状態を更新していく形にする。
impl PersistenceRequestBuilder {
    pub(crate) fn new(schedule_key: ScheduleKey) -> Self {
        Self {
            schedule_key,
            ops: Vec::new(),
        }
    }
}
