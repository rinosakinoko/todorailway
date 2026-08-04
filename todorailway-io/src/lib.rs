//! todorailway-io
//! 永続化の抽象化を担う
//!
//! - 何を持つ？
//!   - trait Storage { save/load } などのインターフェース
//!   - 保存形式のDTO（Snapshot構造体）など
//! - 何を持たない？
//!   - 実装の詳細
//!   - ファイル実装、DB実装、HTTP実装
#[doc(hidden)]
pub use paste::paste as __paste;

mod error;
mod models;

mod store;
pub use error::{IntoIoError, IoError, IoErrorKind, IoOp, IoOpTarget};
pub use models::*;

pub use store::{DispatchSessionInitData, TodorailwayStore};

pub mod tentative;

pub mod test_materials;
