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

### `apply_edit_persistence_request`

#### upsert系

- [ ] `id`一意制約を設ける。
- [ ] 理想は「正規化して差分更新のみ」だが、MVPではJSONを毎回すべて丸ごと書き換えも許容
- [ ] 同じidのものがすでにあればそれを上書き、なければ新しく保存する
- [ ] 失敗するのはDB固有エラーのみ

#### save系

- [ ] `domain`モデルに関しては`id`と`version`合わせて一意制約を設けること。
- [ ] Upsert禁止。すでに同一`id`&`version`が存在するならばエラーを返す
- [ ] 既存の`save_instance_schedule`が仮にこの役割を担っているので、廃止してpersist_opに統合すること
- [ ] 一意制約違反とDB固有エラーの場合にエラーを返す

#### delete系

- [ ] `id`を元に指定されたdraftを削除する。
- [ ] `id`に一致するdraftが無い場合とDB固有エラーの場合にエラーを返す

### load系

- [ ] 返り値をシグネチャに明記したいので、読み込み対象ごとに関数を切り分ける
- [ ] 返り値は`Result<T, IoError>`

### `load_template_schedule`

### `load_template_train_path`

### `load_schedule`

### `load_draft_schedule`

### `load_draft_template_schedule`

### `load_draft_template_train_path`
