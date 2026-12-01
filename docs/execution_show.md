# 実績確認

## テスト

- [ ] Enum由来のテーブル制約は、データが壊れてたらしっかり変換エラーになることをテストすべき。
  - [ ] ハッピーパスもテスト通しておくべき

## 目指すやつ

- 実績確認ページ追加
- 当日実績の確認
  - 実行時間が2日にまたがっている場合は、同じ実績を実行時間を見て2日分に分けて表示する
- 月実績のSummary表示
  - 月実績の詳細表示

## IO層が露出する関数

### 指定した日時範囲のschedule_execution全取得

関連するinstance_scheduleもjoinして取得

少しでもかすっていたら取得

- A,B = 検索のはじめ, 終わり
- S,E = executionの開始時刻, 終了時刻

- A <= E and S <= B であるものを取得する
- EがnullのものはS <= Bであるものを取得する(まだ終了していない)

#### テスト

- [ ] 指定範囲のexecutionが取得できる
  - [ ] 上記事項の境界テスト
  - [ ] 終了時刻がnullのexecutionも取得できる
- [ ] 関連するinstance_scheduleも取得できる
- [ ] 取得結果の順序は開始時刻の昇順である

### 指定したexecution_idを持つschedule_execution,関連instance_schedule,execution_eventの全取得
