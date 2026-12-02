- アップデートメソッドを追加しよう！！validated
- activeと、supposed_to_be_activeを区別する dispatcher
  - 計画と実際を区別しようってこと
- 実際の運用方法を想像しながら、必要なメソッドや仕様を考えよう。dispatcher

## メモ

### 標準フロー

1. scheduleの中の最初のPathをセット`activate_first_train_path`
   1. 途中からなら、現在のPathか、任意の場所から`activate_path_from_now`,`activate_path_from_id`
2. 時間になったらelementを開始する`activate_first_timeline_element``activate_element`
   1. 遅延している場合は前のelementを待ち合わせる`delay_current_element`
3. 時間になったら次のエレメントへ`finish``activate`
   1. 遅延させる場合は遅延させ、終了のタイミングはユーザーが決定
4. 2. 3. を繰り返す`proceed_next_timeline_element`
5. すべてが終わったらPathを外す`count_timeline_element_on_standby``finish_current`
6. 次のPathをセット。時間になるまで待機する？？`proceed_next_path`
7. 2.~6.を繰り返す
8. すべてのPathを終えたら終了`count_path_on_standby`

### 仕様

- 運行中は編集不可。編集したいなら、一回運行を中断する必要がある。
- 予定よりも早く開始するには、それより前に計画されているpath,elementがすべて完了されている必要がある。

### 検討事項

- ActiveTrainStatusはステートパターン（State Pattern）に治すべきか？

```rust
  // ステートパターン実装例

  // 1. 状態を表す「空の構造体」を定義する
  pub struct Idle;
  pub struct Running;
  pub struct Finished;


// 2. Dispatcher に型引数を持たせる
pub struct TrainDispatcher<S> {
schedule: ValidatedSchedule,
status: S, // 状態そのものを型で持つ
}

// 3. 「Running」状態の時だけ使えるメソッドを定義
impl TrainDispatcher<Running> {
pub fn finish_element(&mut self, now: DateTime<Utc>) -> TrainDispatcher<Finished> {
// ここでは「Running」であることが型で保証されているので、
// パターンマッチ（match）は一切不要！
// 処理が終わったら「Finished」状態の Dispatcher を返して変身させる
}
}

```
