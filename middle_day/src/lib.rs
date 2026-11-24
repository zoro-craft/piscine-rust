use chrono::Datelike;

fn is_leap(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn middle_day(year: u32) -> Option<chrono::Weekday> {
    let first = chrono::NaiveDate::from_ymd_opt(year as i32, 1, 1)?;
    let days: u64 = if is_leap(year) { 366 } else { 365 };
    if days % 2 == 0 {
        return None;
    }
    let middle = first.checked_add_days(chrono::Days::new(days / 2))?;
    Some(middle.weekday())
}
