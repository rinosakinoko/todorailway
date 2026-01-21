-- ==========================================================
-- 1. マスターレイヤー (テンプレート)
-- ==========================================================
CREATE TABLE
    IF NOT EXISTS master_schedules (
        id TEXT PRIMARY KEY, -- PRIMARY KEYは自動でNOT NULL
        schedule_name TEXT NOT NULL,
        note TEXT,
        updated_at TEXT
    );

CREATE TABLE
    IF NOT EXISTS master_staffs (
        id TEXT PRIMARY KEY,
        staff_name TEXT NOT NULL,
        type_name TEXT,
        updated_at TEXT,
        tag_id TEXT,
        FOREIGN KEY (tag_id) REFERENCES staff_tags (id)
    );

CREATE TABLE
    IF NOT EXISTS master_segments (
        id TEXT PRIMARY KEY,
        staff_id TEXT NOT NULL, -- 修正：NOT NULL追加
        display_order INTEGER NOT NULL DEFAULT 0, -- 修正：NOT NULL追加
        segment_name TEXT NOT NULL,
        note TEXT,
        start_time TEXT,
        end_time TEXT,
        updated_at TEXT,
        FOREIGN KEY (staff_id) REFERENCES master_staffs (id) ON DELETE CASCADE
    );

CREATE TABLE
    IF NOT EXISTS master_schedule_staff_links (
        id TEXT PRIMARY KEY,
        schedule_id TEXT NOT NULL, -- 修正：NOT NULL追加
        staff_id TEXT NOT NULL, -- 修正：NOT NULL追加
        display_order INTEGER NOT NULL DEFAULT 0,
        updated_at TEXT,
        FOREIGN KEY (schedule_id) REFERENCES master_schedules (id) ON DELETE CASCADE,
        FOREIGN KEY (staff_id) REFERENCES master_staffs (id) ON DELETE CASCADE
    );

CREATE TABLE
    IF NOT EXISTS staff_tags (id TEXT PRIMARY KEY, tag_name TEXT NOT NULL);

-- ==========================================================
-- 2. インスタンスレイヤー (日々の運行実体)
-- ==========================================================
CREATE TABLE
    IF NOT EXISTS active_schedules (
        id TEXT PRIMARY KEY,
        schedule_name TEXT NOT NULL,
        note TEXT,
        active_date TEXT NOT NULL, -- 日付は必須
        is_archived INTEGER NOT NULL DEFAULT 0,
        updated_at TEXT
    );

CREATE TABLE
    IF NOT EXISTS active_staffs (
        id TEXT PRIMARY KEY,
        staff_name TEXT NOT NULL,
        type_name TEXT,
        updated_at TEXT,
        tag_id TEXT,
        FOREIGN KEY (tag_id) REFERENCES staff_tags (id)
    );

CREATE TABLE
    IF NOT EXISTS active_segments (
        id TEXT PRIMARY KEY,
        staff_id TEXT NOT NULL,
        display_order INTEGER NOT NULL DEFAULT 0,
        segment_name TEXT NOT NULL,
        note TEXT,
        planned_start_time TEXT,
        planned_end_time TEXT,
        actual_start_time TEXT,
        actual_end_time TEXT,
        delay_minutes INTEGER DEFAULT 0,
        delay_reason TEXT,
        segment_status INTEGER DEFAULT 0,
        updated_at TEXT,
        FOREIGN KEY (staff_id) REFERENCES active_staffs (id)
    );

CREATE TABLE
    IF NOT EXISTS active_tasks (
        id TEXT PRIMARY KEY,
        active_segment_id TEXT NOT NULL, -- 修正：NOT NULL追加
        title TEXT NOT NULL, -- タイトルは必須であるべき
        note TEXT,
        task_status INTEGER DEFAULT 0,
        category_tag INTEGER,
        updated_at TEXT,
        FOREIGN KEY (active_segment_id) REFERENCES active_segments (id) ON DELETE CASCADE
    );

CREATE TABLE
    IF NOT EXISTS active_schedule_staff_links (
        id TEXT PRIMARY KEY,
        schedule_id TEXT NOT NULL,
        staff_id TEXT NOT NULL,
        display_order INTEGER NOT NULL DEFAULT 0,
        updated_at TEXT,
        FOREIGN KEY (schedule_id) REFERENCES active_schedules (id) ON DELETE CASCADE,
        FOREIGN KEY (staff_id) REFERENCES active_staffs (id) ON DELETE CASCADE
    );

-- ==========================================================
-- 3. インデックス設定
-- ==========================================================
CREATE INDEX IF NOT EXISTS idx_active_date ON active_schedules (active_date);

CREATE INDEX IF NOT EXISTS idx_is_archived ON active_schedules (is_archived);

CREATE INDEX IF NOT EXISTS idx_task_segment_id ON active_tasks (active_segment_id);

-- 追加推奨：外部キーにはインデックスを貼るのが鉄則
CREATE INDEX IF NOT EXISTS idx_master_segment_staff_id ON master_segments (staff_id);

CREATE INDEX IF NOT EXISTS idx_active_segment_staff_id ON active_segments (staff_id);