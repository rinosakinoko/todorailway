-- データ構造は、ドキュメント-リレーショナル-ハイブリッド的な感じ
-- -- -- -- -- -- -- -- --
-- スケジュールインスタンステーブルの追加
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
        updated_at INTEGER NOT NULL,
        -- unixタイムスタンプで保存
        PRIMARY KEY (schedule_id, schedule_version)
    );

CREATE INDEX instance_schedule_id_version_idx ON instance_schedule (schedule_id, schedule_version DESC);

CREATE INDEX instance_schedule_start_time_idx ON instance_schedule (start_time ASC);

-- 解説: unixミリ秒タイムスタンプ
-- 1. CAST(strftime('%s','now') AS INTEGER) * 1000 -> 現在の秒数をミリ秒に変換
-- 2. CAST(strftime('%f','now') * 1000 AS INTEGER) % 1000 -> 現在の秒数の小数部分をミリ秒に変換
-- 3. 1.が現在のミリ秒の1000の位以降、2.が現在のミリ秒の1000の位未満を表すため、両者を足すことで現在の正確なミリ秒タイムスタンプを得ることができる。
-- -- 基礎解説：
-- -- CAST(value AS TYPE) : valueを指定したTYPEに変換する
-- -- %f : 秒＋ミリ秒: SS.SSS
-- -- %s : 1970-01-01からの経過秒数
-- -- -- -- -- -- -- -- --
-- 実績テーブルの追加
-- -- -- -- -- -- -- -- --
CREATE TABLE
    actual_timeline_element (
        schedule_id TEXT NOT NULL,
        schedule_version INTEGER NOT NULL,
        timeline_element_id TEXT,
        start_time INTEGER NOT NULL,
        end_time INTEGER NOT NULL,
        saved_at INTEGER NOT NULL,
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
        saved_at INTEGER NOT NULL,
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
        saved_at INTEGER NOT NULL,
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
        train_paths_json TEXT NOT NULL CHECK (json_valid (train_paths_json)),
        -- jsonとして正しい形式であることを保証する
        updated_at INTEGER NOT NULL, -- Unixタイムスタンプ
        PRIMARY KEY (template_id)
    );