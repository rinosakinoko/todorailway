single-thread前提で共通Actorに寄せるのは、あなたの要件（busy中操作禁止・状態を1つに集約・Wasmも同じモデル）に最適です。Tauri側も「マルチスレッドで呼ばれ得る入口」さえ受け止められれば、内部はsingle-threadで全く問題ありません。

ここからの正解は：

- **Actorは `!Send` 前提**（= `spawn_local` で動くモデル）
- Tauri側はコマンドがどのスレッドから来ても、**Actor宛てにメッセージを投げるだけ**にする
- I/O（HTTP/保存）もActorをブロックしないように、**“I/O完了メッセージ”でActorに戻す**（ただしsingle-thread環境では `spawn_local` で十分）

以下、single-thread共通Actorの設計・コードを「最小で動く」形に落とします。

---

## 1) 共通Actor（single-thread版）のポイント

### 重要な割り切り

- `tokio::mpsc` / `oneshot` は `Send` を前提にしがちなので、共通化では使いにくい
- single-threadなら **`futures::channel::{mpsc, oneshot}`** を使うのが素直です（Wasmでも動く）

### 依存の抽象

- `SpawnerLocal`：`spawn_local` 相当
- `IoWorker`：`fetch_input(form) -> Future<Output = Result<ActionInput, ApiError>>`
- `Notifier`：OperationInfoをpush（Tauriはemit、Wasmはcallback）

---

## 2) 共通Actorコード（appクレート）

### 2.1 ports（環境依存を隠す）

```rust name=todorailway-app/src/actor/ports.rs
use std::{future::Future, pin::Pin};

use todorailway_contracts::{ActionForm, ApiError, OperationInfo};

use crate::action_input::ActionInput;

pub trait SpawnerLocal: Clone + 'static {
    fn spawn_local(&self, fut: Pin<Box<dyn Future<Output = ()> + 'static>>);
}

pub trait IoWorker: Clone + 'static {
    fn fetch_input(&self, form: ActionForm)
        -> Pin<Box<dyn Future<Output = Result<ActionInput, ApiError>> + 'static>>;
}

pub trait Notifier: Clone + 'static {
    fn notify(&self, info: OperationInfo);
}
```

### 2.2 Actor本体（busy中禁止・I/O分離・状態更新はActorのみ）

