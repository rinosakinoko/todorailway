# TodoRailway内部仕様

## 全体像

- ドメイン層
  - `todorailway-core`
- I/O抽象化層
  - `todorailway-io`
- ユースケース層
  - `todorailway-engine`
- プラットフォーム層
  - `src-tauri`
  - `src-wasm`
- UI層
  - `src`
- その他
  - `todorailway-contracts`
  - `todorailway-types`

## ドメイン層 (`todorailway-core`)

### 概要

- `CoreDispatchSession`
  - 運行モデル

- `CoreEditSession`
  - 運行データの編集モデル
