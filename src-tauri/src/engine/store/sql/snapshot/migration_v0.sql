CREATE TABLE
     schedule_snapshot (

        snapshot_version INTEGER NOT NULL,
        -- snapshot_versionの採番はトランザクションごとにインクリメントする。
        schedule_id TEXT NOT NULL,
        schedule_version INTEGER NOT NULL,

        dispatcher_info_json TEXT NOT NULL CHECK (json_valid (dispatcher_info_json)),
        
        saved_at INTEGER NOT NULL DEFAULT (CAST(strftime('%s','now') AS INTEGER) * 1000 + CAST(strftime('%f','now') * 1000 AS INTEGER) % 1000),
        -- unixタイムスタンプで保存


        PRIMARY KEY (schedule_id, schedule_version, snapshot_version),
        FOREIGN KEY (schedule_id, schedule_version) REFERENCES instance_schedule (schedule_id, schedule_version) ON DELETE CASCADE
    );

CREATE INDEX schedule_snapshot_schedule_id_version_idx ON schedule_snapshot (schedule_id, snapshot_version DESC, snapshot_version DESC);



-- 学習メモ：　インクリメントの採番について
-- インクリメントは、可変状態が増える・並列競合に弱い・マジックナンバー化などのデメリットのため原則推奨されない。
-- しかしながら、今回のケースは、データの整合性の都合・ローカル変数ではなくDBが一貫性を保証・順序の唯一の真実としての機能などの理由から、インクリメントすることが適切。
-- その際には、アプリが勝手に計算しない・DBトランザクションで決定・一意制約(UNIQUE)を張るといった対策を怠らないこと。
-- 
-- 学習メモ：　ON DELETE CASCADEについて
-- ON DELETE CASCADE は、親テーブルの行が削除されたときに、子テーブルの関連する行も自動的に削除するための外部キー制約。これにより、データの整合性が保たれ、孤立したレコードが残ることを防ぐ。
