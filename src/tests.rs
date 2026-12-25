use super::*;

const EXPECTED_EASTER_1776: Option<NaiveDate> = NaiveDate::from_ymd_opt(1776, 4, 7); // April 7, 1776
const EXPECTED_EASTER_1969: Option<NaiveDate> = NaiveDate::from_ymd_opt(1969, 4, 6); // April 6, 1969
const EXPECTED_EASTER_1994: Option<NaiveDate> = NaiveDate::from_ymd_opt(1994, 4, 3); // April 3, 1994


#[test]
fn test_get_easter() {
    let easter_1776 = get_easter(1776);
    let easter_1969 = get_easter(1969);
    let easter_1994 = get_easter(1994);
    assert_eq!(easter_1776, EXPECTED_EASTER_1776);
    assert_eq!(easter_1969, EXPECTED_EASTER_1969);
    assert_eq!(easter_1994, EXPECTED_EASTER_1994);
}

#[test]
fn test_pentecost() {
    let pentecost_1994 = get_pentecost(EXPECTED_EASTER_1994);
    assert_eq!(pentecost_1994, NaiveDate::from_ymd_opt(1994, 5, 22));
}

#[test]
fn test_get_start_of_advent() {
    let start_of_advent_1994 = get_start_of_advent(1994);
    assert_eq!(
        start_of_advent_1994,
        NaiveDate::from_ymd_opt(1994, 11, 27).expect("Start of advent should exist").day()
    );
}
