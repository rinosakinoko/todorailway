> SQLでの保存に際しての質問なのですが、親・各子要素でそれぞれテーブルを作ると、「親子関係にあるデータは異なるテーブルに配置されるが、互いに関係ないが同じ階層のデータは同じテーブルに配置される、」というのが直感的には不自然に感じるのですが、SQLの性質上これは普通であり特に問題ないのでしょうか？
> また、jsonとして記録すべきかしっかりスキーマを作成すべきかの境界線に関してもどう判断すればいいか教えてください。

はい、それは**SQLではごく普通の設計**です。直感的なツリー構造と、リレーショナルモデルの表現方法が異なるだけです。🚆

## 1. 親子が別テーブルになるのは普通です

例えば、次のようにします。

```text
schedules
  └── train_paths
        └── timeline_elements

tasks
```

テーブル間の関係は外部キーで表します。

```sql
CREATE TABLE train_paths (
    id              TEXT PRIMARY KEY,
    schedule_id     TEXT NOT NULL REFERENCES schedules(id),
    name            TEXT NOT NULL,
    display_order   INTEGER NOT NULL
);

CREATE TABLE timeline_elements (
    id              TEXT PRIMARY KEY,
    train_path_id   TEXT NOT NULL REFERENCES train_paths(id),
    name            TEXT NOT NULL,
    display_order   INTEGER NOT NULL
);
```

同じ階層の`TrainPath`を同じテーブルに入れるのは、**同じ種類のデータだから**です。  
親子関係は、テーブルの配置ではなく`FOREIGN KEY`で表現します。

```text
「同じテーブル」 = 同じ種類
「親子関係」     = 外部キー
「順序」         = display_order
```

これは不自然どころか、SQLの基本的な考え方です。

### アンチパターン

```text
schedule_001_train_path_001
schedule_001_train_path_002
```

のように、親ごとにテーブルを作る設計は避けてください。テーブル数が増え、検索・制約・マイグレーションが破綻します。

---

## 2. JSONとテーブルの境界

判断基準は、**そのデータをSQLで検索・結合・制約したいか**です。

### テーブルにするもの

- 他のデータから参照される
- IDで紐付ける
- 並び順を検索する
- 状態で絞り込む
- 整合性をDBに保証させたい
- 一部だけ更新したい
- 集計・検索したい

今回なら、基本的には次をテーブル化するのがおすすめです。

```text
schedules
train_paths
timeline_elements
tasks
executions
train_path_executions
timeline_element_executions
task_executions
```

特に`Execution`をJSON丸ごと保存すると、次の問題が起きます。

- 「未完了の実行だけ取得」が面倒
- 外部キー制約を使えない
- 部分更新が複雑
- 壊れたID参照をDBが検出できない
- SQLで集計しにくい

---

### JSONにするもの

- DBで中身を検索しない
- 構造が頻繁に変わる
- 外部参照されない
- 元データの退避・監査用
- 拡張属性やデバッグ情報
- 復元失敗時の元データ

例えば、復元失敗時の生データはJSONで保持してもよいです。

```sql
CREATE TABLE execution_restore_failures (
    execution_id TEXT PRIMARY KEY,
    reason       TEXT NOT NULL,
    raw_payload  TEXT NOT NULL,
    failed_at    TEXT NOT NULL
);
```

ただし、`raw_payload`は**正規の実行状態の代わりではなく、退避データ**です。

---

## 3. 今回のおすすめ

現実的には、完全な二択ではなく**ハイブリッド**がよいです。

```text
Definition:
  schedules
  train_paths
  timeline_elements
  tasks

Execution:
  executions
  train_path_executions
  timeline_element_executions
  task_executions

JSON:
  restore_failure.raw_payload
  将来拡張用metadata
```

つまり、

> **業務上重要で検索・検証するデータはテーブル化し、構造が不安定または退避目的のデータはJSON化する**

という境界です。

## 反対側の注意

すべてを正規化するのも正解ではありません。単に表示するだけの設定や、将来追加される任意メタデータまでテーブル化すると、テーブル設計が過剰に複雑になります。

逆に、すべてをJSONにすると、SQLを使っているのにDBの整合性機能を捨てることになります。今回のように**順序・ID・状態・親子関係が重要なデータは、JSONだけにしない**方が安全です。

---

> なるほど。ありがとうございます。 JSONにするとマイグレーションが大変な気もするのですが、JSONの構造を変えるとなった場合にどんな点に気をつけるべきですか？ また、JSONの構造変更に耐えうる設計とはどのような設計なのでしょうか

はい、その懸念は正しいです。**JSONは柔軟ですが、構造変更時の責任をアプリ側が負う**ため、無設計で使うと後から苦しくなります。

## まず押さえるべきこと

JSONを保存する場合、必ず次を持たせます。

```json
{
  "schemaVersion": 2,
  "payload": {
    "executionId": "exec-001",
    "status": "running"
  }
}
```

`schemaVersion`なしで保存を始めるのはアンチパターンです。後から「このJSONがどの形式か」を判定できなくなります。

