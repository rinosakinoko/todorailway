// Spec + Form = Command
// - ActionCommandSpec（UI提示。UIを構築するためのデータ）
// - ActionForm（ユーザー入力。Specごとに形が違う）
// - ActionCommand（実行）
//
// 真実はActionCommand

mod database;
mod dispatch;
mod edit;
mod operation;
pub use database::*;
pub use dispatch::*;
pub use edit::*;
pub use operation::*;
