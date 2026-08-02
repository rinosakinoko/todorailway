use crate::{
    IoDraftTemplateSchedule, IoDraftTemplateScheduleForPersistence, IoSchedule, IoTemplateSchedule,
    IoTemplateScheduleForPersistence, IoTemplateTrainPathOrSpaceTime,
    IoTemplateTrainPathOrSpaceTimeForDraft, IoTemplateTrainPathOrSpaceTimeForDraftPersistence,
    IoTemplateTrainPathOrSpaceTimeForPersistence, SaveOpType, TodorailwayStore,
    test_materials::IoTestError,
};

pub async fn save_schedule(
    store: &impl TodorailwayStore,
    schedule: IoSchedule,
) -> Result<(), IoTestError> {
    store.save(SaveOpType::Schedule(schedule.clone())).await?;
    Ok(())
}

pub fn temp_sche_into_for_persist(s: IoTemplateSchedule) -> IoTemplateScheduleForPersistence {
    let train_paths = {
        type N = IoTemplateTrainPathOrSpaceTime;
        type P = IoTemplateTrainPathOrSpaceTimeForPersistence;
        s.train_paths
            .into_iter()
            .map(|path| match path {
                N::TrainPath(p) => P::TrainPath(p.id),
                N::SpaceTime(d) => P::SpaceTime(d),
                N::DeletedTrainPath(p) => panic!("テスト用のIoTemplateScheduleにDeletedTrainPathが含まれています。保存処理または復元処理に不具合がある可能性があります。{}", p),
            })
            .collect()
    };
    IoTemplateScheduleForPersistence {
        id: s.id,
        name: s.name,
        note: s.note,
        start_time: s.start_time,
        cached_duration_ms: s.cached_duration_ms,
        train_paths,
    }
}

pub fn draft_temp_sche_into_for_persist(
    s: IoDraftTemplateSchedule,
) -> IoDraftTemplateScheduleForPersistence {
    let train_paths = {
        type N = IoTemplateTrainPathOrSpaceTimeForDraft;
        type P = IoTemplateTrainPathOrSpaceTimeForDraftPersistence;

        s.train_paths
            .into_iter()
            .map(|path| match path {
                N::TrainPath(p) => P::TrainPath(p.id),
                N::SpaceTime(d) => P::SpaceTime(d),
                N::DeletedTrainPath(p) => P::DeletedTrainPath(p),
            })
            .collect()
    };
    IoDraftTemplateScheduleForPersistence {
        id: s.id,
        draft_id: s.draft_id,
        name: s.name,
        note: s.note,
        start_time: s.start_time,
        train_paths,
    }
}
