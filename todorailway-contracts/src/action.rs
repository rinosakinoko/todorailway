// Spec + Form = Command
// - ActionCommandSpec（UI提示。UIを構築するためのデータ）
// - ActionForm（ユーザー入力。Specごとに形が違う）
// - ActionCommand（実行）
//
// 真実はActionCommand
pub mod command;
pub mod form;
pub mod spec;

pub use command::*;
pub use form::*;
pub use spec::*;
