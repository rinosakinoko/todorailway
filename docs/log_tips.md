# ログ設計のふりかえりと指針

実行中のスケジュールを一時的に閉じて再開すると、progress で `Persistence(None): Internal error` が発生する不具合があった。ログから原因を特定するのに時間がかかったので、その経緯をもとにログ設計の問題点と一般的な指針をまとめる。

## 結論：根本原因のメッセージが、型の定義のせいでログから落ちている

今回いちばん効いたのは、`IoError` がエラーチェーン（`source()` で原因をたどれる仕組み）をつないでいないこと。

```rust
// todorailway-io/src/error.rs
#[derive(Debug, Error)]
#[error("I/O error during {op}: {kind}")]
pub struct IoError {
    pub op: IoOp,
    pub kind: IoErrorKind,   // ← #[source] が付いていない
}
```

thiserror は、`source` という名前のフィールドか `#[source]` を付けたフィールドだけを原因として扱う。`kind` はどちらでもないので、`IoError::source()` は常に `None` を返す。`IoErrorKind::Internal` の中には rusqlite のエラー（おそらく `FOREIGN KEY constraint failed`）が入っているのに、`error_chain_strings` はそこまでたどれず、ログの最後が `"Internal error"` で終わっていた。

`"error_chain_json":["I/O error during Persistence(None): Internal error"]` が1要素しかないのはこのため。`kind` に `#[source]` を1行付ければ、チェーンは rusqlite のメッセージまで届くはず。

## このアプリのログ設計の問題点

### すでに良くできている点

- tracing で JSON の構造化ログを出し、`trace_id` と `command_id` を全コマンドに付けている
- エラーログを、フロントとの境界である cmd 層の `output_error_log` で1回だけ出している（下層で二重に出していない）
- `event = "request.failed"` のように、ログにイベント名を付けている

### 問題点（重要な順）

**1. エラーチェーンが途中で切れる（上の結論）**

- 根本原因のメッセージが、型の定義ミスひとつで静かに消える。
- コンパイラは警告を出さないので、テストで確かめない限り気付けない。

**2. `EngineError` の Display に source の中身も埋め込んでいる**

- `write!(f, "engine error during {}: {}", self.op, self.source)` となっている。
- 1を直すと、`error_message` と `error_chain_json` に同じ文が二重に出る。
- 一般的には「Display は自分の層の説明だけ書き、原因は `source()` で辿る」に統一する。

**3. `eprintln!` が8箇所あり、出力先がばらばら**

- `eprintln!` は標準エラー出力に出るだけで、tracing のログファイルには残らない。Windows の GUI アプリとして配布すれば、どこにも残らない。
- 書き方も統一されていない。`dispatch_session_init.rs` の `internal_error_with_source` には `eprintln!` があり、今回の `apply_dispatch_persistence_request.rs` にはない。
- 同じ名前のヘルパーがファイルごとにコピーされているのが原因。

**4. 何のデータで失敗したかが分からない**

- `IoErrorKind` の `details` が、実際にはほぼ常に `None`。
- `IoOp::Persistence` は対象（target）を持たないので、ログの表記が `Persistence(None)` になる。
- 1回のトランザクションの中で、メタデータの INSERT・シーケンス番号の取得・イベントの INSERT のどれで失敗したのかが分からない。
- `execution_id`、`schedule_id`、`event_sequence` がログに一切出ていない。もし出ていれば、「DB にある execution_id と違う ID で書こうとしている」ことにすぐ気付けた。

**5. 正常に動いたときの記録が薄い**

- 復元時のログは `status = "restored_session_started"` だけで、ID もイベント件数もない。
- 「復元した execution_id = X、イベント 12 件」「保存した execution_id = Y、操作 = UpsertEvents、イベント 1 件」が debug レベルで出ていれば、X と Y を見比べるだけで今回の原因が分かった。
- エラーログは「どこで壊れたか」しか教えてくれない。「なぜ壊れた状態になったか」を追うには、正常時の状態遷移の記録が必要。

**6. 異常なのにエラーにならない処理がある**

- 根本の異常が起きた瞬間（`INSERT OR IGNORE` が UNIQUE に当たって無視された時点）には、エラーもログも出ない。エラーが表に出たのは次の文で、本当の原因から一歩ずれていた。
- `execute` は変更した行数を返すので、これを確認して「0 行は想定外」として warn ログかエラーにすれば、本当の原因の地点で止められる。

**7. store 層にトレースの文脈がない**

- cmd 層から engine 層へは `Span` を渡しているが、store 層（DB を扱う actor）には `instrument` がほぼない。
- 1つのコマンドの中で store が何回呼ばれ、どれが失敗したのかが追えない。

