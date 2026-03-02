# フロントエンド計画

## 懸念事項

### フロントエンドが状態を保持する二重の真実問題

#### 解決策

> [!TIP] 基本的な考え方
> UIは “現在の状態から推測して操作を決める” のではなく
> “**状態表示（ViewState）を描画**して、**ユーザー入力をActionにして送る**”。

- ActionとAPIを分離させる
  - UI側が、Actionを依頼。
    - 状態を把握して、大丈夫ならAPIを呼ぶ
    - 無理そうならIvalidState
  -

- get_state() の戻りに
  - available_actions: ActionKind[]（ボタン候補）
  - primary_action: ActionKind を含める
- UIはそれを描画するだけ。どのActionが妥当かの判断はappが持つ。

#### ルール

1. get_state() を“真実の再取得”として使う（キャッシュで判断しない）
   成功/失敗どちらでも 最後に state を取り直すのが安全
2. in-flight ガード（多重実行防止）
   アクション中はボタンを無効化して、二重送信を防いでください。
   アンチパターン：連打で start が2回飛ぶ → 状態破壊 or エラー地獄。

3. get_state() は副作用ゼロ（読み取り専用）にする
   ここが一番大事です。
   get_state() が内部で探索して状態を書き換えるような実装はダメ。

4. 「actionの返り値として新stateを返す」

## 標準フロー(運行)

Coreとの通信で必要な部分だけを抜粋。遅延警告などはTypeScriptの専門。
一時保存のため、Rustに現在情報を握らせておく。

1. 【1】現在有効、または最も近い将来に有効なScheduleをセット(起動時に自動)
   1. 今すぐ始めるボタン->遅延の有無にかかわらず最初からスタート【2】へ
   2. scheduleの概要を一覧表示する機能
   3. 途中から始める機能も後で検討
2. 【2】scheduleの中の最初のPathをセット
   1. 遅延の有無にかかわらず最初からスタート(早発許容)【3】へ
   2. 早発させずに、時間になったらスタートする機能【3】へ
   3. Pathの概要をざっと表示する機能
   4. 途中から始める機能も後で検討
3. 【3】elementを開始する
   1. 遅延の有無にかかわらず最初からスタート(早発許容)【4】へ
4. 【4】完了したタスクにチェックを入れる
   1. elementに紐づいているタスクを完了させる
   2. elementに紐づいていないグローバルタスク機能検討
   3. 遅延発生時の臨時通過(スキップ)機能
5. 【5】elementを終了する
   1. 遅延させる場合は遅延させ、終了のタイミングはユーザーが決定【6】へ
   2. 早着ならば次のエレメントまでは臨時バッファーを挟む機能
   3. 遅延発生時の臨時通過(スキップ)機能(紐づいているタスクごと臨時通過)
6. 【6】次のelementへ
   1. 【3】を準用。【4】へ
7. 【7】【4】～【6】をelementがなくなるまで繰り返す【8】へ
8. 【8】最後のelement終了と同時にPathを外す
9. 【9】次のPathをセット　
   1. 【2】を準用。
10. 【10】【8】～【9】をPathがなくなるまで繰り返す【11】へ
11. 【11】本日のSchedule終了！お疲れ様でした。
    1. 発生した遅延と回復した時間、達成したタスクに応じて褒めてくれる機能

## メモ

- 作成したtaskをscheduleを参照して割り当てていくイメージ(編集ロジック実装時に詳しく)
  - やることリストをまず作成、次にどの時間帯にやるかを割り当て。って感じだね
- elementのスタート、フィニッシュはユーザーによる手動。
- 電源が落ちてもいいように、現在の運行状況を定期的にストレージに保存する機能も検討。
- 【1】では、現在時刻からscheduleをストレージから取得して、Jsonを経由してScheduleとしてセットする。

## 追加質問

運行中のProceedToNextなどはTauriは非同期、Wasmは同期となります。
その際はどのように共通化するべきでしょうか？
はたまたその部分は共通化しないでおくべきでしょうか？

