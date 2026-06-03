// 検討メモ

// 1. 時間の扱いイムゾーン情報を持ち、UI上では現地時間で表示する
// 1つのValidatedScheduleの最大時間は24時間

// 2. 型
// Raw系はJSONからそのま
// すべてDateTime<Utc>で扱う
// Raw系はJSONデータそのままの型
// Validated系は検証済み確定版としての型
// Editing系は編集中の型
// Running系は運行中の型
// 型変換の際は、必ずValidatedを介して行う。つまり、parse系関数は必ず、引数か戻り値どちらかにValidated系が含まれる。

// Running: ValidatedSchedule を .clone() して内部に保持。実績（Actual）は、そのコピーの中の TimeManager を直接書き換える。

// Editing: ValidatedSchedule を元に、フィールドがすべて Option や String になっている「編集用バッファ（EditingSchedule）」を作り、保存ボタンを押した時に再び validate_schedule_from_raw のような検問所を通す。

// 以下のような特徴を使い分けようぜって感じ
// 項目,内包 (Ownership / Clone),読み取り (Reference / Arc)
// 整合性,計画を「今この瞬間のコピー」として固定できる。,常に最新の「マスター計画」を参照できる。
// 柔軟性,Running中に計画自体を自由に書き換えられる。,計画を書き換えるには複雑な差分管理が必要。
// コスト,メモリ使用量が2倍になる。,メモリ効率は最高だが、ライフタイム管理が大変。
// 安全性,実行中のミスが元の計画を汚染しない。,誤って共有データを変えるリスク（Arcなら防げる）。

mod error;
mod schedule;
mod task;
mod time;
mod timeline_element;
mod train_path;

pub use error::{InvalidIdError, ValidationError};
pub use schedule::*;
pub use task::*;
pub use time::*;
pub use timeline_element::*;
pub use train_path::*;

#[cfg(test)]
mod test {}
