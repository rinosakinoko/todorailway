# edit session 用 store 関数実装計画

## 必要な構造体

- `IoTemplateSchedule`
- `IoTemplateTrainPath`
- `EditPersistOp`

```rust
pub enum EditPersistOp {
    UpsertDraftSchedule(DraftScheduleMapping),
    UpsertDraftTemplateSchedule(DraftTemplateSchedulePersistMap),
    UpsertDraftTemplateTrainPath(DraftTemplateTrainPathMapping)

    SaveSchedule(ScheduleMapping),
    UpsertTemplateSchedule(TemplateSchedulePersistMap),
    UpsertTemplateTrainPath(TemplateTrainPathPersistMap),

    DeleteDraftSchedule(DraftScheduleId),
    DeleteDraftTemplateSchedule(DraftTemplateScheduleId),
    DeleteDraftTemplateTrainPath(DraftTemplateTrainPathId),

}

```

## 関数

### `archive_schedule`

versionを引数に取るのをやめて、idに一致するやつを全部archiveするように変更したほうが良い。

### `upsert`

- [ ] `id`一意制約を設ける。
- [x] 理想は「正規化して差分更新のみ」だが、MVPではJSONを毎回すべて丸ごと書き換えも許容
- [x] 同じidのものがすでにあればそれを上書き、なければ新しく保存する
- [x] 失敗するのはDB固有エラーのみ

### `save`

- [x] `domain`モデルに関しては`id`と`version`合わせて一意制約を設けること。
- [x] Upsert禁止。すでに同一`id`&`version`が存在するならばエラーを返す
- [x] 同一`id`の場合、既存の`version`よりも大きい`version`でなければエラー。
  - [x] また、`version`をインクリメントした場合、旧`version`はarchiveすること。
- [x] すべての`version`が`archive`済みであれば新たに保存することは禁止する
- [x] 既存の`save_instance_schedule`が仮にこの役割を担っているので、廃止してpersist_opに統合すること
- [x] 一意制約違反とDB固有エラーの場合にエラーを返す

### `delete`

- [x] `id`を元に指定されたdraftを削除する。
- [x] `id`に一致するdraftが無い場合とDB固有エラーの場合にエラーを返す

### load系

- [x] 返り値をシグネチャに明記したいので、読み込み対象ごとに関数を切り分ける
- [x] 返り値は`Result<T, IoError>`
- [x] 対応するものがなければNotFound

### `load_template_schedule`

### `load_template_train_path`

### `load_schedule`

archiveされていない最新バージョンをload

- [x] archive済みのものはloadしない => AlreadyArchivedでエラーにする
- [x] idが存在しない場合はエラー
- [x] 複数のversionが存在する場合は必ず最新バージョンをloadする

### `load_schedule_force`

- [x] archiveされているかにかかわらず、指定したバージョンを強制的にload
- [x] バージョン指定がなければ最新バージョンを読み込む

### `load_draft_schedule`

### `load_draft_template_schedule`

### `load_draft_template_train_path`
