use super::*;

#[test]
fn a_day_is_only_one_the_calendar_has() {
    assert!(Ymd::new(2026, 2, 28).is_some());
    assert!(Ymd::new(2026, 2, 29).is_none());
    assert!(Ymd::new(2028, 2, 29).is_some());
    assert!(Ymd::new(1900, 2, 29).is_none());
    assert!(Ymd::new(2000, 2, 29).is_some());
    assert!(Ymd::new(2026, 13, 1).is_none());
    assert!(Ymd::new(2026, 4, 31).is_none());
    assert!(Ymd::new(2026, 1, 0).is_none());
}

#[test]
fn days_read_and_write_as_iso() {
    let day = Ymd::new(2026, 3, 5).unwrap();
    assert_eq!(day.iso(), "2026-03-05");
    assert_eq!(Ymd::parse_iso("2026-03-05"), Some(day));
    assert_eq!(Ymd::parse_iso(" 2026-3-5 "), Some(day));
    assert_eq!(Ymd::parse_iso("2026-02-30"), None);
    assert_eq!(Ymd::parse_iso("March 5"), None);
}

#[test]
fn weekdays_are_counted_from_sunday() {
    // Thursday, January 1 2026; Sunday, March 1 2026; Saturday, Jan 1 2000.
    assert_eq!(weekday(2026, 1, 1), 4);
    assert_eq!(weekday(2026, 3, 1), 0);
    assert_eq!(weekday(2000, 1, 1), 6);
    assert_eq!(Ymd::new(2026, 12, 6).unwrap().weekday(), 0);
}

#[test]
fn a_month_is_whole_weeks_sunday_first() {
    // March 2026 starts on a Sunday and has 31 days: five weeks.
    let march = weeks((2026, 3));
    assert_eq!(march.len(), 5);
    assert_eq!(march[0][0], Some(1));
    assert_eq!(march[4][2], Some(31));
    assert_eq!(march[4][3], None);
    // February 2026 starts on a Sunday and has 28: exactly four weeks.
    assert_eq!(weeks((2026, 2)).len(), 4);
    // August 2026 starts on a Saturday: six weeks.
    let august = weeks((2026, 8));
    assert_eq!(august.len(), 6);
    assert_eq!(august[0][6], Some(1));
}

#[test]
fn months_step_across_years() {
    assert_eq!(previous_month((2026, 1)), (2025, 12));
    assert_eq!(next_month((2026, 12)), (2027, 1));
    assert_eq!(month_title((2026, 3)), "March 2026");
}