---

## 📝 背景 / 目的

## 🧐 実装内容

### 全てに共通する特記事項など

#### 1. 種別の制約

以下は強制する。こうすることで計画を立てることも容易になる(種別、セッション数を入力するだけ)。

急行以上の種別では、バッファは矯正挿入。計画倒れを極限まで予防。

種別名と意味、実装は固定化しておく。将来的に有料プランで独自種別設定または種別ごとの設定をカスタムできるようにするのもあり。ただ、まずは制約の美学ということで。
90分の集中と10分のバッファの「快速特急」も将来的には検討してみる。
現状、`Other(String)`という種別で拡張性を持たせているが実装が複雑になるので一旦削除しておく。

| 種別     | 意味                                                                                                                                                         |
| :------- | :----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 特急     | 主にその日の最重要タスクなど。午前中に設定することを想定。75 分間の集中と 15 分のバッファ兼休憩                                                              |
| 快速急行 | 主にその日の重要タスクなど。午後イチや、場合によっては午前に設定することを想定。50 分間の集中と 10 分のバッファ兼休憩                                        |
| 急行     | 重要ではないが必要なタスク。締切まで余裕があるタスクや余裕があればやっておきたいタスクなど。25 分の集中と 5分のバッファ兼休憩(=標準的なポモドーロテクニック) |
| 準急     | 家事、掃除などルーティーンに近いが、それなりに労力を要するタスク。時間は独自設定。                                                                           |
| 普通     | 日々のルーティーンタスクなど。時間は独自設定。                                                                                                               |
| 臨時     | 運行中に起こったトラブルに対応するために割り込みで設定可能。 その際に、運行中のTrainPathは必要に応じて運休に。                                               |
|          |                                                                                                                                                              |

### src : 共通フロントエンド

#### 1. interfaceの共通化

```typescript
// フロント層で「どのバックエンドを使うか」を抽象化

interface TrainOperationBackend {
  operateTrain(params): Promise<Result>
  fetchState(): Promise<State>
  // ...
}

// Tauri 実装
class TauriBackend implements TrainOperationBackend {
  async operateTrain(params) {
    return await invoke('operate_train', params);
  }
}

// Web 実装
class WebBackend implements TrainOperationBackend {
  async operateTrain(params) {
    // サーバーからデータ取得 → WASM 呼び出し → 結果返す
    const data = await fetch('/api/train');
    return wasmModule.operateTrain(data, params);
  }
}

// フロントは「Backend」だけを知っている
class TrainOperationView {
  constructor(backend: TrainOperationBackend) {}

  async onStartElement() {
    const result = await this.backend.operateTrain(...);
  }
}

// ✅ メリット：フロント側は何も変わらない
//        各環境の最適化を自由に実装できる


//////////////////////////////
//////////////////////////////
//////////////////////////////


// ❌ よくある間違い
// 「同じコードを両方で使おう」として、
// フロント側に「Tauri/Web 判定」を仕込む

if (platform === 'tauri') {
  await invoke('...');
} else {
  wasmModule.operate(...);
}

// これは「共通化」ではなく「コピペ」です。
// 保守が地獄になります。

// ✅ 正しい方法
// Backend インターフェースで「完全に隠蔽」
const backend = isPlatform('tauri')
  ? new TauriBackend()
  : new WebBackend();

// 後はずっと backend を使う
// フロント側は「Backend」の存在すら気にしない

// Tauriかどうかは以下の実装で
const isTauri = !!(window as any).__TAURI_INTERNALS__;
// jsの`!`は、値を強制的に真偽を逆転したbool型に変換することを利用している
// objectを`!`で逆の真偽値に変換した後、もう一度`!`で本来の真偽値に戻しているのだ
```

##### 1.2. Promiseで非同期性の吸収

