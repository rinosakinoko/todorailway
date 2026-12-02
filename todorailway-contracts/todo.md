# memo

## 役割分担

- app（ユースケース）：perform(action) の“意味”と状態遷移を決める（ドメイン判断）
- adapters（tauri/wasm/server）：perform(action) を“どこで実行するか”を決める（実行場所の判断）
- frontend（UI）：Actionを作って投げるだけ（状態所有しない）

Wasmは「必要に応じてserver通信」があるので、その分岐はwasm adapterが持つのが自然。

ただし：振り分けのルールは「Actionごと」ではなく「能力（Capability）ごと」にする。

### アンチパターン

Actionが増えるたびに、wasm側の switch(action.type) が肥大化する
→ “分岐の追加”が開発コストの本体になって死にます。

### ✅ 推奨

Actionをいくつかの“能力”に分類して、ルーティングはその単位で行う。
例：

- LocalOnly：完全にローカルで完結（運行、UI表示）
- NeedsServer：必ずサーバが必要（アカウント、同期、共有）
- PreferLocal：基本ローカル、条件でサーバ（バックアップ等）

## 実装の型（おすすめ）

1. contracts に「ActionKind（分類）」を持たせるのはアリ
   ただし、分類は固定にしすぎない。最初は adapter 側でマップしてもOK。

2. adapter に「Executor」を置く
   TauriExecutor：常に local（Rust app）を呼ぶ
   WasmExecutor：local（wasm側のロジック） or server fetch
   この時点で、UIは完全に同じコードで動きます。

## wasm + serverでの注意点

Wasmでserver通信が必要になるとき、守るべきルールはこれ：

- Actionの意味は同じ（どの環境でも結果が一致する）
- serverは“保存・同期・共有”に寄せる（運行の状態遷移はできるだけlocalで）
- k通信失敗時の扱い（オフライン）を ApiError のコードで吸収する
