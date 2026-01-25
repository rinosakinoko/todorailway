use crate::{
    logic::error::ProcessError,
    models::{raw::RawActiveSchedule, validated::ActiveSchedule},
};

/// prepare = parse + sort
pub fn prepare_raw_from_json(json: &str) -> Result<RawActiveSchedule, ProcessError> {
    let mut raw: RawActiveSchedule = serde_json::from_str(json)?;

    sort_staffs_and_segments(&mut raw); // ここで実行することで、RawActiveScheduleは必ずソート済ということが保証される。

    // 学習メモ: ソートは「検証」の一部であるべきだ
    // **「検証＝正しい形への固定」**という意識を持つと、堅牢になる

    Ok(raw)
}

pub fn parse_schedule_from_raw(raw: RawActiveSchedule) -> Result<ActiveSchedule, ProcessError> {
    validate(&raw)?;
    todo!("パース処理をここに実装")
}

/// とりあえず時間の整合性が取れていることを仮定してソートする
fn sort_staffs_and_segments(raw: &mut RawActiveSchedule) {
    // staffをソート
    raw.staffs.sort_by_key(|s| s.planned_start_time);

    // segmentsをソート
    for staff in &mut raw.staffs {
        staff.segments.sort_by_key(|s| s.get_planned_time().0);
    }
}

fn validate(raw: &RawActiveSchedule) -> Result<(), ProcessError> {
    ensure_not_empty(raw)?;
    ensure_consistency(raw)?;
    Ok(())
}

fn ensure_not_empty(raw: &RawActiveSchedule) -> Result<(), ProcessError> {
    if raw.staffs.is_empty() {
        return Err(ProcessError::EmptySchedule {
            schedule_name: raw.schedule_name.to_string(),
        });
    }
    for staff in &raw.staffs {
        if staff.segments.is_empty() {
            return Err(ProcessError::EmptyStaff {
                staff_name: staff.staff_name.to_string(),
            });
        }
    }
    Ok(())
}

fn ensure_consistency(raw: &RawActiveSchedule) -> Result<(), ProcessError> {
    for staff in &raw.staffs {
        // 個々のTimeLineElementの整合性の確認
        for element in &staff.segments {
            let id = element.get_id();
            let (start, end) = element.get_planned_time();

            if start > end {
                return Err(ProcessError::InvalidTimeRange { start, end, id });
            }
        }

        // ソートされたTimeLineElement同士の整合性の確認
        for w in staff.segments.windows(2) {
            // 学習メモ: イテレータのwindowsは、引数のusize分だけ要素を借用する。SQLのwindowsにも似てる？
            let (prev, next) = (&w[0], &w[1]);

            let (prev_end, prev_id) = (prev.get_planned_time().1, prev.get_id());
            let (next_start, next_id) = (next.get_planned_time().0, next.get_id());

            if prev_end == next_start {
                continue;
            }

            return Err(ProcessError::NotConsistentTimeline {
                prev_end,
                next_start,
                prev_id,
                next_id,
            });
        }
    }
    Ok(())
}
