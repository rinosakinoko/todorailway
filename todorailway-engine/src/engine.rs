use crate::engine::{session::Session, store::Store};

mod session;
mod store;
pub struct TodorailywayEngine {
    session: Option<Session>,
    store: Store,
}

pub trait Runtime {
    fn spawn<F>(&self, future: F)
    where
        F: Future<Output = ()> + Send + 'static;
}
