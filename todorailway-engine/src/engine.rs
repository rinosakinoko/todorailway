use crate::engine::{session::Session, store::Store};

mod session;
mod store;
pub struct TodorailywayEngine {
    session: Option<Session>,
    store: Store,
}
