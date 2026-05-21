CREATE TABLE
    instance_schedule (

        schedule_id TEXT,
        schedule_version INTEGER,
        schedule_name TEXT NOT NULL,
        note TEXT,
        is_archived INTEGER NOT NULL DEFAULT 0,
        -- 0: false, 1: true

        train_path_json TEXT NOT NULL CHECK (json_valid (train_path_json)),
        -- jsonとして正しい形式であることを保証する

        tasks_json TEXT NOT NULL CHECK (json_valid (tasks_json)),
        -- jsonとして正しい形式であることを保証する

        start_time INTEGER NOT NULL,
        end_time INTEGER NOT NULL,
        latest_snapshot_id TEXT,
        -- snapshot INSERT後に latest_snapshot_id をUPDATEする
        -- 読み込み時に latest_snapshot_id が無効なら MAX(snapshot_version) で回復する 

        actual_data_id TEXT,
        
        updated_at INTEGER NOT NULL DEFAULT (CAST(strftime('%s','now') AS INTEGER) * 1000 + CAST(strftime('%f','now') * 1000 AS INTEGER) % 1000)
        -- unixタイムスタンプで保存

        PRIMARY KEY (schedule_id, schedule_version)
    );

CREATE INDEX instance_schedule_id_version_idx ON instance_schedule (schedule_id, schedule_version DESC);

    -- 解説: unixミリ秒タイムスタンプ
    -- 1. CAST(strftime('%s','now') AS INTEGER) * 1000 -> 現在の秒数をミリ秒に変換
    -- 2. CAST(strftime('%f','now') * 1000 AS INTEGER) % 1000 -> 現在の秒数の小数部分をミリ秒に変換
    -- 3. 1.が現在のミリ秒の1000の位以降、2.が現在のミリ秒の1000の位未満を表すため、両者を足すことで現在の正確なミリ秒タイムスタンプを得ることができる。
    -- -- 基礎解説：
    -- -- CAST(value AS TYPE) : valueを指定したTYPEに変換する
    -- -- %f : 秒＋ミリ秒: SS.SSS
    -- -- %s : 1970-01-01からの経過秒数
