use chrono::TimeDelta;
use todorailway_contracts::{
    DraftTrainPathOrSpaceTimeView, EditCommand, EditSessionInfo, OperationCommand,
    ScheduleDatabaseCommand, ScheduleEditCommand, SessionInfo, TrainPathEditCommand,
};
mod common;
use todorailway_engine::{EngineError, EngineErrorKind, TodorailwayEngine};
use todorailway_types::TrainType;

#[tokio::test]
async fn save_validated_schedule() {
    // given
    let mut engine = {
        let store = common::MockStoreInMemory::new();
        TodorailwayEngine::new(Box::new(store))
    };

    // before assert
    let schedules = engine
        .apply_schedule_database_command(ScheduleDatabaseCommand::FetchAllAvailable)
        .await
        .unwrap()
        .schedules;

    assert!(
        schedules.is_empty(),
        "Expected no schedules in the database before saving"
    );

    // when
    engine
        .apply_operation_command(OperationCommand::EditNewSchedule {
            name: "test".to_string(),
            start_time: common::base_time(TimeDelta::zero()),
        })
        .await
        .unwrap();

    type C = ScheduleEditCommand;
    {
        let commands = [
            C::PushTrainPath {
                name: "path_1".to_string(),
                train_type: TrainType::Local,
            },
            C::PushTrainPath {
                name: "path_2".to_string(),
                train_type: TrainType::Local,
            },
        ];

        for command in commands {
            engine
                .apply_edit_command(EditCommand::Schedule(command))
                .await
                .unwrap();
        }
    }
    {
        let SessionInfo::Edit {
            details: EditSessionInfo::Schedule { view, .. },
        } = engine.get_operation_info().unwrap().session_info
        else {
            panic!("Expected edit session info")
        };

        let path_ids = view.train_paths.iter().map(|p| {
            let DraftTrainPathOrSpaceTimeView::TrainPath { view: v } = p else {
                panic!("Expected train path view")
            };
            v.train_path_id
        });

        let commands = path_ids.map(|path_id| C::EditTrainPath {
            id: path_id,
            command: TrainPathEditCommand::PushTimelineElement {
                name: format!("elem1_in_{}", path_id),
                segment_duration_sec: TimeDelta::minutes(25).into(),
                buffer_duration_sec: TimeDelta::minutes(5).into(),
            },
        });

        for command in commands {
            engine
                .apply_edit_command(EditCommand::Schedule(command))
                .await
                .unwrap();
        }
    }

    let SessionInfo::Edit {
        details: EditSessionInfo::Schedule { view, .. },
    } = engine.get_operation_info().unwrap().session_info
    else {
        panic!("Expected edit session info")
    };

    engine
        .apply_edit_command(EditCommand::Finalize)
        .await
        .unwrap();

    // then
    let schedules = engine
        .apply_schedule_database_command(ScheduleDatabaseCommand::FetchAllAvailable)
        .await
        .unwrap()
        .schedules;

    assert!(
        schedules
            .iter()
            .any(|s| s.schedule_id == view.schedule_key.0),
        "Expected schedule with id {:?} to be saved in the database",
        view.schedule_key.0
    );
}

#[tokio::test]
async fn database_not_changed_after_validating_failed() {
    // given
    let mut engine = {
        let store = common::MockStoreInMemory::new();
        TodorailwayEngine::new(Box::new(store))
    };

    // before assert
    let schedules = engine
        .apply_schedule_database_command(ScheduleDatabaseCommand::FetchAllAvailable)
        .await
        .unwrap()
        .schedules;

    assert!(
        schedules.is_empty(),
        "Expected no schedules in the database before saving"
    );

    // when
    engine
        .apply_operation_command(OperationCommand::EditNewSchedule {
            name: "test".to_string(),
            start_time: common::base_time(TimeDelta::zero()),
        })
        .await
        .unwrap();

    let result = engine.apply_edit_command(EditCommand::Finalize).await;

    // then
    match result {
        Err(EngineError { kind, .. }) => {
            assert!(
                matches!(kind, EngineErrorKind::Validation),
                "Expected validation error kind"
            );
        }
        _ => panic!("Expected an error when finalizing an invalid schedule"),
    }

    let schedules = engine
        .apply_schedule_database_command(ScheduleDatabaseCommand::FetchAllAvailable)
        .await
        .unwrap()
        .schedules;

    assert!(
        schedules.is_empty(),
        "Expected no schedules in the database after failed validation"
    );
}
