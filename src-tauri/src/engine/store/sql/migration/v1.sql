-- -- -- -- -- -- -- -- -- 
-- InstanceScheduleテーブルの追加
-- -- -- -- -- -- -- -- --
CREATE TABLE
    instance_schedule (
        schedule_id TEXT NOT NULL,
        schedule_version INTEGER NOT NULL,
        schedule_name TEXT NOT NULL,
        note TEXT,
        is_archived INTEGER NOT NULL DEFAULT 0,
        -- 0: false, 1: true
        cached_duration_ms INTEGER NOT NULL,
        train_paths_json TEXT NOT NULL CHECK (json_valid (train_paths_json)),
        -- jsonとして正しい形式であることを保証する
        tasks_json TEXT NOT NULL CHECK (json_valid (tasks_json)),
        -- jsonとして正しい形式であることを保証する
        start_time INTEGER NOT NULL,
        updated_at_unix_ms INTEGER NOT NULL,
        -- unixタイムスタンプで保存
        PRIMARY KEY (schedule_id, schedule_version)
    );

CREATE INDEX instance_schedule_id_version_idx ON instance_schedule (schedule_id, schedule_version DESC);

CREATE INDEX instance_schedule_start_time_idx ON instance_schedule (start_time ASC);

CREATE TABLE
    draft_instance_schedule (
        draft_id TEXT NOT NULL,
        schedule_id TEXT NOT NULL,
        schedule_version INTEGER NOT NULL,
        schedule_name TEXT,
        note TEXT,
        is_archived INTEGER,
        -- 0: false, 1: true
        train_paths_json TEXT NOT NULL CHECK (json_valid (train_paths_json)),
        -- jsonとして正しい形式であることを保証する
        tasks_json TEXT NOT NULL CHECK (json_valid (tasks_json)),
        -- jsonとして正しい形式であることを保証する
        start_time INTEGER NOT NULL,
        updated_at_unix_ms INTEGER NOT NULL,
        -- unixタイムスタンプで保存
        PRIMARY KEY (draft_id)
    );

CREATE UNIQUE INDEX draft_instance_schedule_schedule_id_uq ON draft_instance_schedule (schedule_id);

-- -- -- -- -- -- -- -- -- 
-- TemplateScheduleテーブルの追加
-- -- -- -- -- -- -- -- --
CREATE TABLE
    template_schedule (
        template_id TEXT NOT NULL,
        template_name TEXT NOT NULL,
        note TEXT,
        start_time TEXT NOT NULL, -- ISO 8601 形式の文字列
        cached_duration_ms INTEGER NOT NULL,
        -- jsonとして正しい形式であることを保証する
        updated_at_unix_ms INTEGER NOT NULL, -- Unixタイムスタンプ
        PRIMARY KEY (template_id)
    );

CREATE TABLE
    template_schedule_and_train_path_mapping (
        template_schedule_id TEXT NOT NULL,
        order_index INTEGER NOT NULL,
        kind TEXT NOT NULL CHECK (kind IN ('train_path', 'space_time')),
        template_train_path_id TEXT, -- 外部キー制約は設けない。参照の不整合が生じた場合はRust側で対処する
        space_time_ms INTEGER,
        updated_at_unix_ms INTEGER NOT NULL, -- Unixタイムスタンプ
        PRIMARY KEY (template_schedule_id, order_index),
        FOREIGN KEY (template_schedule_id) REFERENCES template_schedule (template_id) ON DELETE CASCADE,
        CHECK (
            (
                kind = 'train_path'
                AND template_train_path_id IS NOT NULL
                AND space_time_ms IS NULL
            )
            OR (
                kind = 'space_time'
                AND template_train_path_id IS NULL
                AND space_time_ms IS NOT NULL
            )
        )
    );

CREATE TABLE
    draft_template_schedule (
        draft_id TEXT NOT NULL,
        template_id TEXT NOT NULL,
        template_name TEXT,
        note TEXT,
        start_time TEXT, -- ISO 8601 形式の文字列
        updated_at_unix_ms INTEGER NOT NULL, -- Unixタイムスタンプ
        PRIMARY KEY (draft_id)
    );

CREATE UNIQUE INDEX draft_template_schedule_template_id_uq ON draft_template_schedule (template_id);

CREATE TABLE
    draft_template_schedule_and_train_path_mapping (
        template_schedule_draft_id TEXT NOT NULL,
        order_index INTEGER NOT NULL,
        kind TEXT NOT NULL CHECK (kind IN ('train_path', 'space_time')),
        template_train_path_id TEXT, -- 外部キー制約は設けない。参照の不整合が生じた場合はRust側で対処する
        space_time_ms INTEGER,
        updated_at_unix_ms INTEGER NOT NULL, -- Unixタイムスタンプ
        PRIMARY KEY (template_schedule_draft_id, order_index),
        FOREIGN KEY (template_schedule_draft_id) REFERENCES draft_template_schedule (draft_id) ON DELETE CASCADE,
        CHECK (
            (
                kind = 'train_path'
                AND template_train_path_id IS NOT NULL
                AND space_time_ms IS NULL
            )
            OR (
                kind = 'space_time'
                AND template_train_path_id IS NULL
                AND space_time_ms IS NOT NULL
            )
        )
    );

