CREATE TABLE
    IF NOT EXISTS instance_schedule (
        id TEXT PRIMARY KEY,
        schedule_json TEXT NOT NULL CHECK (json_valid (schedule_json)),
        -- jsonとして正しい形式であることを保証する
        planned_start_time INTEGER NOT NULL,
        planned_end_time INTEGER NOT NULL,
        latest_snapshot_id TEXT,
        -- snapshot INSERT後に latest_snapshot_id をUPDATEする
        -- 読み込み時に latest_snapshot_id が無効なら MAX(snapshot_version) で回復する 
        is_archived INTEGER NOT NULL DEFAULT 0,
        -- 0: false, 1: true
        created_at INTEGER NOT NULL DEFAULT (CAST(strftime('%s','now') AS INTEGER) * 1000 + CAST(strftime('%f','now') * 1000 AS INTEGER) % 1000)
        -- unixタイムスタンプで保存
        
    );

    -- 解説: unixミリ秒タイムスタンプ
    -- 1. CAST(strftime('%s','now') AS INTEGER) * 1000 -> 現在の秒数をミリ秒に変換
    -- 2. CAST(strftime('%f','now') * 1000 AS INTEGER) % 1000 -> 現在の秒数の小数部分をミリ秒に変換
    -- 3. 1.が現在のミリ秒の1000の位以降、2.が現在のミリ秒の1000の位未満を表すため、両者を足すことで現在の正確なミリ秒タイムスタンプを得ることができる。
    -- -- 基礎解説：
    -- -- CAST(value AS TYPE) : valueを指定したTYPEに変換する
    -- -- %f : 秒＋ミリ秒: SS.SSS
    -- -- %s : 1970-01-01からの経過秒数

CREATE TABLE
    IF NOT EXISTS schedule_snapshot (
        id TEXT PRIMARY KEY,
        schedule_id TEXT NOT NULL,
        dispatcher_info_json TEXT NOT NULL CHECK (json_valid (dispatcher_info_json)),
        snapshot_version INTEGER NOT NULL,
        -- snapshot_versionの採番はトランザクションごとにインクリメントする。
        saved_at INTEGER NOT NULL DEFAULT (CAST(strftime('%s','now') AS INTEGER) * 1000 + CAST(strftime('%f','now') * 1000 AS INTEGER) % 1000),
        -- unixタイムスタンプで保存
        UNIQUE (schedule_id, snapshot_version),
        FOREIGN KEY (schedule_id) REFERENCES instance_schedule (id) ON DELETE CASCADE
    );

CREATE INDEX IF NOT EXISTS schedule_snapshot_schedule_id_version_idx ON schedule_snapshot (schedule_id, snapshot_version DESC);

CREATE TABLE
    IF NOT EXISTS master_schedule (
        id TEXT PRIMARY KEY,
        schedule_json TEXT NOT NULL CHECK (json_valid (schedule_json))
    );

CREATE TABLE
    IF NOT EXISTS master_train_path (
        id TEXT PRIMARY KEY,
        train_path_json TEXT NOT NULL CHECK (json_valid (train_path_json))
    );




                