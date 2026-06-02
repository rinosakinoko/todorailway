# エラーとログの実装改善

## 現状と改善概要

- **現状**
  - すべてのエラーの関係が木構造になっており、色んな要因を一つのバリアントに括りすぎてしまうことで分析が困難になっている。
- **改善**
  - エラーの発生場所またはその要因となる操作と、エラーの内容は別で扱う。
  - 回復可能か否かはユースケースにも依存するため、上流が決定すべきこと。下流はユースケースの事情を知らないため、回復可否の決定権を持つのは不適切。

## 全体像

- `CoreError`：原因
  - Core内部で発生するエラー原因を保持する。
- `IoError`：原因
  - Io処理で発生するエラー原因を保持する。
  - `#[source]`で、他のエラーを保持できるようにしておくこと。
- `BackendStoreError`：原因
  - Ioトレイトの具体実装で生じるエラー原因を保持する。
  - プラットフォーム依存。`IoError`の`#[source]`に保持されることを想定。
- `EngineError`：原因 + 操作
  - それぞれの操作中に、`CoreError`/`IoError`またはEngineクレート独自エラーが発生するのでそれを原因として保持。enumのバリアントに`#[source]`として保持する。
- `BackendError`：原因 + 操作
  - プラットフォーム特有のエラーと`EngineError`の薄いラッパー
  - `ApiError`へと直接変換できるのはこの型のみ
- `ApiError`：フロント通知用の粗い情報

## `CoreError`改造

- Coreの`ValidatedModelError`の`InvalidIdError`を外に分離
  - validated系構造体の検索系関数を利用するのはdispatch sessionのみ。
  - edit sessionはvalidated系構造体は純粋にバリデーションにのみ用いるため検索系関数は用いない
  - validated系構造体からはもっぱら`validation error`、検索系関数からは`invalid id error`を出す
- ~~`CoreError`という大枠を廃止して、`CoreDispatchError`と`CoreEditError`の両方を露出させる。~~
  - ~~`ValidationError`は上記それぞれ`Error`のバリアントに含め、単体では露出しない。~~
- `CoreError`の直下には、`DispatchError`、`EditError`、`InvariantViolated`のみ。
  - `ValidationError`は上記`DispatchError`または`EditError`のバリアントにそれぞれ含め、単体では露出しない。

## `EngineError`改造

- `EngineError` -> `ApiError`の直接変換を廃止
  - これを皮切りに、engineクレートのcontractsクレートへの依存を順次廃止。
    - ただし、MVP優先のため、依存廃止の優先順位は低い。まずはエラーの依存廃止。
- 現状、直接`CoreError`と`IoError`を保持しているせいで、`BackendError`が`ApiError`への分類を行いにくい・Engine的には何がおかしかったのか(マクロ視点)がわかりにくいという問題がある。
- `EngineError`にEngine視点のエラーを表す追加バリアントを実装。`CoreError`,`IoError`はそれらのバリアントの詳細原因としてぶら下げる形に変更。
- あとは、`fn kind_str()` / `op_str()` を用意してログ表記を固定

```rust
use thiserror::Error;

#[derive(Debug, Error)]
#[error("{kind:?} (op={op:?})")]
pub struct EngineError {
    pub op: EngineOp,
    pub kind: EngineErrorKind, #[source]
    pub source: Box<dyn std::error::Error + Send + Sync>,
}

impl EngineError {
pub fn new(
    pub op: EngineOp,
    pub kind: EngineErrorKind,
    pub source: impl std::error::Error + Send + Sync + 'static,
    ) -> Self {
        Self { op, kind, source: Box::new(source) }
        }
        }





// ログのラベルなのでこれは増えて大丈夫。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineOp {
    DispatchInit,
    DispatchCommand,
    EditInit,
    EditCommand,
    DispatchSaveActual,
    DispatchLoadLatest,
    // 必要に応じて増やす。粒度は細かくてOk.
}

impl EngineOp { // 変換を一箇所にまとめて表記ブレを防ぐ
    pub fn as_str(self) -> &'static str {
        match self {
           DispatchInit => "dispatch_init"
           // 以下略
        }
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineErrorKind {
Validation,
InvalidSequence,
InvariantViolated,
Unimplemented,
Io,
Unexpected,
}

impl EngineErrorKind { // 変換を一箇所にまとめて表記ブレを防ぐ
    pub fn as_str(self) -> &'static str {
        match self {
           Validation => "validation",
           // 以下略
        }
    }
}


```

拡張トレイトで変換メソッドを追加すると便利だよ。

```rust

pub trait MapErrIntoEngine<T> {
    fn map_err_into_engine(self, op: EngineOp) -> Result<T, EngineError>;
}

// kindはerrorから自動で分類するようにしておく。
impl<T> MapErrIntoEngine<T> for Result<T, CoreError> {
    fn map_err_into_engine(self, op: EngineOp) -> Result<T, EngineError> {
        self.map_err(|e|{
             let kind = match &e {
                CoreError::InvariantViolated(_) => EngineErrorKind::InvariantViolated,
                CoreError::DispatchError(_)     => EngineErrorKind::Unexpected, // 例：中でさらに分類してもOK
                CoreError::EditError(_)         => EngineErrorKind::Validation, // 例
            };
            EngineError::new(op,kind,e)
        })
    }
}

```

## `BackendError`イメージ

tauri版のものを例示。

```rust
pub enum BackendError {
    Setup(#[source] Box<dyn /**/>)
    EngineActorNotFound(#[source] Box<dyn /**/>)
    Engine(#[from] EngineError)
}
```

## `ApiError`イメージ

- `ApiError`の生成(変換)は、`BackendError`を保持するクレートのみがその責務を負う。
- 変換する際に入れる・入れない内容は以下の通り
  - `message`: ユーザー向け
  - `details`: 開発者向け(ただし、本番で出すかは設定で切る👈️この切り方について未定だが早急に決めること。`#[cfg_attr]`とかつかえるかも。)
  - `source`: `ApiError`に入れない。情報漏洩のリスク

```rust
pub enum ApiError {
    SetupFailed,
    Io,
    InvalidSequence,
    Validation,
    Internal,
    InvariantViolated, // これはバックの最上位まで持っていってからフロントに渡す前にクラッシュさせたほうがいいかも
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
