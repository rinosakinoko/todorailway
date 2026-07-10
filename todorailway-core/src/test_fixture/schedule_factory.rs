use chrono::{DateTime, Utc};
use todorailway_types::TrainType;

use crate::{
    edit_session::{DraftSchedule, DraftTrainPathOrSpaceTime, ValidatedSchedule},
    models::Schedule,
};

pub(crate) fn set_up_schedule(
    base_time: DateTime<Utc>,
    path_num: usize,
    elem_num_for_each_path: usize,
    task_num_for_each_elem: usize,
) -> Schedule {
    let mut draft = DraftSchedule::new(base_time);
    draft.set_name("test".to_string());
    for i in 0..path_num {
        draft.push_train_path();
        {
            let DraftTrainPathOrSpaceTime::TrainPath(path) =
                draft.train_paths_mut().last().unwrap()
            else {
                panic!("Expected TrainPath");
            };
            path.set_name(format!("path_{i}"));
            path.set_train_type(TrainType::LimitedExpress);

            for j in 0..elem_num_for_each_path {
                path.push_timeline_element();
                {
                    let elem = path.timeline_elements_mut().last().unwrap();
                    elem.set_name(format!("elem_{i}_{j}"));
                }
            }
        }
    }

    let elem_ids = draft
        .train_paths()
        .filter_map(|p| match p {
            DraftTrainPathOrSpaceTime::TrainPath(path) => Some(path),
            DraftTrainPathOrSpaceTime::SpaceTime(_) => None,
        })
        .flat_map(|p| p.timeline_elements().map(|e| e.id()))
        .collect::<Vec<_>>();

    for elem_id in elem_ids {
        for k in 0..task_num_for_each_elem {
            draft.push_task();
            {
                let task = draft.tasks_mut().last().unwrap();
                task.set_title(format!("task_{elem_id}_{k}"));
                task.set_element_id(Some(elem_id));
            }
        }
    }
    ValidatedSchedule::from_draft(&draft).unwrap().into()
}
