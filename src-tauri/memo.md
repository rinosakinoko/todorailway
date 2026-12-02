# メモ

## アイコン生成

```bash
cargo tauri icon <path to icon>
```

[icon](https://v2.tauri.app/ja/develop/icons/)

Affinityで作ったSVGのファイルパスを引数に渡してあげればおk

## `tauri.conf.json`の上書き

`tauri dev --config src-tauri/tauri.dev.conf.json`で上書きできる

~~毎回打つのがめんどくさいから、package.jsonのscriptsに登録しておいたよ。~~
やっぱり、.cargo/config.tomlにしといた

## `プレビュー版ビルド用のカスタムコマンド`

`.cargo/config.toml`の中に記載しよう

```toml
[alias]

tauri-preview-build = ["tauri", "build", "--config", "src-tauri/tauri.preview.conf.json"]

tauri-dev = ["tauri", "dev", "--config", "src-tauri/tauri.dev.conf.json"]
```

## `、**Windows環境で、かつ package.json の中にコマンドを書く際の「クォーテーション（引用符）のバグ」**`

- windowsのコマンドプロンプト、powershellはシングルクォーテーションを文字列の囲みとして正しく認識できない。

だから、入れ子のクォーテーションを使いたいときは、`"`を`\"`としてエスケープして上げる必要がある。

```json
// 修正前
"build:tauri:preview": "cross-env VITE_TARGET_PLATFORM=tauri tsc && vite build && npm pkg set name='ToDoRailway Preview'",

// 修正後（Windowsでも動く正しい書き方）
"build:tauri:preview": "cross-env VITE_TARGET_PLATFORM=tauri tsc && vite build && npm pkg set name=\"ToDoRailway Preview\"",


```