Rustでは、保存用形式とドメインモデルを分けます。

```rust
#[derive(Serialize, Deserialize)]
struct StoredExecution {
    schema_version: u32,
    payload: serde_json::Value,
}
```

復元時は次の順序にします。

```text
JSON読み込み
→ schema_version確認
→ 古い形式から最新形式へMigration
→ 最新DTOへDeserialize
→ Definitionとの整合性検証
→ ドメインモデル生成
```

## 変更時に注意する点

### 1. 互換性を分類する

| 変更     | 例                      | 対応                   |
| -------- | ----------------------- | ---------------------- |
| 追加     | `note`を追加            | デフォルト値を設定     |
| 名前変更 | `status` → `state`      | 明示的なMigration      |
| 型変更   | 数値 → 文字列           | Migration必須          |
| 削除     | `buffer`を削除          | 旧データの扱いを決める |
| 意味変更 | `Completed`の意味を変更 | 版を分けるべき         |

特に危険なのは、**JSONとして読めるが意味が変わっている変更**です。これはDeserializeが成功するため、発見が遅れます。

### 2. Migrationは一方向にする

```text
v1 → v2 → v3
```

のように、古い形式を新しい形式へ変換します。

```rust
fn migrate(value: Value, version: u32) -> Result<Value, MigrationError> {
    match version {
        1 => migrate_v1_to_v2(value),
        2 => migrate_v2_to_v3(value),
        3 => Ok(value),
        _ => Err(MigrationError::UnsupportedVersion(version)),
    }
}
```

`v3 → v1`のような逆変換まで作ろうとすると、実装も検証も複雑になります。

### 3. 元データを上書きしない

Migration前にバックアップや元JSONを保持してください。

```text
元データ保存
→ Migration
→ 検証
→ 成功したら最新形式として保存
```

失敗した場合に、変換途中のデータだけが残る設計は危険です。

### 4. Migration成功と検証成功を分ける

JSONの形が最新でも、Definitionとの関係が壊れている場合があります。

```text
JSON構造として正しい
≠
Executionとして業務上正しい
```

そのため、以下は別処理にします。

```text
構文復元
→ スキーマMigration
→ 型変換
→ ドメイン検証
```

## 構造変更に耐えやすい設計

### 保存形式にEnvelopeを設ける

```json
{
  "schemaVersion": 3,
  "entityType": "scheduleExecution",
  "payload": {}
}
```

`entityType`もあると、誤ったJSONを読み込んだ際に検出しやすくなります。

### IDを安定させる

名前や配列位置ではなく、IDで参照します。

```json
{
  "timelineElementId": "element-001"
}
```

以下のような参照は壊れやすいです。

```json
{
  "trainPathIndex": 0,
  "elementIndex": 2
}
```

順序変更や要素追加で意味が変わるためです。

### DefinitionとExecutionを別々に版管理する

```text
definitionRevision
executionSchemaVersion
```

これは別物です。

- `definitionRevision`: どのスケジュール定義か
- `executionSchemaVersion`: Execution JSONの形式か

ここを一つの`version`にまとめるのはアンチパターンです。

### JSON全体を一度に変更しない

巨大なJSONにすべてを詰め込むのではなく、次のように分けます。

```text
SQLの列:
  execution_id
  schedule_key
  definition_revision
  status
  schema_version

JSON:
  任意メタデータ
  退避用の元データ
```

検索・制約・参照に必要な値をJSON内部だけに置くと、後で必ず困ります。

## 現実的なMigration方針

個人アプリなら、まずは**読み込み時Migration + 保存時に最新形式へ更新**が扱いやすいです。

```text
古いJSONを読む
→ 最新形式へ変換
→ 検証
→ 次回保存時に最新形式で保存
```

ただし、Migration失敗時は、

```text
旧JSONを保持
→ RestoreFailedとして隔離
→ 自動的に未着手へ初期化しない
```

としてください。

## アンチテーゼ

「JSONは変更に強いから、スキーマ管理は不要」という考えは誤りです。  
JSONは**追加に強い**だけで、削除・名称変更・意味変更には弱い形式です。

逆に、全JSONを毎回厳格なMigration対象にするのも過剰です。DBで検索・制約する重要データはテーブル化し、JSONは不安定な補助情報や退避データに限定する方が、Migration対象そのものを減らせます。

要点は次の通りです。

> **JSONに版を持たせる。Migrationを一方向にする。元データを保全する。構文検証と業務検証を分ける。重要な値はSQL列に出す。**

---

> ちなみにですが、JSONのマイグレーション対応ですが、すべてのJSONが一番上にschema_versionプロパティと、payloadプロパティをもつようにすべきでしょうか？

結論として、**永続化するJSONには原則としてEnvelopeを付ける**のがおすすめです。ただし、**すべてのJSONに必須ではありません**。

```json
{
  "schemaVersion": 1,
  "payload": {
    "executionId": "exec-001",
    "status": "running"
  }
}
```

## 付けるべきJSON