```rust name=todorailway-app/src/actor/mod.rs
use chrono::Utc;
use futures::channel::{mpsc, oneshot};
use futures::{SinkExt, StreamExt};
use uuid::Uuid;

use todorailway_contracts::{ActionExecutionStatus, ActionForm, ApiError, OperationInfo};

use crate::action_input::ActionInput;
use crate::TodorailwayApp;
use crate::actor::ports::{IoWorker, Notifier, SpawnerLocal};

pub enum AppMsg {
    GetOperationInfo {
        reply: oneshot::Sender<Result<OperationInfo, ApiError>>,
    },
    Action {
        form: ActionForm,
        reply: oneshot::Sender<Result<ActionExecutionStatus, ApiError>>,
    },
    IoJobFinished {
        job_id: Uuid,
        result: Result<ActionInput, ApiError>,
    },
}

#[derive(Clone)]
pub struct AppActorHandle {
    tx: mpsc::Sender<AppMsg>,
}

impl AppActorHandle {
    pub async fn get_operation_info(&mut self) -> Result<OperationInfo, ApiError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx.send(AppMsg::GetOperationInfo { reply: reply_tx }).await
            .map_err(|_| ApiError::Internal { message: "actor send failed".into(), details: None })?;
        reply_rx.await.map_err(|_| ApiError::Internal { message: "actor reply dropped".into(), details: None })?
    }

    pub async fn action(&mut self, form: ActionForm) -> Result<ActionExecutionStatus, ApiError> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx.send(AppMsg::Action { form, reply: reply_tx }).await
            .map_err(|_| ApiError::Internal { message: "actor send failed".into(), details: None })?;
        reply_rx.await.map_err(|_| ApiError::Internal { message: "actor reply dropped".into(), details: None })?
    }

    pub fn sender(&self) -> mpsc::Sender<AppMsg> {
        self.tx.clone()
    }
}

enum ActorStatus {
    Normal,
    Busy { job_id: Uuid },
}

pub struct AppActor<I: IoWorker, S: SpawnerLocal, N: Notifier> {
    app: TodorailwayApp,
    io: I,
    spawner: S,
    notifier: N,
    rx: mpsc::Receiver<AppMsg>,
    tx: mpsc::Sender<AppMsg>,
    status: ActorStatus,
}

impl<I: IoWorker, S: SpawnerLocal, N: Notifier> AppActor<I, S, N> {
    pub fn start(app: TodorailwayApp, io: I, spawner: S, notifier: N) -> AppActorHandle {
        let (tx, rx) = mpsc::channel::<AppMsg>(64);

        let actor = Self {
            app,
            io,
            spawner: spawner.clone(),
            notifier,
            rx,
            tx: tx.clone(),
            status: ActorStatus::Normal,
        };

        // actor run はローカルspawnで回す（single-thread）
        spawner.spawn_local(Box::pin(async move { actor.run().await }));

        AppActorHandle { tx }
    }

    fn is_busy(&self) -> bool {
        matches!(self.status, ActorStatus::Busy { .. })
    }

    fn emit_info(&self) {
        if let Ok(info) = self.app.get_current_operation_info() {
            self.notifier.notify(info);
        }
    }

    async fn run(mut self) {
        self.emit_info();

        while let Some(msg) = self.rx.next().await {
            match msg {
                AppMsg::GetOperationInfo { reply } => {
                    let res = self.app.get_current_operation_info();
                    if let Ok(ref info) = res {
                        self.notifier.notify(info.clone());
                    }
                    let _ = reply.send(res);
                }

                AppMsg::Action { form, reply } => {
                    if self.is_busy() {
                        let _ = reply.send(Err(ApiError::Busy {
                            message: "現在、別の操作を処理中です。".into(),
                            details: None,
                        }));
                        continue;
                    }

                    if self.app.needs_io(&form) {
                        // Busy開始
                        let job_id = Uuid::new_v4();
                        self.status = ActorStatus::Busy { job_id };
                        self.app.start_job(job_id, Utc::now());

                        self.emit_info();

                        // UIにはPending（busy中操作禁止ならこれでOK）
                        let _ = reply.send(Ok(ActionExecutionStatus::Pending { job_id }));

                        // I/Oをバックグラウンドへ（状態は触らない）
                        let io = self.io.clone();
                        let mut tx = self.tx.clone();
                        let form2 = form.clone();

                        let fut = async move {
                            let res = io.fetch_input(form2).await;
                            let _ = tx.send(AppMsg::IoJobFinished { job_id, result: res }).await;
                        };
                        self.spawner.spawn_local(Box::pin(fut));
                    } else {
                        // Fastも統一：入力を即生成→apply_input
                        let input: ActionInput = self.app.make_fast_input(form, Utc::now())?;
                        self.app.apply_input(input)?;
                        self.emit_info();

                        let _ = reply.send(Ok(ActionExecutionStatus::Ready));
                    }
                }

                AppMsg::IoJobFinished { job_id, result } => {
                    // job_id整合チェック
                    let current = match self.status {
                        ActorStatus::Busy { job_id: cur } => cur,
                        ActorStatus::Normal => continue,
                    };
                    if current != job_id {
                        continue;
                    }

                    match result {
                        Ok(input) => {
                            if let Err(e) = self.app.apply_input(input) {
                                self.app.set_last_error(e);
                            }
                        }
                        Err(e) => self.app.set_last_error(e),
                    }

                    self.app.finish_job(job_id, Utc::now());
                    self.status = ActorStatus::Normal;

                    self.emit_info();
                }
            }
        }
    }
}
```

