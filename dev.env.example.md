# 環境変数

## `TODORAILWAY_SEED_MODE`

tauri版で、動作確認用の仮データを注入する方法を選択する

- `reset`: 一度データベースをすべて初期状態にリセットして注入
- `force`: すでに仮データ・実績データなどが存在していたとしても、強制的に新たな仮データを注入する

```bash
TODORAILWAY_SEED_MODE = "reset" | "force"
```

## `TODORAILWAY_SEED`

tauri版で、動作確認用の仮データの番号を指定する。現状1のみ

- `1`

## `RUST_LOG`

出力するログレベルを設定する

- `"info"` ➔ 全体（グローバル）のログレベルを INFO 以上にする。
- `"todo_railway_lib=trace"` ➔ 自分のクレート、あるいは特定のモジュール名 todorailway の中だけは、特別検問として TRACE まで全部通す。
- `"info,sqlx=warn,hyper=error"` ➔ 全体は info、sqlx は warn、hyper は error のみ。

## `VITE_TARGET_PLATFORM`

コンパイルするフロントのエントリーポイントを分岐させる。
現状、デフォルト値は`"tauri"`です。

- `tauri`: tauri版用
- `wasm`: wasm版用
