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
pub mod models;

// テスト用のfixture。公開NG。
// テスト時のみのコンパイルのため、allow(dead_code)で警告を消しています。
#[cfg(test)]
#[allow(dead_code)]
mod test_fixture;
