## ざっくり概要

### 全体像

- 実績は`instance_schedule`に従属させる
  - 同一のscheduleは一度しか実行することができない。
- `schedule_execution`を作っておく
- pause / resumeの中断記録はjsonに押し込まずにイベントとして分ける
  - 現在の状態と履歴は別
- taskは結果、timelineElementは状態、eventは変化であり役割が違う点に気をつける
- snap_shotはschedule_executionから派生させる（復元のショートカットとして。正史ではなくキャッシュ寄りの復元点）

- `schedule_execution`: 一回の実績の親(現在状態のprojection)
- `timeline_element_projection`: elemの時間関連の情報(集計用)
- `execution_event`: pause / resume / complete などの履歴(**正史**)
- `snapshot`: schedule一件あたりのイベント数が多くても100~200であることを鑑みると必要ないと判断

eventは事実の履歴。状態と事実の履歴を混ぜると後から追跡できなくなる。

### 書き込み時のトランザクション

書き込みはトランザクションで。途中で失敗すると状態と履歴が食い違うからね。

```
execution_event追加(sequenceをインクリメント)
timeline_element_projection更新
```

### 削除関連

- instance_scheduleはexecutionがなければ物理削除、あれば論理削除とする。

### json

jsonにはマイグレーション対応のために、バージョン情報を持たせておく。

```json
{
  "schemaVersion": 1,
  "payload": {
    "phase": "buffer",
    "startedAtUnixMs": 123
  }
}
```

### テスト

- [ ] snapshotが欠けても再生成できる
- [ ] snapshotとeventの不整合を検出・再生成できる
- [ ] 同一時刻のイベント順序を保持できる
- [ ] 状態更新とイベント追加が原子的に成功・失敗する
- [ ] 別Definitionのtask_idを拒否できる
- [ ] イベントを最初から再生するとprojectionと同じ状態になる
- [ ] projectionを削除してもイベントから再生成できる
- [ ] snapshotを削除してもイベントから再生成できる

### rust側で保証すること

#### 実績保存時

- [ ] train_path_idが対象Definitionに属する
- [ ] timeline_element_idが対象TrainPathに属する
- [ ] task_idが対象TimelineElementに属する

#### 再開時

- [ ] event_sequenceに欠番・重複がない
- [ ] execution_idが一致している
- [ ] イベント対象IDがDefinitionに存在する
- [ ] イベントの順序が有効である
- [ ] イベント時刻が必要な範囲で矛盾しない
- [ ] task_completeが未完了Taskに対して行われている
- [ ] resumeがpause後に行われている

### 復元の方針

- eventをすべて引っ張り出して巻き戻す
- snapshotは廃止

## ドメイン層構造

```rust

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum DispatcherInternalStatus {
    BeforeDeparture {
        prev_path_id: Option<TrainPathId>,
        next_path_id: TrainPathId,
    },
    SegmentRunning {
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        started_at: DateTime<Utc>,
    },
    BufferRunning {
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        started_at: DateTime<Utc>,
    },
    Finished,
}

// pause中であることを表現するフラグとかあったほうが良い

```

- スナップショットからの復元ではなく、イベントから巻き戻すように変更
- イベントはドメインを通してからIOに保存する。エラーになったのを保存したらまずいので。
- timeline element の時間が確定したらそれを保存する
- ついでにavailable commandsは廃止する。過剰性能なので。

## schema案

```sql
-- schdule_executionはinstance_scheduleに従属する。
-- instance_scheduleを論理削除する場合はトランザクションでschedule_statusも'canceled'に更新して論理削除。
CREATE TABLE schedule_execution (
    execution_id TEXT PRIMARY KEY,-- 一つのexecution_idにつき、snapshotは一件
    schedule_id TEXT NOT NULL,
    schedule_version INTEGER NOT NULL,
    execution_status TEXT NOT NULL CHECK (execution_status IN ('running', 'paused', 'completed', 'canceled')),
    started_at_unix_ms INTEGER NOT NULL,
    finished_at_unix_ms INTEGER,
    saved_at_unix_ms INTEGER NOT NULL,
    last_applied_event_sequence INTEGER NOT NULL DEFAULT 0,
      -- last_applied_event_sequence < 最新event_sequenceなら再生成
    FOREIGN KEY (schedule_id, schedule_version)
        REFERENCES instance_schedule (schedule_id, schedule_version)
        ON DELETE RESTRICT,
    UNIQUE (schedule_id, schedule_version)
    -- 学習メモ：`ON DELETE RESTRICT`は、親テーブルのデータを削除しようとした際、子テーブルに紐づくデータが残っている場合に削除をブロック（エラーにする）する
);


CREATE TABLE execution_event (
    event_id TEXT NOT NULL PRIMARY KEY,
    execution_id TEXT NOT NULL,
    train_path_id TEXT,
    timeline_element_id TEXT,
    task_id TEXT,
    event_type TEXT NOT NULL CHECK (event_type IN ('segment_start', 'buffer_start', 'timeline_element_complete',  'pause', 'resume', 'cancel', 'task_complete')),
    CHECK (
    (event_type IN ('segment_start', 'buffer_start', 'timeline_element_complete')
        AND timeline_element_id IS NOT NULL
        AND train_path_id IS NOT NULL
        AND task_id IS NULL)
    OR
    -- taskはtimeline_elemen内でしか完了させることができない
    (event_type = 'task_complete'
        AND task_id IS NOT NULL
        AND train_path_id IS NOT NULL
        AND timeline_element_id IS NOT NULL)
    OR
    (event_type IN ('pause', 'resume', 'cancel')
        AND timeline_element_id IS NULL
        AND train_path_id IS NULL
        AND task_id IS NULL)
),
    occurred_at_unix_ms INTEGER NOT NULL,
    event_sequence INTEGER NOT NULL,
    metadata_json TEXT NOT NULL CHECK (json_valid(metadata_json)),
    -- 履歴の順序は時刻だけに依存しないほうが安全
    UNIQUE (execution_id, event_sequence),
    FOREIGN KEY (execution_id)
        REFERENCES schedule_execution (execution_id)
        ON DELETE CASCADE
);

CREATE INDEX execution_event_replay_idx
ON execution_event (execution_id, event_sequence);


-- 集計用に時間だけ書き残して置いておく
CREATE TABLE timeline_element_projection (
    execution_id TEXT NOT NULL,
    train_path_id TEXT NOT NULL,
    timeline_element_id TEXT NOT NULL,
    segment_started_at_unix_ms INTEGER,
    buffer_started_at_unix_ms INTEGER,
    completed_at_unix_ms INTEGER,
    saved_at_unix_ms INTEGER NOT NULL,
    PRIMARY KEY (execution_id, timeline_element_id),
    FOREIGN KEY (execution_id)
        REFERENCES schedule_execution (execution_id)
        ON DELETE CASCADE
);
```

## 進め方参考

> ```
> 1. 最小構造を設計
> 2. SQLiteなどで保存
> 3. 復元テストを書く
> 4. JSON v1 → v2のMigrationを書く
> 5. 壊れたデータのテストを書く
> 6. 不足した知識だけ調べる
> ```
>
> 後はテストを先に用意すると解像度が高まる
>
> ```
>
> 正常なExecutionを復元できる
> 古いschema_versionをMigrationできる
> 存在しないIDを検出できる
> Definitionの版違いを検出できる
> Migration失敗時に元データを失わない
> ```