**8. フロントのエラーはファイルに残らない（補足）**

- `useDatabaseItem` は `console.error` を使っているので、WebView の開発者ツールでしか見られない。
- 今回はバックエンドのログで足りたが、フロント起因の不具合では同じ問題が起きる。

## 一般論：ログをどう設計するか

**1. 答えたい質問から逆算する**

障害が起きたとき、ログだけで次の3つに答えられることを目標にする。

- 何をしようとしたか（コマンド、操作）
- どのデータに対してか（ID）
- なぜ失敗したか（根本原因のメッセージ）

今回は「何を」しか分からなかった。

**2. エラーは「下の層は文脈を付けて返し、ログは境界で1回だけ出す」**

- 下の層ではログを出さず、原因（source）を保ったまま文脈（ID や操作名）を足して上に返す。
- 境界（このアプリでは cmd 層）で、チェーン全体を1回だけ出力する。
- このアプリは方針自体はできているので、チェーンを切らないことと、文脈を足すことの2点を補えば十分。

**3. 根本原因のメッセージは絶対に捨てない**

- 外部ライブラリのエラー（rusqlite、serde など）の文言が、いちばん具体的な手掛かりになる。
- `map_err` で自前の型に包むときは、必ず source に入れる。
- 「どの層のエラーも、ログに出すと最下層のメッセージまで届く」ことをユニットテストで確かめると、今回のような型の定義ミスを防げる。

**4. 識別子は構造化フィールドで出す**

- `execution_id = %id` のようにフィールドとして出せば、JSON ログを検索・絞り込みできる。文章に埋め込むと検索しにくくなる。
- 出すのは ID・件数・操作の種類にとどめ、スケジュール名やメモなどユーザーが書いた中身は出さない方が安全。バグ報告でログを他人に渡す場面を想定しておく。

**5. ログレベルに役割を持たせる**

| レベル | 用途 | このアプリでの例 |
|---|---|---|
| error | ユーザーの操作が失敗した | `request.failed` |
| warn | 想定外だが処理は続けた | 更新行数が 0 件、古い形式のデータを読み込んだ |
| info | 重要な状態の変化（IDと一緒に） | セッションの開始・復元・終了、スケジュールのアーカイブ |
| debug | 調べるときに見たい中身 | 保存リクエストの ID・操作の種類・件数・シーケンス範囲 |

普段は info で動かし、調べるときだけ `RUST_LOG` で debug に上げる運用にすれば、ログの量と分かりやすさを両立できる。

**6. 1つの操作を最後まで追えるようにする**

- `trace_id` と `command_id` を最下層（store 層）まで渡し、ログの span（処理の区切り）の一覧に cmd → engine → store が並ぶようにする。

**7. 出力先は1つにまとめる**

- `println!` / `eprintln!` はやめて tracing に統一する。
- 層ごとに作られている同名のヘルパー（`internal_error_with_source` など）は共通化し、書き方のばらつきをなくす。

**8. ログより先に「静かな異常」をなくす**

- 期待と違う結果（更新行数 0、ID の不一致）は、その場で検出してエラーにする。
- ログを細かくするより、異常が起きた地点で止まる方が原因を特定しやすい。

## 今回のケースに当てはめた理想のログ

```json
{"level":"INFO","event":"dispatch.session.restored","execution_id":"aaa…","schedule_id":"s1","schedule_version":3,"event_count":12, "trace_id":"07d3…"}
{"level":"DEBUG","event":"store.persist.requested","op":"upsert_events","execution_id":"bbb…","event_count":1,"spans":[cmd, engine, store]}
{"level":"WARN","event":"store.persist.meta_ignored","execution_id":"bbb…","reason":"unique(schedule_id, schedule_version) conflict"}
{"level":"ERROR","event":"request.failed","error_op":"dispatch_command","error_kind":"io",
 "error_chain_json":["I/O error during Persistence(InsertEvent): Internal error","FOREIGN KEY constraint failed"],
 "execution_id":"bbb…"}
```

1行目と2行目の execution_id が違うことから、原因が復元処理にあると数分で分かるはず。

## おすすめの着手順

1. **`IoError` の `kind` に `#[source]` を付け、`EngineError` の Display から source を外す。** 変更が小さく、効果がいちばん大きい。チェーンが最下層まで届くかを確かめるテストも合わせて追加する。
2. **`eprintln!` を tracing に置き換え、`internal_error_with_source` を共通化する。**
3. **保存処理と復元処理に、ID と件数をフィールドとして持つ info / debug ログを足す。**
4. **`INSERT OR IGNORE` の結果の行数を確認し、`details` に ID を入れる。**
5. **store 層へ span を渡す。**