### ここが「single-threadで共通化できる」理由

- `Send` を要求していない（`spawn_local` 前提）
- WasmでもTauriでも同じActorが回せる
- 並列に見えるI/Oも、実際は「別futureとして進む」だけでActorはブロックしない

---

## 3) Tauri側：SpawnerLocal/Notifier実装

### 3.1 Spawner（Tauriでもローカルspawnに寄せる）

Tauriはtokioだけど、Actorは単一タスクでOKなのでこれで十分。

```rust name=todorailway-tauri/src/ports.rs
use std::{future::Future, pin::Pin};

#[derive(Clone)]
pub struct TauriSpawnerLocal;

impl todorailway_app::actor::ports::SpawnerLocal for TauriSpawnerLocal {
    fn spawn_local(&self, fut: Pin<Box<dyn Future<Output = ()> + 'static>>) {
        // Tauriランタイム上で実行。single-thread前提でも問題ない。
        tauri::async_runtime::spawn(async move { fut.await });
    }
}
```

### 3.2 Notifier（emitでpush）

```rust name=todorailway-tauri/src/ports.rs
use tauri::AppHandle;
use todorailway_contracts::OperationInfo;

#[derive(Clone)]
pub struct TauriNotifier {
    app: AppHandle,
}
impl TauriNotifier {
    pub fn new(app: AppHandle) -> Self { Self { app } }
}

impl todorailway_app::actor::ports::Notifier for TauriNotifier {
    fn notify(&self, info: OperationInfo) {
        let _ = self.app.emit("operation_info_updated", info);
    }
}
```

---

## 4) Wasm側：SpawnerLocal/Notifier実装

```rust name=todorailway-wasm/src/ports.rs
use std::{future::Future, pin::Pin, rc::Rc};

use todorailway_contracts::OperationInfo;

#[derive(Clone)]
pub struct WasmSpawnerLocal;

impl todorailway_app::actor::ports::SpawnerLocal for WasmSpawnerLocal {
    fn spawn_local(&self, fut: Pin<Box<dyn Future<Output = ()> + 'static>>) {
        wasm_bindgen_futures::spawn_local(async move { fut.await });
    }
}

#[derive(Clone)]
pub struct CallbackNotifier {
    cb: Rc<dyn Fn(OperationInfo)>,
}
impl CallbackNotifier {
    pub fn new(cb: Rc<dyn Fn(OperationInfo)>) -> Self { Self { cb } }
}
impl todorailway_app::actor::ports::Notifier for CallbackNotifier {
    fn notify(&self, info: OperationInfo) {
        (self.cb)(info);
    }
}
```

---

## 5) 「Tauriのコマンドが複数スレッドから来る」問題は？

入口がmultiでも、**Actor宛てにメッセージ送るだけ**ならOKです。  
ただしここで一つ現実の注意：

- Tauriの `#[tauri::command] async fn` は複数タスクで同時に走る
- それぞれが `AppActorHandle` を共有するなら、Handleの `tx.send(...)` は同時に呼ばれる

この点は問題ありません（Senderはクローンして使う前提）。  
**共有ミュータブル状態はActorが持つ**ので、コマンド側にMutexは不要です。

---

## 6) あなたが一番悩んでいた点の最終回答

> I/O job終了時に実行する状態変化処理はどこかに待避？

**待避しません。**  
I/O jobは「材料（ActionInput）」を返すだけ。  
状態変化はActorが `apply_input(ActionInput)` を呼ぶだけ。

これで “後半処理” が自然に `&mut TodorailwayApp` で書けます。

---

## 次に必要な実装（1つだけ確認）

Wasm版の「スナップショット自動保存」は、UI操作とは独立に走らせたいとのことですが、  
**自動保存中も busy=true にしてUI操作禁止**にしますか？

- YES（おすすめ）：実装が簡単で整合性が強い
- NO：バックグラウンド保存とUI操作が並行になるので、状態の一貫性設計が必要（難易度上がる）

