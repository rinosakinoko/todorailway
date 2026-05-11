#![cfg(test)]

use chrono::{Duration, Utc};
use todorailway_types::TrainType;

use crate::{models::raw::RawSchedule, test_fixture::builders::RawTimelineElementVecGenerator};

use super::builders::{
    RawBufferElementBuilder, RawScheduleBuilder, RawSegmentElementBuilder, RawTrainPathBuilder,
};

pub fn schedule_1path_2elem_set() -> RawSchedule {
    let path = RawTrainPathBuilder::new().timeline_elements(
        RawTimelineElementVecGenerator::new(Utc::now())
            .generate_element_vec_from_train_type(TrainType::LimitedExpress, 2)
            .finish(),
    );

    RawScheduleBuilder::new()
        .push_train_path_from_builder(path)
        .build()
}

pub fn schedule_2path_each_1elem_set() -> RawSchedule {
    let path_1 = RawTrainPathBuilder::new().timeline_elements(
        RawTimelineElementVecGenerator::new(Utc::now())
            .generate_element_vec_from_train_type(TrainType::LimitedExpress, 1)
            .finish(),
    );

    let path_2 = RawTrainPathBuilder::new().timeline_elements(
        RawTimelineElementVecGenerator::new(Utc::now() + Duration::hours(5))
            .generate_element_vec_from_train_type(TrainType::LimitedExpress, 1)
            .finish(),
    );

    RawScheduleBuilder::new()
        .push_train_path_from_builder(path_1)
        .push_train_path_from_builder(path_2)
        .build()
}
