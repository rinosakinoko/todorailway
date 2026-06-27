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

mod error;

pub use error::CoreError;
pub mod dispatch_session;
pub mod edit_session;
pub mod models;

// テスト用のfixture。公開可能だがテスト時のみのコンパイルである点に注意。
// テスト時のみのコンパイルのため、allow(dead_code)で警告を消しています。

#[allow(dead_code)]
#[cfg(feature = "test_fixture")]
pub mod test_fixture;
