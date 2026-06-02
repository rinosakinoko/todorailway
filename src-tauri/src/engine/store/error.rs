use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum BackendStoreError {
    #[error("Store is unavailable. Store might be corrupted.")]
    StoreUnavailable(#[source] Box<dyn std::error::Error + Send + Sync + 'static>),
}