どちらでいきますか？

# 最小実装及び解説

了解。あなたが混乱しているのは当然です。いきなり「Wasm/Tauri共通」「single-thread」「Actor」「I/O並列」「emit」を全部同時に満たそうとしていて、学ぶ概念が一気に増えています。まずは**最小限の実装（MVP）**を切り出し、そこから必要な概念だけを順に足します。

以下の順で説明します：

1. 最小限実装すべきこと（TODOリスト）
2. 出てきた技術の超要点解説（spawn_local / Pin / futures::channel）
3. さっきの実装の意図（何を守るための形か）概説

---

## 1) 最小限実装すべきこと（MVP TODOリスト）

あなたの要件（busy中操作禁止・I/O完了後に状態更新・UIはevent push）を満たすための最小はこれだけです。

### MVP-0（仕様固定）

- [ ] busy中は**操作禁止**（UIもbackendも同じルール）
- [ ] I/Oは「材料を取るだけ」、状態更新はActorのみ

### MVP-1（データ構造）

- [ ] `OperationInfo` に `busy: bool` と `last_error: Option<ApiError>` を追加（進捗は後回しでOK）
- [ ] `ActionInput`（I/O結果＝材料）を作る（最低限、I/Oが必要なアクション分だけ）

### MVP-2（Actorの骨格：Tauriだけでまず動かす）

（共通化は後でOK。まずTauriで動くことが最優先）

- [ ] `AppActor` が `TodorailwayApp` を単独所有する（Mutexを捨てる）
- [ ] `AppMsg::Action` と `AppMsg::IoJobFinished` を持つ
- [ ] NeedsIoのとき：
  - busyにする → emit → spawnでI/O → 完了メッセージ送信
- [ ] IoJobFinishedのとき：
  - `apply_input` で状態更新 → busy解除 → emit

### MVP-3（UI通知）

- [ ] Tauriの `emit("operation_info_updated", OperationInfo)` を、状態変化のたびに必ず呼ぶ
- [ ] フロントは `listen("operation_info_updated")` で描画更新
- [ ] 初回だけ `get_operation_info` で同期（取り逃がし対策）

### MVP-4（Wasm対応＝最後）

- [ ] 上記Actorの構造を維持したまま、Wasm側の「spawn手段」「通知手段」だけ差し替える

> ここ重要：**最初から共通化しない**。Tauriで動作を固めてから抽象化する。  
> 先に抽象化すると、理解もデバッグも地獄になります（機能より抽象が先に立つ）。

---

## 2) 技術解説（超要点だけ）

### (A) `spawn_local` とは？

- `tokio::spawn` は基本「**別スレッドでも動けるタスク**（Send + 'static）」向き
- Wasmは基本「**ブラウザの1スレッド**」で動くので、`tokio::spawn` の前提と合わないことが多い
- そこで **同じスレッド上で非同期タスクを動かす**ために `spawn_local` を使う（Wasmでよく使う）

要するに：

- **Wasm = spawn_local が基本**
- **Tauri = spawnでも動くが、single-thread Actorに寄せたいなら spawn_local 的な使い方でも良い**

### (B) `Pin` とは？

初心者向けに言うと、いまはこれだけでOKです：

- `async fn` は内部的に「Future」という状態機械になります
- そのFutureは「動いている途中でメモリ上の場所が動くと困る」ものがある
- `Pin` は「**このFutureは動かさないで固定して扱う**」という約束

実務的には：

- traitで `spawn` の引数として Future を受け取りたいときに、`Pin<Box<dyn Future<...>>>` が出てきやすい
- でもあなたが最初に理解すべき本質は **Actorの設計**であって、Pinの詳細ではないです

### (C) `futures::channel` とは？

- `tokio::sync::mpsc/oneshot` はtokio向け（Send前提が強い）
- `futures::channel::{mpsc, oneshot}` は **より汎用でWasmでも使いやすい**（single-threadでも動かせる）

