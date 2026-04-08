//! src-tauri,src-wasm,src-serverの全てで共通して使用するコードを配置するモジュール
//! srcからくるActionを元に、Coreを操作するための関数を提供する。
//! また、ioのトレイトの実行を抽象的に実装する。
//! ドメインであるCoreを活用して、ユースケースを構築する。
pub(crate) mod actor;
pub(crate) mod app;
pub(crate) mod error;
pub mod logic;

// ---------------
// 必要な構造体のエクスポート
// ---------------

pub use actor::actor_supporter::{AppActorHandle, AppMsg};
