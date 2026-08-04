use crate::{
    IoDraftTemplateScheduleForPersistence, IoDraftTemplateScheduleForRestore, IoSchedule,
    IoTemplateScheduleForPersistence, IoTemplateScheduleForRestore,
    IoTemplateTrainPathOrSpaceTimeForDraftPersistence,
    IoTemplateTrainPathOrSpaceTimeForDraftRestore, IoTemplateTrainPathOrSpaceTimeForPersistence,
    IoTemplateTrainPathOrSpaceTimeForRestore, SaveOpType, TodorailwayStore,
    test_materials::IoTestError,
};

pub async fn save_schedule(
    store: &impl TodorailwayStore,
    schedule: IoSchedule,
) -> Result<(), IoTestError> {
    store.save(SaveOpType::Schedule(schedule.clone())).await?;
    Ok(())
}

pub fn temp_sche_into_for_persist(
    s: IoTemplateScheduleForRestore,
) -> IoTemplateScheduleForPersistence {
    let train_paths = {
        type N = IoTemplateTrainPathOrSpaceTimeForRestore;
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
    s: IoDraftTemplateScheduleForRestore,
) -> IoDraftTemplateScheduleForPersistence {
    let train_paths = {
        type N = IoTemplateTrainPathOrSpaceTimeForDraftRestore;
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
        template_schedule_id: s.id,
        draft_id: s.draft_id,
        name: s.name,
        note: s.note,
        start_time: s.start_time,
        train_paths,
    }
}
