# エラーとログの実装改善

## エラーの発生原因と文脈を混同するな

エラーの伝播させ方の注意点。やたらめったら#[from]を書きまくると、色んな要因を一つのバリアントに括りすぎてしまって、後から分析が地獄になる。

エラーの発生場所(または要因となった操作)とエラーの内容は別で扱うべき。

回復可能か否かは上流が決定すべきこと。下流はユースケースの事情など知らないので、回復可否の決定権を持つのは不適切。

Core/Ioはエラー型だけ。Engine以上はsource(エラー)とop(文脈)両方持たせるとかでどうかな？
回復可能かどうかの判断とかはEngineがsourceとopを見て判断。
source(Core/IoError)を何らかの構造体/enumなどに変換してopとともにアダプタ層へ伝播させる。

んで、CoreErrorに関しては、DispatchErrorとEditErrorと両方を露出さる。無理にCoreErrorに統一していたのが悪さをして今まで分岐がむずかったりしていた。
1クレート1エラー型っていう思い込みは捨てよう。

### 参考コード

```rust

use std::thread::sleep;
use std::time::Duration;

// 1. 下流（インフラ層など）の具体的な原因
#[derive(Debug, Clone)]
pub enum DbError {
    ConnectionTimeout, // ⏳ 回復可能（リトライすれば直るかも）
    TableNotFound,     // ❌ 回復不可能（コードやDB構造のバグなのでリトライしても無駄）
    UniqueViolation,   // ⚠️ 文脈によって回復可能（ユーザーに「別名にしてください」と言える）
}

// 2. 上位の業務文脈
#[derive(Debug, Clone, Copy)]
pub enum UserOp {
    Register,
    UploadAvatar,
}

// 3. 【合成型】文脈 ＋ 下流の原因
#[derive(Debug, thiserror::Error)]
#[error("Failed to {op:?}: {source:?}")]
pub struct UserServiceError {
    pub op: UserOp,
    pub source: DbError,
}

// --- 上流（呼び出し元）でのハンドリング ---

fn execute_user_op(err: UserServiceError) {
    // 💡 ここがポイント！
    // 「文脈」と「原因」の組み合わせを match することで、
    // どれが回復可能かを1箇所で完璧にコントロールできます。
    match (err.op, err.source) {
        // 例1: どの文脈であれ、コネクションタイムアウトは3回までリトライ可能（回復可能）
        (_, DbError::ConnectionTimeout) => {
            println!("🔄 一時的な接続エラーです。リトライします...");
            // retry_logic();
        }

        // 例2: 「登録時」の「ユニーク制約違反」は、ユーザーに入力を促せば回復可能
        (UserOp::Register, DbError::UniqueViolation) => {
            println!("👤 そのユーザー名は既に使われています。別の名前を入力してください。");
        }

        // 例3: テーブルが見つからないのは開発者のバグ（回復不可能）なのでシステムエラーへ
        (_, DbError::TableNotFound) => {
            println!("🚨 致命的なシステムエラーが発生しました。管理者へ連絡してください。");
            // panic_or_log();
        }

        // その他、個別に定義していないものは安全に一括で回復不可能として扱う
        _ => {
            println!("❌ 予期せぬエラーのため、処理を中断しました。");
        }
    }
}

```

## Coreの`ValidatedModelError`の`InvalidIdError`を外に分離したい。

- validated系構造体の検索系関数を利用するのはdispatch sessionのみ。
- edit sessionはvalidated系構造体は純粋にバリデーションにのみ用いるため検索系関数は用いない
- validated系構造体からはもっぱら`validation error`、検索系関数からは`invalid id error`を出す

## Backend側のエラーはすべて`BackendError`に集約する

### 現状と改善

- `EngineError` -> `ApiError`の直接変換を廃止
  - これを皮切りに、engineクレートのcontractsクレートへの依存を順次廃止。
    - ただし、MVP優先のため、依存廃止の優先順位は低い。まずはエラーの依存廃止。

### `EngineError`の改善

現状、直接`CoreError`と`IoError`を保持しているせいで、`BackendError`が`ApiError`への分類を行いにくい・Engine的には何がおかしかったのか(マクロ視点)がわかりにくいという問題がある。

`EngineError`にEngine視点のエラーを表す追加バリアントを実装。`CoreError`,`IoError`はそれらのバリアントの詳細原因としてぶら下げる形に変更。

- Engienでエラーが発生。
- どのようなエラーか？(エンジン視点) 👈️ これが追加バリアント
- 上記の原因はなにか？ 👈️ #fromや#sourceで保持するエラー(CoreErrorであったり、IoErrorであったり)

### `BackendError`実装イメージ

#### 1) kind enum

理想はこう。コード例は、現状実装できる状態。すぐに、以下の箇条書きへ変更すること。

- invalid_sequence（状態遷移の拒否）
- validation（入力・スケジュールの整合）
- not_found
- io / db
- broken_data（永続データ破損）
- internal（想定外）

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendErrorKind {
    EngineUnavailable,
    StoreUnavailable,
    SetupFailed,
    EngineCore,
    EngineIo,
    InvalidSequence,
    Unimplemented,
    Unexpected,
}



