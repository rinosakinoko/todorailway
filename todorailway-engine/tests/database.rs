use chrono::TimeDelta;
use todorailway_contracts::{
    DraftTrainPathOrSpaceTimeView, EditCommand, EditSessionInfo, OperationCommand,
    ScheduleDatabaseCommand, ScheduleEditCommand, SessionInfo, TrainPathEditCommand,
};
mod common;
use todorailway_engine::{EngineError, EngineErrorKind, TodorailwayEngine};
use todorailway_types::TrainType;

#[tokio::test]
async fn load_schedule() {
    // given
    let mut engine = {
        let store = common::MockStoreInMemory::new();
        TodorailwayEngine::new(Box::new(store))
    };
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

    // when
    let loaded_schedule = engine.load_schedule(view.schedule_key.0).await.unwrap();

    // then
}
