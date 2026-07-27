#[cfg(test)]
mod tests {
    use chrono::{DateTime, Duration, TimeDelta, TimeZone, Utc};
    use todorailway_core::{
        dispatch_session::{
            DispatchPersistOp as CoreOp, DispatchPersistenceRequest as CoreReq, DispatchSession,
            RestoreTriplet as CoreTriplet,
        },
        models::ScheduleMapping,
        test_fixture::disp_session_triplet::triplet_after,
    };
    use todorailway_io::{DispatchPersistenceRequest as IoReq, RestoreTriplet as IoTriplet};
    use todorailway_types::ScheduleKey;

    use crate::adapter::{
        core_to_io::{
            try_core_persistence_request_into_io, try_core_restore_triplet_into_io,
            try_schedule_mapping_into_io,
        },
        io_to_core::{
            try_io_persistence_op_into_core, try_io_restore_triplet_into_core,
            try_io_schedule_into_mapping,
        },
    };

    fn base_time() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
    }
    fn schedule_2path_each_1elem_set_2tasks_each_seg(base_time: DateTime<Utc>) -> ScheduleMapping {
        ScheduleMapping {
            key: ScheduleKey::default(),
            name: "Test Schedule".into(),
            note: None,
            is_archived: false,
            start_time: base_time,
            train_paths: vec![],
            tasks: vec![],
            cached_duration: TimeDelta::hours(1),
        }
    }
    fn schedule_1path_2elem_set_2tasks_each_seg(base_time: DateTime<Utc>) -> ScheduleMapping {
        ScheduleMapping {
            key: ScheduleKey::default(),
            name: "Test Schedule".into(),
            note: None,
            is_archived: false,
            start_time: base_time,
            train_paths: vec![],
            tasks: vec![],
            cached_duration: TimeDelta::hours(1),
        }
    }
    #[test]
    fn schedule_conversion_works() {
        let original_raw_schedule = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
        let io_schedule = try_schedule_mapping_into_io(original_raw_schedule.clone()).unwrap();
        let reverted_raw_schedule = try_io_schedule_into_mapping(io_schedule).unwrap();
        assert_eq!(original_raw_schedule, reverted_raw_schedule);
    }

    fn gen_req() -> [CoreReq; 3] {
        let schedule = schedule_1path_2elem_set_2tasks_each_seg(base_time());
        let first_elem_id = schedule.train_paths[0].timeline_elements[0].id();
        let task_id_in_first_elem = schedule
            .tasks
            .iter()
            .find(|t| t.segment_id.unwrap() == first_elem_id)
            .unwrap()
            .id;
        let mut session = DispatchSession::new(schedule).unwrap();
        let (_, req_1) = session.progress(base_time()).unwrap();
        let (_, req_2) = session
            .complete_task(task_id_in_first_elem, base_time() + Duration::minutes(10))
            .unwrap();
        let (_, req_3) = session
            .progress(base_time() + Duration::minutes(15))
            .unwrap();

        [req_1, req_2, req_3]
    }

    #[test]
    fn persistence_conversion_works() {
        let core_reqs = gen_req();
        let io_reqs: Vec<IoReq> = core_reqs
            .clone()
            .into_iter()
            .map(try_core_persistence_request_into_io)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        for (core_req, io_req) in core_reqs.into_iter().zip(io_reqs.into_iter()) {
            assert_eq!(
                (
                    core_req.schedule_key().uuid().to_string(),
                    core_req.schedule_key().version_value()
                ),
                (io_req.schedule_id, io_req.schedule_version)
            );

            let reverted_core_ops: Vec<CoreOp> = io_req
                .ops
                .into_iter()
                .map(|op| try_io_persistence_op_into_core(op).unwrap())
                .collect();
            let original_core_ops: Vec<CoreOp> = core_req.ops().to_vec();

            for (original, reverted) in original_core_ops
                .into_iter()
                .zip(reverted_core_ops.into_iter())
            {
                assert_eq!(original, reverted);
            }
        }
    }

    fn gen_triplet() -> [CoreTriplet; 3] {
        let schedule = schedule_1path_2elem_set_2tasks_each_seg(base_time());
        let first_elem_id = schedule.train_paths[0].timeline_elements[0].id();
        let task_id_in_first_elem = schedule
            .tasks
            .iter()
            .find(|t| t.segment_id.unwrap() == first_elem_id)
            .unwrap()
            .id;
        let triplet_1 = triplet_after(schedule.clone(), |d| d.progress(base_time()));
        let triplet_2 = triplet_after(schedule.clone(), |d| {
            let _ = d.progress(base_time());
            d.complete_task(task_id_in_first_elem, base_time() + Duration::minutes(10))
        });
        let triplet_3 = triplet_after(schedule.clone(), |d| {
            let _ = d.progress(base_time());
            let _ = d.complete_task(task_id_in_first_elem, base_time() + Duration::minutes(10));
            d.progress(base_time() + Duration::minutes(15))
        });
        [triplet_1, triplet_2, triplet_3]
    }
    #[test]
    fn triplet_conversion_works() {
        let original_core_triplets = gen_triplet();

        let io_triplets: Vec<IoTriplet> = original_core_triplets
            .clone()
            .into_iter()
            .map(try_core_restore_triplet_into_io)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        let reverted_core_triplets: Vec<CoreTriplet> = io_triplets
            .into_iter()
            .map(|io| try_io_restore_triplet_into_core(io).unwrap())
            .collect();

        for (original, reverted) in original_core_triplets
            .into_iter()
            .zip(reverted_core_triplets.into_iter())
        {
            assert_eq!(original.actual, reverted.actual);
            assert_eq!(original.schedule, reverted.schedule);
            assert_eq!(original.snapshot, reverted.snapshot);
        }
    }
}
