use chrono::TimeDelta;
use todorailway_contracts::{
    DraftTrainPathOrSpaceTimeView, EditCommand, EditSessionInfo, OperationCommand,
    ScheduleEditCommand, SessionInfo, TrainPathEditCommand,
};
use todorailway_engine::TodorailwayEngine;
use todorailway_types::{ScheduleId, TrainType};

use crate::common::base_time;

#[allow(dead_code)]
pub async fn gen_schedule_fixture_2path_1elem_tasks(engine: &mut TodorailwayEngine) -> ScheduleId {
    engine
        .apply_operation_command(OperationCommand::EditNewSchedule {
            name: "test".to_string(),
            start_time: base_time(TimeDelta::zero()),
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
    let schedule_id = view.schedule_key.0;

    engine
        .apply_edit_command(EditCommand::Finalize)
        .await
        .unwrap();

    ScheduleId::from_uuid(schedule_id)
}
