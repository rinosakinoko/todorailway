//! todorailway-core
//!
//! 「Coreは巨大な『状態（State）』という名の塊を管理し、外部（TS）からの刺激に応じて、その塊を書き換える変換機である」
//!
//! JsonからRaw経由でValidatedを作成する純粋関数
//! TrainDispatcherを新規作成する純粋関数。返り値はTrainDispatcherのResult
//! TrainDispatcherの更新はインスタンスメソッドで。
//!
//!
//!
//!
//!

mod dispatch_session;
mod error;
pub mod models;
mod test_fixture;

pub use dispatch_session::info;
pub use dispatch_session::CoreDispatchSession;
pub use error::CoreError;
