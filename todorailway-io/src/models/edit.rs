use crate::{
    IoDraftSchedule, IoDraftTemplateScheduleForPersistence, IoDraftTemplateTrainPath, IoSchedule,
    IoTemplateScheduleForPersistence, IoTemplateTrainPath,
};

pub enum SaveOpType {
    Schedule(IoSchedule),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum UpsertOpType {
    DraftSchedule(IoDraftSchedule),
    DraftTemplateSchedule(IoDraftTemplateScheduleForPersistence),
    DraftTemplateTrainPath(IoDraftTemplateTrainPath),
    TemplateSchedule(IoTemplateScheduleForPersistence),
    TemplateTrainPath(IoTemplateTrainPath),
}

// 学習メモ：idで、NewTypeを使わないのであれば、しっかりとフィールド名で区別できるようにすること！！！！！曖昧な名前にすると、後々混同して地獄を見るぞ！！！！
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DeleteOpType {
    DraftSchedule {
        draft_schedule_id: String,
    },
    DraftTemplateSchedule {
        draft_template_schedule_id: String,
    },
    DraftTemplateTrainPath {
        draft_template_train_path_id: String,
    },
    TemplateSchedule {
        template_schedule_id: String,
    },
    TemplateTrainPath {
        template_train_path_id: String,
    },
    Schedule {
        schedule_id: String,
    },
}
