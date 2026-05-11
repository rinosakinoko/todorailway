use todorailway_core::models::raw::RawSchedule;

use crate::builders::{
    RawBufferElementBuilder, RawScheduleBuilder, RawSegmentElementBuilder, RawTrainPathBuilder,
};

pub fn schedule_1path_2elem_set() -> RawSchedule {
    let path = RawTrainPathBuilder::new()
        .push_segment_element_from_builder(RawSegmentElementBuilder::new())
        .push_buffer_element_from_builder(RawBufferElementBuilder::new())
        .push_segment_element_from_builder(RawSegmentElementBuilder::new())
        .push_buffer_element_from_builder(RawBufferElementBuilder::new());

    RawScheduleBuilder::new()
        .push_train_path_from_builder(path)
        .build()
}

pub fn schedule_2path_each_1elem_set() -> RawSchedule {
    let path_1 = RawTrainPathBuilder::new()
        .push_segment_element_from_builder(RawSegmentElementBuilder::new())
        .push_buffer_element_from_builder(RawBufferElementBuilder::new());

    let path_2 = RawTrainPathBuilder::new()
        .push_segment_element_from_builder(RawSegmentElementBuilder::new())
        .push_buffer_element_from_builder(RawBufferElementBuilder::new());

    RawScheduleBuilder::new()
        .push_train_path_from_builder(path_1)
        .push_train_path_from_builder(path_2)
        .build()
}