要するに：

- **共通化したい**なら `futures::channel` を使う選択が出てくる
- **最初はTauriだけ**なら tokio channelで十分

---

## 3) さっきの実装の意図（何を守るための形？）

あの実装は「難しくするため」ではなく、次の**3つの事故を確実に潰す**ための形です。

### 意図1：`TodorailwayApp` の可変状態を安全に守る

- コマンドは並列に呼ばれ得る
- でも状態更新は1本化したい  
  → Actorが `TodorailwayApp` を単独所有して直列化

### 意図2：I/OでActor全体が止まるのを防ぐ

- Actor内でHTTPやファイルI/Oを `await` すると、その間すべての操作が止まる
  → I/Oだけ別タスクへ投げ、完了をメッセージで戻す

### 意図3：I/O結果を状態更新に確実につなげる

- I/O完了時に「何を適用するか」をコールバックとして待避すると壊れやすい
  → 完了メッセージに「材料（ActionInput）」を載せ、Actorが `apply_input` で適用

---

## ここからのおすすめ学習・実装順（あなた向け最短ルート）

あなたは「まず動くもの」が欲しいはずです。なので：

1. **Tauri限定でActorを完成させる**（tokio::spawn + tokio::mpscでOK）
2. UI emit を繋いで「busy→完了」が見えるようにする
3. その後で Wasmを見ながら「spawnの差し替え」だけ抽象化する  
   （この時点で spawn_local/Pin/futures::channel を学ぶ意味が出ます）

---

## 次にやる作業を決めたいので確認（1つだけ）

今の段階では、まず **Tauri版だけ**でActor＋I/O＋emitを完成させる方針で進めて良いですか？（共通化は後回し）

YESなら、あなたの現在の `AppActor` コードをベースに、**tokio版の最小実装（Pinやfutures::channel無し）**で「InitFromNow（I/O→ActionInput→apply_input→emit）」が動く完成例をそのまま書き換え形で出します。

# Tauri最小実装

やることは正しいです。共通化は後でいい。まず **Tauriで「busy→I/O→状態更新→emit」**が動けば勝ちです🙂  
ここではあなたの現在の`tokio::mpsc`ベースのActorをそのまま使い、**余計な抽象（spawn_local/Pin/futures::channel）なし**で最小実装の完成形を示します。

以下の順で実装してください。

---

## 0) 最小ゴール（これだけ動けばOK）

- `ActionClass::NeedsIo` のとき：
  - Actorがbusyにする
  - `tokio::spawn`でI/O（fetch/save）を走らせる
  - 完了したら `IoJobFinished` がActorに届く
  - Actorが `apply_input` で状態更新してbusy解除
  - その都度 `OperationInfo` を `emit` する
- busy中は `Action` を全部 `ApiError::Busy` で弾く

---

## 1) OperationInfo：busyフラグだけ足す（まずはこれで良い）

進捗やjob詳細は後回し。まずbusyだけでUIは動きます。

```rust name=todorailway-contracts/src/operation_info.rs
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{ApiError, ActionCommandSpec};

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/operationInfo.ts")]
#[serde(rename_all = "camelCase")]
pub struct OperationInfo {
    pub busy: bool,
    pub updated_at: DateTime<Utc>,
    pub last_error: Option<ApiError>,
    pub available_actions: Vec<ActionCommandSpec>,

    // 既存フィールドがあればここに残す
}
```

---

## 2) App側：I/O結果＝材料 `ActionInput` と適用 `apply_input`

NeedsIoのI/Oは「材料（ActionInput）を作る」だけ。状態更新はActor内で `apply_input`。

```rust name=todorailway-app/src/action_input.rs
#[derive(Debug)]
pub enum ActionInput {
    // 例：InitFromNowで必要な材料
    InitFromNow { fetched_json: String },
    SnapshotSaved,
    // 他のI/O系も同様に追加
}
```

