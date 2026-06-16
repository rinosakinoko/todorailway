use todorailway_types::ScheduleKey;

use crate::{
    DispatchSessionInitData, IoSchedule, TodorailwayStoreTestExtention,
    test_materials::{InsertDispatcherSnapshotRequest, IoTestError},
};

pub async fn cannot_restore_with_snapshot_only(
    store: &impl TodorailwayStoreTestExtention,
    schedule: IoSchedule,
    req: InsertDispatcherSnapshotRequest,
) -> Result<(), IoTestError> {
    // given
    if ScheduleKey::new(schedule.id, schedule.version) != req.key {
        return Err(IoTestError::PreconditionNotMet {
            details: "schedule and request key mismatch".to_string(),
            source: None,
        });
    };
    store.save_instance_schedule(schedule.clone()).await?;

    // when
    store.apply_persistence_request(req.into()).await?;

    // then
    // snapshotのみの場合は、復元なしのスケジュールが返るはず
    let result = store.load_dispatch_session_init_latest().await?;
    match result {
        DispatchSessionInitData::ScheduleWithoutRestoration(s)
            if s.id == schedule.id && s.version == schedule.version =>
        {
            Ok(())
        }
        _ => Err(IoTestError::AssertionFailed {
            details: "snapshotのみ保存の場合は、復元なしのスケジュールが返るはずだが、異なる結果が返された".to_string(),
            source: None,
        }),
    }
}
