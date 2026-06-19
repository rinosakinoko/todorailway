use chrono::{DateTime, Utc};
use todorailway_core::test_fixture::raw::schedule_2path_each_1elem_set_2tasks_each_seg as raw_schedule_2path_each_1elem_set_2tasks_each_seg;
use todorailway_io::IoSchedule;

use crate::adapter::core_to_io::try_raw_schedule_into_io;

pub fn schedule_2path_each_1elem_set_2tasks_each_seg(base_time: DateTime<Utc>) -> IoSchedule {
    let raw = raw_schedule_2path_each_1elem_set_2tasks_each_seg(base_time);
    try_raw_schedule_into_io(raw).unwrap()
}
