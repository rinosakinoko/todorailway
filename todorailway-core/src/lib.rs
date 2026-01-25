//! todorailway-core
//!
//! 「Coreは巨大な『状態（State）』という名の塊を管理し、外部（TS）からの刺激に応じて、その塊を書き換える変換機である」
//!
//!
//!
pub mod error;
pub mod logic;
pub mod models;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
