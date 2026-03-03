//! src-tauri,src-wasm,src-serverの全てで共通して使用するコードを配置するモジュール
//! srcからくるActionを元に、Coreを操作するための関数を提供する。
//! また、ioのトレイトの実行を抽象的に実装する。

pub mod app;
pub use app::TodorailwayApp;
pub mod error;
pub mod info;
pub mod mock_builder;
