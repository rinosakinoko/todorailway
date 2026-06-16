//! todorailway-io
//! 永続化の抽象化を担う
//!
//! - 何を持つ？
//!   - trait Storage { save/load } などのインターフェース
//!   - 保存形式のDTO（Snapshot構造体）など
//! - 何を持たない？
//!   - 実装の詳細
//!   - ファイル実装、DB実装、HTTP実装

mod error;
mod models;
mod store;

pub use error::IoError;
pub use models::*;
pub use store::{DispatchSessionInitData, TodorailwayStore, TodorailwayStoreTestExtention};

#[cfg(feature = "tentative_store")]
pub mod tentative;

#[cfg(feature = "test_materials")]
pub mod test_materials;
