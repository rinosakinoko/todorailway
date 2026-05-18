// Spec + Form = Command
// - ActionCommandSpec（UI提示。UIを構築するためのデータ）
// - ActionForm（ユーザー入力。Specごとに形が違う）
// - ActionCommand（実行）
//
// 真実はActionCommand
mod command;
mod form;
mod spec;

pub use command::*;
pub use form::*;
pub use spec::*;