```rust name=todorailway-app/src/lib.rs
use todorailway_contracts::ApiError;

use crate::action_input::ActionInput;

pub struct TodorailwayApp {
    busy: bool,
    last_error: Option<ApiError>,
    // 状態...
}

impl TodorailwayApp {
    pub fn set_busy(&mut self, busy: bool) {
        self.busy = busy;
    }

    pub fn set_last_error(&mut self, e: ApiError) {
        self.last_error = Some(e);
    }

    pub fn apply_input(&mut self, input: ActionInput) -> Result<(), ApiError> {
        match input {
            ActionInput::InitFromNow { fetched_json } => {
                // fetched_jsonを使って初期化（ここが「後半処理」）
                let _ = fetched_json;
                Ok(())
            }
            ActionInput::SnapshotSaved => Ok(()),
        }
    }

    pub fn get_current_operation_info(&self) -> Result<todorailway_contracts::OperationInfo, ApiError> {
        // busyなら actions空（busy中操作禁止）
        let actions = if self.busy { vec![] } else { self.build_action_specs()? };

        Ok(todorailway_contracts::OperationInfo {
            busy: self.busy,
            updated_at: chrono::Utc::now(),
            last_error: self.last_error.clone(),
            available_actions: actions,
        })
    }

    fn build_action_specs(&self) -> Result<Vec<todorailway_contracts::ActionCommandSpec>, ApiError> {
        // 既存実装に合わせて
        Ok(vec![])
    }
}
```

> ここは「あなたの既存app実装」に合わせて最小だけ足すイメージです。

---

## 3) Tauri側：ActorにAppHandleを持たせてemitする（最小）

あなたのActorコードをベースに、**3点だけ追加**します。

- `AppActor` に `app_handle: tauri::AppHandle` を持たせる
- 状態変化のたびに `emit_operation_info()` を呼ぶ
- NeedsIoのI/Oタスクが返すのは `ActionInput`（材料）

### 3.1 Actorメッセージ型を少し変更（I/O結果をActionInputに）

```rust name=src-tauri/src/app_actor.rs
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

use todorailway_contracts::{ActionExecutionStatus, ActionForm, ApiError, OperationInfo};
use todorailway_app::action_input::ActionInput;

pub enum AppMsg {
    GetOperationInfo {
        reply_tx: oneshot::Sender<Result<OperationInfo, ApiError>>,
    },
    Action {
        form: ActionForm,
        reply_tx: oneshot::Sender<Result<ActionExecutionStatus, ApiError>>,
    },
    IoJobFinished {
        job_id: Uuid,
        result: Result<ActionInput, ApiError>,
    },
}
```

### 3.2 Actor本体（emitを追加、NeedsIoでspawn、完了でapply）

