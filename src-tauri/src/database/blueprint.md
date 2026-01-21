# データベース管理処理実装計画

## まあ頑張れよって感じのお言葉 by Gemini

- 知性とは、複雑なものを魔法で解決することではなく、複雑なものを分解し、100%の確信を持って積み上げることにあります。
- 開発を続けながら、必要なパーツだけをチュートリアルから盗んでくる
- 完璧主義ではなく、完成主義を目指そう

## 用語メモ

- upsert: insert と update を組み合わせた造語。「データが有れば更新、なければ新しく作る」という動作を一度の命令で実行するること

### upsert

```sql
-- ID が衝突（CONFLICT）したら、更新（DO UPDATE）に切り替えなさい、という命令
INSERT INTO active_staffs (id, staff_name, updated_at)
VALUES ('uuid-123', 'りのさきのこ', '2025-12-28')
ON CONFLICT(id) DO UPDATE SET
    staff_name = excluded.staff_name, -- excluded は「新しく送った値」を指します
    updated_at = excluded.updated_at;
```

## 全体の流れ

1. まずすべてのエンティティの UUID が揃っていることを確認。
2. staff-segment はトップダウン。schedule は staff を自由に組み合わせる。
3. リンクテーブルの差分更新
4. rusqlite における async

### 3. リンクテーブルの差分更新補足

集合 $A$ を「DB 内の現在の状態」、集合 $B$ を「Rust 構造体の新しい状態」とすると：
$B \setminus A$ (B にあり A にない): INSERT
$A \setminus B$ (A にあり B にない): DELETE
$A \cap B$ (両方にある): 必要なら UPDATE (display_order 等)

### 4. rusqlite における async 補足

rusqlite は同期ライブラリだよ。
spawn_blocking によるスレッドプール、dealpool-sqlite などのコネクションループを解するなどしてスレッドをブロックさせない配慮が必要。

### 雑メモ

```rust
impl ScheduleManager {
    pub async fn save_full_schedule(&self, detail: ScheduleDetail) -> Result<()> {
        // rusqliteの同期処理をasyncで包む
        let mut conn = self.pool.get().await?;

        // 1. トランザクション開始
        let tx = conn.transaction()?;

        // 2. 親の保存 (UPSERT)
        // ON CONFLICT(id) DO UPDATE ... を使うと効率的です
        Self::upsert_schedule(&tx, &detail.schedule)?;

        // 3. 子（Staff/Segment/Task）の保存
        for staff_entry in &detail.staffs {
            Self::upsert_staff(&tx, &staff_entry.staff)?;

            for segment_entry in &staff_entry.segments {
                Self::upsert_segment(&tx, &segment_entry.segment)?;

                for task in &segment_entry.tasks {
                    Self::upsert_task(&tx, task)?;
                }
            }
        }

        // 4. リンク（多対多）の同期
        // ここで前述の「差分更新」ロジックを走らせる
        Self::sync_schedule_staff_links(&tx, &detail)?;


        // 5. コミット（ここで初めて永続化される）
        tx.commit()?;
        Ok(())
    }
}
```

## 実際の着手の流れ

### ステップ１：staff-segment の保存

```rust
pub struct StaffWithSegments {
    pub staff: ActiveStaff,
    pub segments: Vec<ActiveSegment>,
}
```

ScheduleManager に実装する関数の内部ロジック案です。

1. Staff の保存 (Upsert)

INSERT INTO active_staffs ... ON CONFLICT(id) DO UPDATE

2. 各 Segment の保存 (Upsert)

segments 配列をループし、個々のセグメントを保存。

3. リンクの同期 (The "Sync" Logic)

ここが肝です。今回の「1:n」という前提を活かすなら：

① DB 内の「そのスタッフに紐づく既存のリンク」を取得。

② 新しい segments 配列との差分を計算。

③ 不要になったリンクを DELETE、新しいリンクを INSERT。

#### アルゴリズムの概要

単なる挿入ではなく、現在の DB の状態を、Rust の構造体の状態に完全一致させることを目的とする。

1. まず staff の保存
2. db に現在紐づいている segment_id のリストを取得
3. 差分の計算

- 削除: DB のみに存在する id(rust には存在しないもの)を削除する
- 更新・挿入: Rust の構造体にあるものを UPSERT

4. リンクの再構築：必要に応じてリンクテーブルを更新

