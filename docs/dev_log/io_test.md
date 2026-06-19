# 層構造とテストの境界で積んだ話

## 前提

- クレートは`core`(ドメイン), `engine`(ユースケース,ioとcoreを扱う), io`, `platform`(プラットフォーム固有の実装。io具体実装もここで行う)の4層構造。
- 現在定義している関数は、ioクレートの関数で、プラットフォーム固有実装がioクレートの意図通りになっているかをチェックするためのテストヘルパー。platformクレートのテストコードから呼び出すことを想定している。つまり、givenはplatformクレートのテストコード内で行い、whenとthenはこの関数内で行うイメージ。

## 問題点

- ioクレートは他のクレートに依存しないようにしているため、coreやengineの型を直接使うことができない。
- whenで用いるsnapshot, actualは手動で生成するよりも、Engineを動かして生成した方が圧倒的に楽で実際のケースに近い上ミスも少ない。
- したがって、この関数の引数にsnapshot,actualを内包したrequest(👈️これらはioクレートで公開定義している型)を直接渡す方法を採用しようとしている。
- しかしその場合、**requestの内容がテストのために必要な条件(snapshotありかつactualありなど)を揃えているかが型レベルで検証不能**なので、platform側でテストコードを書く際にrequestの内容を間違える可能性がある。

## 解決策

Enumの特定の型にのみ変換できるマーカー型をテスト用に作成する

```rust
// io/src/lib.rs

/// テストヘルパー用：「Full request」であることを型で表現
pub struct FullPersistenceRequest {
    pub snapshot: DispatcherSnapshot,
    pub actual_data: Vec<TimelineElementActual>,
}

impl From<FullPersistenceRequest> for PersistenceRequest {
    fn from(full: FullPersistenceRequest) -> Self {
        PersistenceRequest::Full {
            snapshot: full.snapshot,
            actual_data: full.actual_data,
        }
    }
}

pub async fn test_load_dispatch_session_init_latest(
    store: &impl TodorailwayStore,
    request: FullPersistenceRequest,  // ← 型で「Full」を強制
) -> Result<DispatchSessionInitData, IoError> {
    // request の形式はコンパイル時に保証されてる

    apply_persistence_request(request.into()).await?;
    load_dispatch_session_init_latest(Utc::now()).await
}

```