- DBやファイルに保存するJSON
- アプリ更新後も読み込むJSON
- バックアップ・退避するJSON
- マイグレーション対象になるJSON
- 複数種類のデータを扱う可能性があるJSON

特に今回の`ScheduleExecution`の保存データには付けるべきです。

## 必須ではないJSON

- 一時的なUI内部データ
- APIのレスポンス専用データ
- ログ出力
- テスト用の固定データ
- 保存期間がなく、同一処理内だけで使うJSON

これらまで機械的にEnvelope化すると、単なる冗長化です。

## `payload`は必須か

`schemaVersion`は重要ですが、`payload`は必須ではありません。

データが単純なら、次の形式でも十分です。

```json
{
  "schemaVersion": 1,
  "executionId": "exec-001",
  "status": "running"
}
```

ただし、将来メタ情報を追加したいならEnvelope形式が便利です。

```json
{
  "schemaVersion": 1,
  "entityType": "scheduleExecution",
  "payload": {}
}
```

`entityType`を加えると、異なるJSONを誤って復元する事故も検出しやすくなります。

## 注意点

`schemaVersion`は**Definitionの版とは別物**です。

```text
schemaVersion       = JSON構造の版
definitionRevision  = スケジュール定義の版
```

ここを混同するのは危険です。

また、`schemaVersion`を全アプリ共通の1個にするより、**データ型ごとに管理**する方が現実的です。

```text
ScheduleExecution: 3
ScheduleDefinition: 2
UserSettings: 5
```

## 推奨方針

今回なら、次のようにしてください。

```text
永続化JSON:
  schemaVersion + payload

SQLの通常カラム:
  検索・外部キー・状態・版情報

一時JSON:
  Envelope不要
```

つまり、

> **「すべてのJSON」ではなく、「将来の自分が読み直すJSON」にschemaVersionを付ける**

という判断が適切です。形式を統一しすぎるより、**保存境界を明確にすること**が重要です。

---

はい、**復元時は`event_sequence`順に最初からイベントを適用し、現在状態とProjectionを再構築する**イメージで正しいです。

ただし、次の方針は修正してください。

> 復元時は順序整合性が取れている前提で読む

これは危険です。**保存時に検証していても、DB破損・手動編集・将来のバグ・Migration不備は起こり得るため、復元時にも必ず検証**してください。

## 保存時

コマンド処理で、

```text
現在状態を検証
→ 適用可能なイベントを生成
→ トランザクション開始
→ event_sequence採番
→ イベント保存
→ 現在状態・Projection更新
→ commit
```

とします。

不正な遷移は、イベント保存前に拒否します。

```text
BufferStart
  └── SegmentRunningでなければエラー
TaskComplete
  └── 対象Taskが未完了でなければエラー
Resume
  └── Pausedでなければエラー
```

## 復元時

```text
イベントをsequence順に取得
→ sequenceの連続性を検証
→ 各イベントを状態へ適用
→ 遷移可能性を検証
→ 最終状態を生成
→ 保存済みProjectionと比較
→ 不一致ならイベントから再生成
```

検証対象は少なくとも次です。

- `event_sequence`に欠番・重複がない
- `execution_id`が一致している
- イベント対象IDがDefinitionに存在する
- イベントの順序が有効である
- イベント時刻が必要な範囲で矛盾しない
- `task_complete`が未完了Taskに対して行われている
- `resume`が`pause`後に行われている

## 整合性が取れなかった場合

**イベントを飛ばす、並べ替える、未着手に戻す、という自動修復は避けてください。**

```text
復元失敗
→ ExecutionをRestoreFailedとして隔離
→ 元のイベントを削除・変更せず保持
→ エラー理由と該当event_sequenceを記録
→ 読み取り専用で表示
→ ユーザーが新規Executionを開始するか選択
```

例えば専用テーブルを用意します。

```sql
CREATE TABLE execution_restore_failure (
    execution_id TEXT PRIMARY KEY,
    failed_at_unix_ms INTEGER NOT NULL,
    failed_event_sequence INTEGER,
    reason TEXT NOT NULL,
    details_json TEXT NOT NULL CHECK (json_valid(details_json))
);
```

## 重要な区別

### Projectionだけが壊れている

```text
eventは正常
Projectionが不一致
```

この場合は、**イベントからProjectionを再生成**できます。

### Event自体が壊れている

```text
イベント順序不正
イベント欠落
不正な状態遷移
```

この場合は、**正史を再構築できないため復元不能**です。

## アンチパターン ⚠️

```text
不正なイベントを無視して次へ進む
```

これは後続状態も壊す可能性があります。

```text
sequence 1: segment_start
sequence 2: 不正なtask_complete
sequence 3: timeline_element_complete
```

`sequence 2`だけ無視すると、実際には何が起きたか分からないまま、見かけ上正常な状態を作ってしまいます。

結論は、

> **保存時に不正遷移を防ぎ、復元時にも同じ不変条件を再検証する。失敗したらイベントを保全して隔離し、自動修復や自動初期化はしない。**

です。100イベント程度なら、毎回この検証を行っても性能上の問題はほぼありません。
