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

#[test]
fn test_get_ash_wednesday() {
    let ash_wednesday_1994 = get_ash_wednesday(EXPECTED_EASTER_1994);
    assert_eq!(
        ash_wednesday_1994 ,
        NaiveDate::from_ymd_opt(1994, 2, 16)
    );
}

#[test]
fn test_get_palm_sunday() {
    let palm_sunday_1994 = get_palm_sunday(EXPECTED_EASTER_1994);
    assert_eq!(
        palm_sunday_1994,
        NaiveDate::from_ymd_opt(1994, 3, 27)
    );
}

#[test]
fn test_get_holy_thursday() {
    let holy_thursday_1994 = get_holy_thursday(EXPECTED_EASTER_1994);
    assert_eq!(
        holy_thursday_1994,
        NaiveDate::from_ymd_opt(1994, 3, 31)
    );
}

#[test]
fn test_get_good_friday() {
    let good_friday_1994 = get_good_friday(EXPECTED_EASTER_1994);
    assert_eq!(
        good_friday_1994,
        NaiveDate::from_ymd_opt(1994, 4, 1)
    );
}

#[test]
fn test_get_holy_saturday() {
    let holy_saturday_1994 = get_holy_saturday(EXPECTED_EASTER_1994);
    assert_eq!(
        holy_saturday_1994,
        NaiveDate::from_ymd_opt(1994, 4, 2)
    );
}

#[test]
fn test_get_season_jan_3() {
    let season = get_season(NaiveDate::from_ymd_opt(1994, 1, 3).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::ChristmasSeason
    );
}

#[test]
fn test_get_season_jan_7() {
    let season = get_season(NaiveDate::from_ymd_opt(1993, 1, 7).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::ChristmasSeason
    );
}

#[test]
fn test_get_season_feb_10() {
    let season = get_season(NaiveDate::from_ymd_opt(1957, 2, 10).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::Ordinary
    );
}

#[test]
fn test_get_season_jun_25() {
    let season = get_season(NaiveDate::from_ymd_opt(1960, 6, 25).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::Ordinary
    );
}

#[test]
fn test_get_season_jun_12() {
    let season = get_season(NaiveDate::from_ymd_opt(2024, 6, 12).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::Ordinary
    );
}

#[test]
fn test_get_season_feb_13() {
    let season = get_season(NaiveDate::from_ymd_opt(1992, 2, 13).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::Ordinary
    );
}

#[test]
fn test_get_season_aug_6() {
    let season = get_season(NaiveDate::from_ymd_opt(1989, 8, 6).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::Ordinary
    );
}

#[test]
fn test_get_season_jul_26() {
    let season = get_season(NaiveDate::from_ymd_opt(2020, 7, 26).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::Ordinary
    );
}

#[test]
fn test_get_season_nov_30() {
    let season = get_season(NaiveDate::from_ymd_opt(2020, 11, 30).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::Advent
    );
}

#[test]
fn test_get_season_apr_15() {
    let season = get_season(NaiveDate::from_ymd_opt(2020, 4, 15).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::EasterSeason
    );
}

#[test]
fn test_get_season_apr_1() {
    let season = get_season(NaiveDate::from_ymd_opt(2020, 4, 1).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::Lent
    );
}

#[test]
fn test_get_season_jan_20() {
    let season = get_season(NaiveDate::from_ymd_opt(2020, 1, 20).expect("Should have gotten a date"));
    assert_eq!(
        season,
        Season::Ordinary
    );
}
