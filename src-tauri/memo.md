# メモ

## アイコン生成

```bash
cargo tauri icon <path to icon>
```

[icon](https://v2.tauri.app/ja/develop/icons/)

Affinityで作ったSVGのファイルパスを引数に渡してあげればおk

## `tauri.conf.json`の上書き

`tauri dev --config src-tauri/tauri.dev.conf.json`で上書きできる

毎回打つのがめんどくさいから、package.jsonのscriptsに登録しておいたよ。
