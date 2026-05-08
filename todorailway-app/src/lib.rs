//! src-tauri,src-wasm,src-serverの全てで共通して使用するコードを配置するモジュール
//! srcからくるActionを元に、Coreを操作するための関数を提供する。
//! また、ioのトレイトの実行を抽象的に実装する。
//! ドメインであるCoreを活用して、ユースケースを構築する。

pub(crate) mod app_actor;
pub(crate) mod error;
pub(crate) mod logic;

// ---------------
// 必要な構造体/関数のエクスポート
// ---------------

pub use app_actor::{
    actor::AppActor,
    setup::setup_actor,
    supporter::{AppActorHandle, AppMsg},
};
pub use logic::*;