```typescript
// ✅ 正しい共通化パターン

// 1. Backend インターフェース：非同期統一
interface TrainOperationBackend {
  proceedNextElement(now: number): Promise<State>;
  // 全て Promise を返す
}

// 2. Tauri 実装：そのまま非同期
class TauriBackend implements TrainOperationBackend {
  async proceedNextElement(now: number): Promise<State> {
    return await invoke("proceed_next_element", { now });
  }
}

// 3. Web 実装：同期を非同期でラップ
class WebBackend implements TrainOperationBackend {
  async proceedNextElement(now: number): Promise<State> {
    // WASM の同期処理を「非同期の見た目」にラップ
    // （実際には同期だが、インターフェース統一のため）

    return new Promise((resolve, reject) => {
      try {
        const result = this.wasmModule.proceedNextElement(now);
        resolve(result);
      } catch (e) {
        reject(e);
      }
    });
  }
}

// 4. フロント側：全く同じコード
class TrainOperationView {
  async onProceedNext() {
    const newState = await this.backend.proceedNextElement(Date.now());
    this.updateUI(newState);
  }
}

// ✅ メリット：
// - フロント側は「非同期」で統一（async/await）
// - Tauri 版は「本当の非同期」
// - Web 版は「擬似非同期」だが、フロント側には見分けがつかない
// - パフォーマンス上の違いは「バックエンド層」内に隠蔽される
```

```typescript
// frontend/backends/web.ts

export class WebBackend implements TrainOperationBackend {
  private wasmModule: typeof WasmModule;

  async proceedNextElement(now: number): Promise<TrainDispatcherState> {
    return new Promise((resolve, reject) => {
      try {
        // ★ここが同期（WASM）
        const result = this.wasmModule.proceedNextElement(now);

        // ただし「非同期の見た目」で返す
        resolve(result);
      } catch (e) {
        reject(e);
      }
    });
  }
}
```

```tsx
// frontend/views/TrainOperationView.tsx

export const TrainOperationView = ({ backend }: Props) => {
  const handleProceedNext = async () => {
    try {
      // 🎯 どのバックエンドでも同じ書き方
      const newState = await backend.proceedNextElement(Date.now());
      setCurrentState(newState);
    } catch (e) {
      showError(e);
    }
  };

  return <button onClick={handleProceedNext}>次へ進む</button>;
};
```

```yaml
# あくまでも一例です
【フロント側で定義】
1. 初期化
   await backend.initializeSchedule(json)

2. Path 開始
   await backend.startFirstPath()

3. Element 開始
   await backend.startElement(elementId, now)

4. Task 完了
   await backend.completeTask(taskId)

5. Element 終了（遅延情報付き）
   await backend.finishElement(delayMinutes?)

6. 次へ
   await backend.proceedToNextElement(now)

【Backend 層で吸収】
Tauri版:
  - invoke() で Rust に丸投げ
  - Rust は Core 呼び出し + I/O 保存
  - 結果を JSON で返す

Web版:
  - サーバーからデータ取得（必要なら）
  - WASM の Core 呼び出し
  - ローカル状態更新
  - 結果を返す
```

```typescript
// どの関数が必要か、全て リストアップ

interface TrainOperationBackend {
  // 初期化系
  initializeSchedule(json: string): Promise<Result<void>>;

  // 運行系
  startFirstPath(): Promise<Result<void>>;
  startElement(elementId: UUID, now: Timestamp): Promise<Result<void>>;
  completeTask(taskId: UUID): Promise<Result<void>>;
  finishElement(delayMinutes?: number): Promise<Result<void>>;
  proceedToNextElement(now: Timestamp): Promise<Result<State>>;

  // 状態取得
  getCurrentState(): Promise<State>;

  // 永続化（Tauri のみ）
  save?(): Promise<Result<void>>;
  load?(): Promise<Result<void>>;
}
```

### src-tauri : tauriバックエンド

#### 1. バックエンド

