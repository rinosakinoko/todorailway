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