impl BackendErrorKind { // 変換を一箇所にまとめて表記ブレを防ぐ
    pub fn as_str(self) -> &'static str {
        match self {
            Self::EngineUnavailable => "engine_unavailable",
            Self::StoreUnavailable => "store_unavailable",
            Self::SetupFailed => "setup_failed",
            Self::EngineCore => "engine_core",
            Self::EngineIo => "engine_io",
            Self::InvalidSequence => "invalid_sequence",
            Self::Unimplemented => "unimplemented",
            Self::Unexpected => "unexpected",
        }
    }
}
```

#### 2) backenderror

```rust
impl BackendError {
    pub fn kind(&self) -> BackendErrorKind {
        match self {
            BackendError::StoreActorNotFound { .. } => BackendErrorKind::StoreUnavailable,
            BackendError::EngineActorNotFound { .. } => BackendErrorKind::EngineUnavailable,
            BackendError::Setup { .. } => BackendErrorKind::SetupFailed,
            BackendError::Engine(e) => match e {
                EngineError::Core(_) => BackendErrorKind::EngineCore,
                EngineError::Io(_) => BackendErrorKind::EngineIo,
                EngineError::InvalidSequence(_) => BackendErrorKind::InvalidSequence,
                EngineError::Unimplemented { .. } => BackendErrorKind::Unimplemented,
            },
        }
    }
}

```

### 集約したエラーをログに出力する際に用いる関数

```rust
use std::error::Error;

pub fn error_chain_strings(e: &(dyn Error)) -> Vec<String> {
    let mut out = vec![e.to_string()];
    let mut cur: Option<&(dyn Error )> = Some(e);

    while let Some(err) = cur {
        cur = err.source();
        if let Some(src) = cur {
            out.push(src.to_string());
        }
    }
    out
}
```

つかいかた👇️

```rust
tracing::error!(
    event = "request.failed",
    trace_id = %trace_id,
    command_id = %command_id,
    error_kind = %err.kind(),
    error_message = %err,
    error_chain = ?error_chain_strings(&err),
);

```

### `BackendError` -> `ApiError`の変換

- `ApiError`の生成(変換)は、`BackendError`を保持するクレートのみがその責務を負う。
- 変換する際に入れる・入れない内容は以下の通り
  - `message`: ユーザー向け
  - `details`: 開発者向け(ただし、本番で出すかは設定で切る👈️この切り方について未定だが早急に決めること⚠️)
  - `source`: `ApiError`に入れない。情報漏洩のリスク

`#[cfg_attr]`つかえるかも。

```rust
#[derive(Error, Debug, PartialEq)]
pub enum ApiError {
    #[cfg_attr(test, error("permission denied; user_id={0}, role={1}"))]
    #[cfg_attr(not(test), error("permission denied"))]
    PermissionDenied(UserId, UserRole),
}

```

## 各階層のエラー

- `#[source]`で下位のエラーを吸収する
  - sourceは `Box<dyn Error + Send + Sync>`にしておくことで、異なるIO形式のエラーもまとめられるようにしておく。
  - source内でrusqliteやその他のクレートのエラーを保持する関係上、`Serialize`のderiveは外しておくこと。
- `details`にねじ込むのではなく、`op`/`key`などで構造化する => `details: String`で誤魔化してるやつは、最低でも`source`で下位エラー参照できるようにする。

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IoError {
    #[error("Failed to access storage (op={op}, key={key})")]
    StoreAccess {
        op: &'static str,
        key: String,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },

    #[error("Unsupported storage format (found={found})")]
    UnsupportedStorageFormat {
        found: String,
    },

    #[error("Broken data detected (entity={entity}, key={key})")]
    BrokenDataDetected {
        entity: &'static str,
        key: String,
        details: String,
    },
}

```

## ログをノイズ化しないために

- INFOは「状態遷移」だけ、DEBUGに落とす

## 参考情報

### `#[from]`と`#[source]`の使い分けなど

#### ざっくり概要

|                      | `#[source]`                                                                                  | `#[from]`                                                                   |
| :------------------- | :------------------------------------------------------------------------------------------- | :-------------------------------------------------------------------------- |
| 本質的な役割         | フィールドを「下流の原因エラー」として指定する(構造の定義)                                   | `From`トレイトを自動実装して、`?`演算子を使えるようにする(処理の自動化)     |
| 自動生成されるコード | `std::error::Error::source()`の実装                                                          | `std::convert::From<下流エラー>`の実装+`source()`の実装                     |
| フィールド数の制約   | なし                                                                                         | あり(バリアントに1つ、または元エラー+sourceの合計2つまで)                   |
| 主な用途             | 依存関係を切り離したい(`Box<dyn Error>`を使いたい)場合や、追加情報のフィールドをつけたい場合 | 外部クレートや下位レイヤーのエラーをそのまま`?`で上層にバケツリレーしたい時 |

#### 共通点

- `std::error::Error::source()`メソッドを呼んだときに、その下流エラーへの参照を返す点

#### 相違点

- `#[source]`はただの目印：任意の下流エラーへの参照を保持できるということのみ実装。型変換は手動で行う必要あり。
- `#[from]`は強力なコードジェネレーター：`#[source]`の機能に加えて、型の自動変換まで実装してくれる。

#### 関係性

`#[from]`は`#[source]`の上位互換。`#[from]` = `#[source]` + `impl From<下流エラー>`

#### 使い分け

- 上流エラーのバリアント中にエラーフィールドが1つだけなら`#[from]`
- 追加情報を乗せるまたは`Box`で型を消すなら`#[source]`

### ついでに`#[error]`についても

独自エラーに`Display`を自動implしてくれるマクロ。

### 失敗モードとop？

```rust
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineOp {
SessionSetUp,
SaveEditSchedule, // 将来
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineErrorKind {
Validation,
InvalidSequence,
Unimplemented,
Io,
Unexpected,
}

#[derive(Debug, Error)] #[error("{kind:?} (op={op:?})")]
pub struct EngineError {
pub op: EngineOp,
pub kind: EngineErrorKind, #[source]
pub source: Box<dyn std::error::Error + Send + Sync>,
}

impl EngineError {
pub fn new(
op: EngineOp,
kind: EngineErrorKind,
source: impl std::error::Error + Send + Sync + 'static,
) -> Self {
Self { op, kind, source: Box::new(source) }
}
}
```
