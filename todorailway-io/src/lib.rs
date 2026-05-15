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
mod io_trait;
mod models;

pub use error::IoError;
pub use io_trait::TodorailwayStore;
pub use models::{DbBuffer, DbSchedule, DbSegment, DbTask, DbTimelineElement, DbTrainPath};