```rust name=src-tauri/src/app_actor.rs
use tauri::Manager;
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

use todorailway_app::{
    logic::action_handler::{classfy_action, ActionClass},
    TodorailwayApp,
};
use todorailway_app::action_input::ActionInput;
use todorailway_contracts::{ActionExecutionStatus, ActionForm, ApiError, OperationInfo};

#[derive(Clone)]
pub struct AppActorHandle {
    pub tx: mpsc::Sender<AppMsg>,
}

pub enum ActorStatus {
    Normal,
    Busy { current_job: Uuid },
}

pub struct AppActor {
    app: TodorailwayApp,
    rx: mpsc::Receiver<AppMsg>,
    tx: mpsc::Sender<AppMsg>,
    status: ActorStatus,
    app_handle: tauri::AppHandle,
}

impl AppActor {
    pub fn new(
        app: TodorailwayApp,
        rx: mpsc::Receiver<AppMsg>,
        tx: mpsc::Sender<AppMsg>,
        app_handle: tauri::AppHandle,
    ) -> Self {
        Self {
            app,
            rx,
            tx,
            status: ActorStatus::Normal,
            app_handle,
        }
    }

    fn is_busy(&self) -> bool {
        matches!(self.status, ActorStatus::Busy { .. })
    }

    fn emit_operation_info(&self) {
        if let Ok(info) = self.app.get_current_operation_info() {
            let _ = self.app_handle.emit("operation_info_updated", info);
        }
    }

    pub async fn run(mut self) {
        // 初回push（任意）
        self.emit_operation_info();

        while let Some(msg) = self.rx.recv().await {
            match msg {
                AppMsg::GetOperationInfo { reply_tx } => {
                    if self.is_busy() {
                        reply_busy_error(reply_tx);
                        continue;
                    }
                    let result = self.app.get_current_operation_info();
                    if let Ok(ref info) = result {
                        let _ = self.app_handle.emit("operation_info_updated", info.clone());
                    }
                    let _ = reply_tx.send(result);
                }

                AppMsg::Action { form, reply_tx } => {
                    if self.is_busy() {
                        reply_busy_error(reply_tx);
                        continue;
                    }

                    match classfy_action(&form) {
                        ActionClass::NeedsIo => {
                            let job_id = Uuid::new_v4();

                            // busy開始（appにも反映）
                            self.status = ActorStatus::Busy { current_job: job_id };
                            self.app.set_busy(true);
                            self.emit_operation_info();

                            let _ = reply_tx.send(Ok(ActionExecutionStatus::Pending { job_id }));

                            // I/Oは別タスクへ：材料(ActionInput)を作るだけ
                            let tx = self.tx.clone();
                            let form2 = form.clone();

                            tokio::spawn(async move {
                                // ここは最小例：実際はio_worker.fetch_input(form2).await
                                let result: Result<ActionInput, ApiError> = match form2 {
                                    ActionForm::InitFromNow { now: _ } => Ok(ActionInput::InitFromNow {
                                        fetched_json: "fetched...".to_string(),
                                    }),
                                    _ => Err(ApiError::InvalidState {
                                        message: "I/O未実装".to_string(),
                                        details: None,
                                    }),
                                };

                                let _ = tx.send(AppMsg::IoJobFinished { job_id, result }).await;
                            });
                        }

                        ActionClass::Fast => {
                            // Fastは（できれば）I/Oなし・軽い処理だけに限定する
                            let result = self
                                .app
                                .action(form.into_command())
                                .await
                                .map(|r| r.into_ready());

                            // 状態変化があったならemit
                            if result.is_ok() {
                                self.emit_operation_info();
                            }
                            let _ = reply_tx.send(result);
                        }
                    }
                }

                AppMsg::IoJobFinished { job_id, result } => {
                    // job_idが一致するか確認
                    let current = match self.status {
                        ActorStatus::Busy { current_job } => current_job,
                        ActorStatus::Normal => continue,
                    };
                    if current != job_id {
                        continue;
                    }

                    // I/O結果を状態に反映（後半処理）
                    match result {
                        Ok(input) => {
                            if let Err(e) = self.app.apply_input(input) {
                                self.app.set_last_error(e);
                            }
                        }
                        Err(e) => self.app.set_last_error(e),
                    }

                    // busy解除
                    self.status = ActorStatus::Normal;
                    self.app.set_busy(false);

                    // 完了をemit
                    self.emit_operation_info();
                }
            }
        }
    }
}

fn reply_busy_error<T>(reply: oneshot::Sender<Result<T, ApiError>>) {
    let _ = reply.send(Err(ApiError::Busy {
        message: "現在、別の操作を処理中です。しばらくしてから再度お試しください。".to_string(),
        details: None,
    }));
}
```

> ここではI/O部分をベタ書きしましたが、次のステップで `io_worker.fetch_input(form).await` に置き換えていきます。まず「流れが動く」が先です。

---

## 4) setup：Actor起動（Tauri側）

