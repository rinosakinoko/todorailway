use crate::{dispatch_session::DispatchSession, models::ScheduleMapping};

fn setup_session(schedule: ScheduleMapping) -> DispatchSession {
    match DispatchSession::new(schedule) {
        Ok(s) => s,
        Err(e) => {
            panic!("failed to setup session: {:?}", e);
        }
    }
}
