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
-- 今回の設計では実績は上書きを基本とするため、履歴は残さない。
-- -- -- -- -- -- -- -- --
CREATE TABLE
    actual_timeline_element (
        schedule_id TEXT NOT NULL,
        schedule_version INTEGER NOT NULL,
        timeline_element_id TEXT NOT NULL,
        state_json TEXT NOT NULL CHECK (json_valid (state_json)),
        -- 学習メモ：状態は列の組み合わせで表すより、1つの state カラムに寄せた方が安全。
        saved_at_unix_ms INTEGER NOT NULL,
        PRIMARY KEY (
            timeline_element_id,
            schedule_id,
            schedule_version
        ),
        FOREIGN KEY (schedule_id, schedule_version) REFERENCES instance_schedule (schedule_id, schedule_version) ON DELETE CASCADE
    );

CREATE INDEX actual_timeline_element_schedule_id_version_idx ON actual_timeline_element (schedule_id, schedule_version DESC);

CREATE TABLE
    actual_task (
        schedule_id TEXT NOT NULL,
        schedule_version INTEGER NOT NULL,
        task_id TEXT,
        completed_at INTEGER NOT NULL,
        saved_at_unix_ms INTEGER NOT NULL,
        PRIMARY KEY (task_id, schedule_id, schedule_version),
        FOREIGN KEY (schedule_id, schedule_version) REFERENCES instance_schedule (schedule_id, schedule_version) ON DELETE CASCADE
    );

CREATE INDEX actual_task_schedule_id_version_idx ON actual_task (schedule_id, schedule_version DESC);

-- -- -- -- -- -- -- -- -- 
-- スナップショットテーブルの追加
-- -- -- -- -- -- -- -- -- 
CREATE TABLE
    schedule_snapshot (
        schedule_id TEXT NOT NULL,
        schedule_version INTEGER NOT NULL,
        snapshot_version INTEGER NOT NULL,
        -- snapshot_versionの採番はトランザクションごとにインクリメントする。
        dispatcher_state_json TEXT NOT NULL CHECK (json_valid (dispatcher_state_json)),
        saved_at_unix_ms INTEGER NOT NULL,
        -- unixタイムスタンプで保存
        PRIMARY KEY (schedule_id, schedule_version, snapshot_version),
        FOREIGN KEY (schedule_id, schedule_version) REFERENCES instance_schedule (schedule_id, schedule_version) ON DELETE CASCADE
    );

CREATE INDEX schedule_snapshot_schedule_id_version_idx ON schedule_snapshot (
    schedule_id,
    schedule_version DESC,
    snapshot_version DESC
);

-- 学習メモ：　インクリメントの採番について
-- インクリメントは、可変状態が増える・並列競合に弱い・マジックナンバー化などのデメリットのため原則推奨されない。
-- しかしながら、今回のケースは、データの整合性の都合・ローカル変数ではなくDBが一貫性を保証・順序の唯一の真実としての機能などの理由から、インクリメントすることが適切。
-- その際には、アプリが勝手に計算しない・DBトランザクションで決定・一意制約(UNIQUE)を張るといった対策を怠らないこと。
-- 
-- 学習メモ：　ON DELETE CASCADEについて
-- ON DELETE CASCADE は、親テーブルの行が削除されたときに、子テーブルの関連する行も自動的に削除するための外部キー制約。これにより、データの整合性が保たれ、孤立したレコードが残ることを防ぐ。