```rust
// src-tauri/src/backend.rs みたいなファイルを作って

pub struct TauriBackend {
  dispatcher: TrainDispatcher,
  io: todorailway_io::Storage,
}

impl TauriBackend {
  pub async fn start_first_path(&mut self) -> Result<()> {
    // 1. Core を呼び出し
    todorailway_core::dispatcher::activate_first_train_path()?;

    // 2. ファイルに保存（todorailway-io 経由）
    self.io.save(&self.dispatcher)?;

    Ok(())
  }
}

// ✅ ここで「Tauri での効率化」が実現：
// - Core 計算 + 保存が 1 つの関数で済む
// - フロント側は await するだけ

```

👇️実装イメージ

```rust
// src-tauri/src/backend.rs

#[tauri::command]
pub async fn proceed_next_element(
  now: i64,
  state: tauri::State<'_, Mutex<Option<TrainDispatcher>>>,
) -> Result<TrainDispatcherStateJson, String> {
  // 1. Core を呼び出し（非同期ではなく同期）
  let mut lock = state.lock().map_err(|_| "Lock failed".to_string())?;
  let dispatcher = lock.as_mut().ok_or("Dispatcher not set")?;

  dispatcher
    .proceed_next_timeline_element(DateTime::from_timestamp_millis(now).unwrap())
    .map_err(|e| e.to_string())?;

  // 2. ファイルに保存
  todorailway_io::save_dispatcher(dispatcher)
    .map_err(|e| e.to_string())?;

  // 3. 状態を JSON で返す
  Ok(serialize_dispatcher_state(dispatcher))
}

```

### src-wasm : web版バックエンド

### src-server : web版バックエンド

### todorailway-core : 運行管理、計算、バリデーション

#### 1. core APIの完成

```rust
// 今ある dispatcher/validator の API を「完全化」する

// ★必須：以下の関数群が全て Result<T, CoreError> を返すこと

// 1. 初期化系
pub fn create_dispatcher_from_json(json: &str) -> Result<TrainDispatcher, CoreError>

// 2. 運行系
pub fn start_first_path(dispatcher: &mut TrainDispatcher) -> Result<(), CoreError>
pub fn proceed_next_element(dispatcher: &mut TrainDispatcher, now: DateTime<Utc>) -> Result<(), CoreError>

// 3. 状態取得系
pub fn get_dispatcher_state(dispatcher: &TrainDispatcher) -> TrainDispatcherState
pub fn serialize_to_json(dispatcher: &TrainDispatcher) -> String

// ★完了定義：
// - 全ての操作が「JSON → Core → JSON」で往復できる
// - WASM コンパイルが成功する
// - エラーが全て Serialize 可能（serde でシリアライズ化）
```

### todorailway-io : データ保存、読み取り

### todorailway-app :

## ✅ 完了定義 (DoD)

- [ ] Tauri 版と Web 版で同じインターフェースを実装できるか確認
- [ ] できなければCoreを微調整

```typescript
// フロント層で「Backend」の抽象化を定義
// イメージね
interface TrainOperationBackend {
  // 状態初期化
  initialize(scheduleJson: string): Promise<Result<void>>;

  // 運行操作
  startFirstPath(): Promise<Result<void>>;
  proceedNextElement(now: number): Promise<Result<void>>;

  // 状態取得
  getState(): Promise<TrainDispatcherState>;

  // 永続化（Tauri 版だけ実装）
  save?(): Promise<Result<void>>;
  load?(): Promise<Result<void>>;
}
```

- [ ]
- [ ]

## メモ

- src : 共通フロントエンド
- src-tauri : tauriバックエンド(use {todorailway-core, todorailway-io})
- src-wasm : web版バックエンド1(use todorailway-core)
- src-server : web版バックエンド2(use todorailway-io)
- todorailway-core : 運行管理、計算、バリデーション
- todorailway-io : データ保存、読み取り
- todorailway-app :

## 🔗 参考資料 / 関連Issue
