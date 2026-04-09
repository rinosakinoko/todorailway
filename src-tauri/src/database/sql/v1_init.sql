-- 注意! Rust側でtransaction処理をしているので、SQLにトランザクションを書き込む必要はない。
CREATE TABLE
    IF NOT EXISTS instance_schedule (
        id TEXT PRIMARY KEY,
        created_at TEXT NOT NULL DEFAULT (strftime ('%Y-%m-%dT%H:%M:%fZ', 'now')),
        schedule TEXT NOT NULL
    );

CREATE TABLE
    IF NOT EXISTS master_schedule (id TEXT PRIMARY KEY, schedule TEXT NOT NULL);

CREATE TABLE
    IF NOT EXISTS master_train_path (id TEXT PRIMARY KEY, train_path TEXT) NOT NULL;

CREATE TABLE
    IF NOT EXISTS schedule_snapshot (
        id TEXT NOT NULL,
        saved_at TEXT NOT NULL DEFAULT (strftime ('%Y-%m-%dT%H:%M:%fZ', 'now')),
,
        schedule TEXT NOT NULL,
        PRIMARY KEY (id, saved_date)
    );