```rust
// gemini のコード案
use rusqlite::{params, Transaction};
use uuid::Uuid;

pub struct StaffSegmentSyncService;

impl StaffSegmentSyncService {
    pub fn sync_staff_with_segments(
        tx: &Transaction,
        data: &StaffWithSegments,
    ) -> Result<(), rusqlite::Error> {
        let staff_id = data.staff.id;

        // 1. Staff本体のUPSERT
        tx.execute(
            "INSERT INTO active_staffs (id, staff_name, type_name, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET
                staff_name = excluded.staff_name,
                type_name = excluded.type_name,
                updated_at = excluded.updated_at",
            params![
                data.staff.id,
                data.staff.staff_name,
                data.staff.type_name,
                data.staff.updated_at,
            ],
        )?;

        // 2. 現在のDBに存在するSegment IDのリストを取得（差分計算用）
        let mut stmt = tx.prepare(
            "SELECT segment_id FROM active_staff_segment_links WHERE staff_id = ?1"
        )?;
        let existing_ids: Vec<Uuid> = stmt
            .query_map([staff_id], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?;

        // 3. 削除対象の特定 (DBにはあるが、新しいデータにはないもの)
        let new_ids: Vec<Uuid> = data.segments.iter().map(|s| s.id).collect();
        for id_to_delete in existing_ids.iter().filter(|id| !new_ids.contains(id)) {
            // リンクと実体（Segment）を削除
            tx.execute("DELETE FROM active_staff_segment_links WHERE segment_id = ?1", [id_to_delete])?;
            tx.execute("DELETE FROM active_segments WHERE id = ?1", [id_to_delete])?;
        }

        // 4. SegmentのUPSERT と リンクの作成
        for (order, segment) in data.segments.iter().enumerate() {
            // Segment本体の保存
            tx.execute(
                "INSERT INTO active_segments (id, segment_name, note, updated_at)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(id) DO UPDATE SET
                    segment_name = excluded.segment_name,
                    note = excluded.note,
                    updated_at = excluded.updated_at",
                params![segment.id, segment.segment_name, segment.note, segment.updated_at],
            )?;

            // リンクの保存（display_order を添えて）
            tx.execute(
                "INSERT INTO active_staff_segment_links (id, staff_id, segment_id, display_order)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(staff_id, segment_id) DO UPDATE SET
                    display_order = excluded.display_order",
                params![Uuid::new_v4(), staff_id, segment.id, order as i32],
            )?;
        }

        Ok(())
    }
}

```

```rust
/// 中間テーブル削除板
impl StaffSegmentSyncService {
    pub fn sync_staff_with_segments(
        tx: &Transaction,
        data: &StaffWithSegments,
    ) -> Result<(), rusqlite::Error> {
        let staff_id = data.staff.id;

        // 1. Staff本体のUPSERT（変更なし）
        tx.execute(
            "INSERT INTO active_staffs (id, staff_name, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET
                staff_name = excluded.staff_name,
                updated_at = excluded.updated_at",
            params![staff_id, data.staff.staff_name, data.staff.updated_at],
        )?;

        // 2. 削除ロジック：送られてきたリストに含まれない、このStaffの既存セグメントを一掃
        let new_segment_ids: Vec<Uuid> = data.segments.iter().map(|s| s.id).collect();

        // 🚀 知性のポイント：スタッフIDで絞り込み、新しいリストにないものを消す
        let mut stmt = tx.prepare(
            "SELECT id FROM active_segments WHERE staff_id = ?1"
        )?;
        let existing_ids: Vec<Uuid> = stmt
            .query_map([staff_id], |row| row.get(0))?
            .collect::<Result<Vec<_>, _>>()?;

        for id_to_delete in existing_ids.iter().filter(|id| !new_segment_ids.contains(id)) {
            tx.execute("DELETE FROM active_segments WHERE id = ?1", [id_to_delete])?;
        }

        // 3. 各SegmentのUPSERT（順序を添えて）
        for (index, segment) in data.segments.iter().enumerate() {
            tx.execute(
                "INSERT INTO active_segments (
                    id, staff_id, display_order, segment_name, note, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET
                    staff_id = excluded.staff_id,           -- 所属変更にも対応可能
                    display_order = excluded.display_order, -- 並び替えに対応
                    segment_name = excluded.segment_name,
                    note = excluded.note,
                    updated_at = excluded.updated_at",
                params![
                    segment.id,
                    staff_id,
                    index as i32, // ループの添字をそのまま順序に
                    segment.segment_name,
                    segment.note,
                    segment.updated_at,
                ],
            )?;
        }

        Ok(())
    }
}
```

#### memo

「差分計算（Diff）」の汎用的な関数

「Rust の Vec」と「DB の現在の状態」を比較して、ToInsert, ToDelete を導き出す知的なロジックを構築します。これは後の Schedule-Staff でも使い回せます。

「SQLite + rusqlite」での具体的な Upsert 文の書き方

ON CONFLICT 句を使い、ID が衝突した際にスマートに更新する、SQL 寄りの実装を固めます。

- 削除から始めよ：データの不整合の多くは、消すべきデータが残っていることに起因する。そのため先に差分を取って delete を走らせることで、db は常に rust と動悸できるようになる。

- display_order の自動化：enumerate()を使用してループ回数をそのまま順序として保存
