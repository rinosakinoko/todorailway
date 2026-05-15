use todorailway_io::TodorailwayStore;

use crate::{
    engine::{session::Session, store::Store},
    error::EngineError,
};

mod session;
mod store;
pub struct TodorailwayEngine {
    session: Option<Session>,
    store: Store,
}

impl TodorailwayEngine {
    pub fn new(io: Box<dyn TodorailwayStore>) -> Self {
        Self {
            session: None,
            store: Store::new(io),
        }
    }

    // pub fn start_dispatch_session_test(
    //     &mut self,
    //     runtime: impl Runtime,
    // ) -> Result<(), EngineError> {
    //     let session = Session::new_dispatch(schedule, runtime)?;
    //     self.session = Some(session);
    //     Ok(())
    // }
}

pub trait Runtime {
    fn spawn(&self, future: impl Future<Output = ()> + Send + 'static);
}
