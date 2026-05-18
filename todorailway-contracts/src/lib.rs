// appとフロントエンド(及びadopter層)の通信で使用するDTO

mod dispatch_command;
mod error;
mod info;

pub use dispatch_command::*;
pub use error::*;
pub use info::*;
