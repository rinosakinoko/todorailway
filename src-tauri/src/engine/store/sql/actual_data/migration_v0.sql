CREATE TABLE
    actual_timeline_element (
        timeline_element_id TEXT PRIMARY KEY,
        schedule_id TEXT NOT NULL,
        schedule_version INTEGER NOT NULL,
        
        start_time INTEGER NOT NULL,
        end_time INTEGER NOT NULL,
        saved_at INTEGER NOT NULL DEFAULT (CAST(strftime('%s','now') AS INTEGER) * 1000 + CAST(strftime('%f','now') * 1000 AS INTEGER) % 1000),

        FOREIGN KEY (schedule_id, schedule_version) REFERENCES instance_schedule (schedule_id, schedule_version) ON DELETE CASCADE
    ) CREATE INDEX actual_timeline_element_schedule_id_version_idx ON actual_timeline_element (schedule_id, schedule_version DESC);

CREATE TABLE
    actual_task (
        task_id TEXT PRIMARY KEY,
        schedule_id TEXT NOT NULL,
        schedule_version INTEGER NOT NULL,
     
        completed_at INTEGER NOT NULL,
        saved_at INTEGER NOT NULL DEFAULT (CAST(strftime('%s','now') AS INTEGER) * 1000 + CAST(strftime('%f','now') * 1000 AS INTEGER) % 1000),
    
        FOREIGN KEY (schedule_id, schedule_version) REFERENCES instance_schedule (schedule_id, schedule_version) ON DELETE CASCADE
    ) CREATE INDEX actual_task_schedule_id_version_idx ON actual_task (schedule_id, schedule_version DESC);