```rust name=src-tauri/src/main.rs
mod app_actor;

use tokio::sync::mpsc;
use app_actor::{AppActor, AppActorHandle};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let (tx, rx) = mpsc::channel(64);

            let handle = app.handle().clone();
            let tdr_app = todorailway_app::TodorailwayApp::new();

            tauri::async_runtime::spawn(async move {
                AppActor::new(tdr_app, rx, tx.clone(), handle).run().await;
            });

            app.manage(AppActorHandle { tx });

            Ok(())
        })
        // invoke_handlerでcommandを登録（省略）
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

---

## 5) フロント：event購読（最小）

```ts name=src/ui/operationInfo.ts
import { listen } from "@tauri-apps/api/event";

export async function listenOperationInfo(onUpdate: (info: any) => void) {
  return await listen("operation_info_updated", (event) => {
    onUpdate(event.payload);
  });
}
```

---

# 次のステップ（あなたがやるべき順）

1. 今のActorに `app_handle.emit` を入れて、「busy開始/終了」でUIが変化するのを確認
2. I/Oタスクの中身を **ベタ書き → io_worker.fetch_input(form)** に置換
3. `ActionInput` を必要なアクション分だけ増やす
4. `Fast` 側は最終的に `make_fast_input→apply_input` へ寄せる（統一すると楽）

---

## 確認（1つだけ）

いまのTauri側の `setup` と `#[tauri::command]`（Actorへsendしている部分）のコードは用意済みですか？  
もし貼ってくれれば、あなたの現状に合わせて「最小差分パッチ」で、**実際に動く形に統合したコード**をこちらで組み立てます。

# Actor改善案 3/23

```rust

// アンチパターン例も含むサンプル（無制限キュー）
// NOTE: 実運用では上限や置換/キャンセル戦略が必要

use std::collections::VecDeque;

impl AppActor {
    pub async fn run(mut self) {
        let mut pending_actions: VecDeque<(ActionForm, oneshot::Sender<Result<ActionExecutionStatus, ApiError>>)> = VecDeque::new();

        while let Some(msg) = self.rx.recv().await {
            match msg {
                AppMsg::GetOperationInfo { reply_tx } => {
                    // Busyでも返す（読み取りは許可）
                    let _ = reply_tx.send(self.app.get_current_operation_info());
                }
                AppMsg::Action { form, reply_tx } => {
                    // Busyならキューに積む
                    if self.is_busy() {
                        pending_actions.push_back((form, reply_tx)); // ←アンチパターン：無制限
                        continue;
                    }
                    self.start_action(form, reply_tx);
                }
                AppMsg::IoJobFinished { job_id, io_result } => {
                    self.finish_io(job_id, io_result);

                    // 次のアクションを1つだけ開始
                    if !self.is_busy() {
                        if let Some((form, reply_tx)) = pending_actions.pop_front() {
                            self.start_action(form, reply_tx);
                        }
                    }
                }
            }
        }
    }

    fn start_action(
        &mut self,
        form: ActionForm,
        reply_tx: oneshot::Sender<Result<ActionExecutionStatus, ApiError>>,
    ) {
        match classfy_action(&form) {
            ActionClass::NeedsIo => {
                let job_id = Uuid::new_v4();
                self.status = ActorStatus::Busy { current_job: job_id };
                let _ = reply_tx.send(Ok(ActionExecutionStatus::Pending { job_id }));
                self.process_io_job(job_id, &form);
            }
            ActionClass::Fast => {
                let result = self.app.fast_action(form.into_command()).map(|r| r.into_ready());
                let _ = reply_tx.send(result);
            }
        }
    }

    fn finish_io(&mut self, job_id: Uuid, io_result: Result<IoJobResult, ApiError>) {
        match self.status {
            ActorStatus::Busy { current_job } if current_job == job_id => {
                let final_result = io_result.and_then(|r| self.app.action_with_io_result(r));
                (self.comp_notif)(final_result);
                self.status = ActorStatus::Normal;
            }
            _ => {
                // ここは本当は設計を見直すべき警報
                eprintln!("Warning: unexpected IoJobFinished: {}", job_id);
            }
        }
    }
}
```
