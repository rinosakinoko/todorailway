use chrono::{DateTime, Utc};

use crate::models::validated::{ValidatedSchedule, ValidatedTimelineElement, ValidatedTrainPath};

#[derive(Debug, Clone)]
pub struct RunningSchedule {
    pub schedule: ValidatedSchedule,
}

impl RunningSchedule {
    pub fn from(schedule: &ValidatedSchedule) -> Self {
        Self {
            schedule: schedule.clone(),
        }
    }

    pub fn find_active_train_path(&self, now: DateTime<Utc>) -> Option<&ValidatedTrainPath> {
        let paths = self.schedule.train_paths();

        let active_path = paths.iter().find(|path| {
            let (start, end) = path.planned_time_range().start_and_end();
            start <= now && now < end
        });

        active_path
    }

    pub fn find_active_timeline_element(
        &self,
        now: DateTime<Utc>,
    ) -> Option<&ValidatedTimelineElement> {
        let active_path = self.find_active_train_path(now);

        let active_element = active_path.and_then(|path| {
            path.timeline_elements().iter().find(|element| {
                let (start, end) = element.planned_time_range().start_and_end();
                start <= now && now < end
            })
        });
        active_element
    }
}
