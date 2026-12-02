mod gen_schedule_fixture;
mod mock_store;
// 学習メモ：tests/common.rsを配置すると、tests直下なのでテストクレートと認識されてしまう。
// だから、tests/common/mod.rsにしてtests直下にはディレクトリのみの状態にするというのが正攻法なのだ。

use chrono::{TimeDelta, TimeZone, Utc};
#[allow(unused_imports)]
pub use gen_schedule_fixture::*;
pub use mock_store::*;
use todorailway_contracts::SerializableUtc;

pub fn base_time(delta: TimeDelta) -> SerializableUtc {
    (Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap() + delta).into()
}