-- -- -- -- -- -- -- -- -- 
-- TemplateTrainPathテーブルの追加
-- -- -- -- -- -- -- -- --
CREATE TABLE
    template_train_path (
        template_id TEXT NOT NULL,
        template_name TEXT NOT NULL,
        train_type TEXT NOT NULL,
        timeline_elements_json TEXT NOT NULL CHECK (json_valid (timeline_elements_json)),
        cached_duration_ms INTEGER NOT NULL,
        updated_at_unix_ms INTEGER NOT NULL, -- Unixタイムスタンプ
        PRIMARY KEY (template_id)
    );

CREATE TABLE
    draft_template_train_path (
        draft_id TEXT NOT NULL,
        template_id TEXT NOT NULL,
        template_name TEXT,
        train_type TEXT,
        timeline_elements_json TEXT NOT NULL CHECK (json_valid (timeline_elements_json)),
        updated_at_unix_ms INTEGER NOT NULL, -- Unixタイムスタンプ
        PRIMARY KEY (draft_id)
    );

CREATE UNIQUE INDEX draft_template_train_path_template_id_uq ON draft_template_train_path (template_id);

-- -- -- -- -- -- -- -- --
-- 実績テーブルの追加
-- -- -- -- -- -- -- -- --
-- schdule_executionはinstance_scheduleに従属する。
-- instance_scheduleを論理削除する場合はトランザクションでschedule_statusも'canceled'に更新して論理削除。
CREATE TABLE
    schedule_execution (
        execution_id TEXT PRIMARY KEY, -- 一つのexecution_idにつき、snapshotは一件
        schedule_id TEXT NOT NULL,
        schedule_version INTEGER NOT NULL,
        execution_status TEXT NOT NULL CHECK (
            execution_status IN ('running', 'paused', 'completed', 'canceled')
        ),
        started_at_unix_ms INTEGER NOT NULL,
        finished_at_unix_ms INTEGER,
        saved_at_unix_ms INTEGER NOT NULL,
        FOREIGN KEY (schedule_id, schedule_version) REFERENCES instance_schedule (schedule_id, schedule_version) ON DELETE RESTRICT,
        UNIQUE (schedule_id, schedule_version)
        -- 学習メモ：`ON DELETE RESTRICT`は、親テーブルのデータを削除しようとした際、子テーブルに紐づくデータが残っている場合に削除をブロック（エラーにする）する
    );

CREATE TABLE
    execution_event (
        event_id TEXT NOT NULL PRIMARY KEY,
        execution_id TEXT NOT NULL,
        train_path_id TEXT,
        timeline_element_id TEXT,
        task_id TEXT,
        event_type TEXT NOT NULL CHECK (
            event_type IN (
                'segment_start',
                'buffer_start',
                'timeline_element_complete',
                'pause',
                'resume',
                'cancel',
                'task_complete'
            )
        ),
        occurred_at_unix_ms INTEGER NOT NULL,
        event_sequence INTEGER NOT NULL,
        saved_at_unix_ms INTEGER NOT NULL,
        -- 履歴の順序は時刻だけに依存しないほうが安全
        UNIQUE (execution_id, event_sequence),
        FOREIGN KEY (execution_id) REFERENCES schedule_execution (execution_id) ON DELETE CASCADE,
        CHECK (
            (
                event_type IN (
                    'segment_start',
                    'buffer_start',
                    'timeline_element_complete'
                )
                AND timeline_element_id IS NOT NULL
                AND train_path_id IS NOT NULL
                AND task_id IS NULL
            )
            OR
            -- taskはtimeline_elemen内でしか完了させることができない
            (
                event_type = 'task_complete'
                AND task_id IS NOT NULL
                AND train_path_id IS NOT NULL
                AND timeline_element_id IS NOT NULL
            )
            OR (
                event_type IN ('pause', 'resume', 'cancel')
                AND timeline_element_id IS NULL
                AND train_path_id IS NULL
                AND task_id IS NULL
            )
        )
    );

CREATE INDEX execution_event_replay_idx ON execution_event (execution_id, event_sequence);

-- 集計用に時間だけ書き残して置いておく
CREATE TABLE
    timeline_element_projection (
        execution_id TEXT NOT NULL,
        train_path_id TEXT NOT NULL,
        timeline_element_id TEXT NOT NULL,
        segment_started_at_unix_ms INTEGER,
        buffer_started_at_unix_ms INTEGER,
        completed_at_unix_ms INTEGER,
        saved_at_unix_ms INTEGER NOT NULL,
        PRIMARY KEY (execution_id, timeline_element_id),
        FOREIGN KEY (execution_id) REFERENCES schedule_execution (execution_id) ON DELETE CASCADE
    );

-- 学習メモ
-- SQLite の CREATE TABLE では、原則としてすべてのカラム定義（列名・型・カラム制約）を先に書き終えたあとに、テーブル制約（PRIMARY KEY (...)、UNIQUE (...)、CHECK (...)、FOREIGN KEY (...)）を並べる！
-- カラムテーブルの定義中にテーブル制約を書くとエラーになる。なりました。原因特定に時間かかりました。オホホ