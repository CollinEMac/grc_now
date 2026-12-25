use chrono::prelude::*;
use chrono::TimeDelta;
use chrono::Days;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Season {
    Advent,
    Ascension,
    Ash,
    Baptism,
    ChristmasDay,
    ChristmasSeason,
    Corpus,
    Default,
    EasterDay,
    EasterSeason,
    Epiphany,
    GoodFriday,
    HolyFamily,
    HolySaturday,
    HolyThursday,
    King,
    Lent,
    Ordinary,
    PalmSunday,
    Pentecost,
    SacredHeart,
    Trinity,
}

impl Season {
    fn as_str(self) -> &'static str {
        match self {
            Season::Advent => "Advent",
            Season::Ascension => "Ascension",
            Season::Ash => "Ash Wednesday",
            Season::Baptism => "Baptism of the Lord",
            Season::ChristmasDay => "The Nativity of the Lord (Christmas)",
            Season::ChristmasSeason=> "Christmas",
            Season::Corpus => "Corpus Christi",
            Season::EasterDay => "Easter Sunday of the Lord's Resurrection",
            Season::EasterSeason => "Easter",
            Season::Epiphany => "The Epiphany of the Lord",
            Season::GoodFriday => "Good Friday",
            Season::Lent => "Lent",
            Season::King => "Christ the King",
            Season::HolyFamily => "Holy Family",
            Season::HolySaturday=> "Saturday of Holy Week",
            Season::HolyThursday=> "Thursday of Holy Week",
            Season::Ordinary => "Ordinary Time",
            Season::PalmSunday => "Palm Sunday",
            Season::Pentecost => "Pentecost",
            Season::SacredHeart => "Sacred Heart",
            Season::Trinity => "Trinity Sunday",
            _ => "I don't know what season it is..."
        }
    }

    fn color(self) -> &'static str {
        match self {
            Season::Advent |
            Season::Ash |
            Season::HolySaturday |
            Season::HolyThursday |
            Season::Lent
                => "Violet",
            Season::Ascension |
            Season::Baptism |
            Season::ChristmasDay |
            Season::ChristmasSeason |
            Season::Corpus |
            Season::EasterDay |
            Season::EasterSeason |
            Season::Epiphany |
            Season::HolyFamily |
            Season::King |
            Season::SacredHeart |
            Season::Trinity
                => "White",
            Season::Ordinary =>
                "Green",
            Season::GoodFriday |
            Season::PalmSunday |
            Season::Pentecost
                =>
                "Red",
            _ => "Gray"
        }
    }
}

fn main() {
    let local_date: NaiveDate = Local::now().date_naive();
    println!("{local_date}");
    let season = get_season(local_date);
    println!("{}", season.as_str());
    println!("{}", season.color());

}

fn get_season(date: NaiveDate) -> Season {
    let weekday = date.weekday();
    let day = date.day();
    let month = date.month();
    let year = date.year();

    if month == 1 {
        // Jan

        let date_of_first_sunday = NaiveDate::from_weekday_of_month_opt(year, 1, Weekday::Sun, 1)
            .expect("A Sunday exists in Jan.")
            .day();

        let baptism_is_monday = matches!(date_of_first_sunday, 1 | 7);

        if day == 1 {
            return Season::Advent;
        } else if day >= 2 && day <= 8 {
            if weekday == Weekday::Sun {
                return Season::Epiphany;
            } else if baptism_is_monday && day == 8 {
                return Season::Baptism
            } else {
                return Season::ChristmasSeason;
            }
        } else {
            if baptism_is_monday && weekday == Weekday::Mon && matches!(day, 8 | 9) {
                return Season::Baptism;
            } else if baptism_is_monday && day > 8 {
                return Season::Ordinary;
            }
        }
    } else if month == 2 {
        // Feb
        let ash_wednesday = get_ash_wednesday(get_easter(date.year()));

        if Some(date) < ash_wednesday {
            return Season::Ordinary
        } else if ash_wednesday == Some(date) {
            return Season::Ash;
        }

        // After ash wednesday
        return Season::Lent;
    } else if month == 3 {
        // Mar
        let easter_sun = get_easter(date.year());
        let ash_wednesday = get_ash_wednesday(easter_sun);
        let holy_thursday = get_holy_thursday(easter_sun);

        if ash_wednesday > Some(date) {
            // Before ash wednesday
            return Season::Ordinary;
        } else if ash_wednesday == Some(date) {
            return Season::Ash;
        } else if ash_wednesday < Some(date) && Some(date) < holy_thursday {
            // After ash wednesday
            return Season::Lent;
        } else if get_palm_sunday(easter_sun) == Some(date) {
            return Season::PalmSunday;
        } else if holy_thursday == Some(date) {
            return Season::HolyThursday;
        } else if get_good_friday(easter_sun) == Some(date) {
            return Season::GoodFriday;
        } else if get_holy_saturday(easter_sun) == Some(date) {
            return Season::HolySaturday;
        } else if easter_sun == Some(date) {
            return Season::EasterDay;
        }

        // After Easter
        return Season::EasterSeason;
    } else if month == 4 {
        // Apr
        let easter_sun = get_easter(date.year());
        if easter_sun > Some(date) {
            return Season::Lent;
        } else if get_palm_sunday(easter_sun) == Some(date) {
            return Season::PalmSunday;
        } else if get_holy_thursday(easter_sun) == Some(date) {
            return Season::HolyThursday;
        } else if get_good_friday(easter_sun) == Some(date) {
            return Season::GoodFriday;
        } else if get_holy_saturday(easter_sun) == Some(date) {
            return Season::HolySaturday;
        } else if get_easter(date.year()) == Some(date) {
            return Season::EasterDay;
        }

        // After Easter
        return Season::EasterSeason;
    } else if month == 5 || month == 6 {
        // May and June
        let easter_sun = get_easter(date.year());
        let pentecost = get_pentecost(easter_sun);

        if pentecost > Some(date) {
            if easter_sun.expect("Easter").checked_add_days(Days::new(42)) == Some(date) {
                // Exception for Ascension
                return Season::Ascension;
            }
            return Season::EasterSeason;
        } else if pentecost == Some(date) {
            return Season::Pentecost;
        }

        if easter_sun.expect("Easter").checked_add_days(Days::new(56)) == Some(date) {
            // Exception for Trinity Sunday
            return Season::Trinity;
        }

        if easter_sun.expect("Easter").checked_add_days(Days::new(63)) == Some(date) {
            // Exception for Corpus Christi
            return Season::Corpus;
        }

        if easter_sun.expect("Easter").checked_add_days(Days::new(68)) == Some(date) {
            // Exception for Corpus Christi
            return Season::SacredHeart;
        }

        // After Pentecost
        return Season::Ordinary;
    } else if month == 7 || month == 8 || month == 9 || month == 10 {
        // July, August, September, October
        return Season::Ordinary;
    } else if month == 11 {
        // Nov
        let start_of_advent = get_start_of_advent(year);
        if day == start_of_advent - 7 {
            return Season::King;
        } else if day >= start_of_advent {
            return Season::Advent;
        }
        return Season::Ordinary;
    } else if month == 12 {
        //Dec
        if day < 3 && day < get_start_of_advent(year){
            return Season::Ordinary;
        }
        if day < 25 {
            return Season::Advent;
        }
        else if day == 25 {
            return Season::ChristmasDay;
        } else if day > 25 {
            if (weekday == Weekday::Sun) | (day == 30 && weekday == Weekday::Fri) {
                return Season::HolyFamily;
            }
            return Season::ChristmasSeason;
        }
    }

    return Season::Default;
}

fn get_ash_wednesday(easter_sun: Option<NaiveDate>) -> Option<NaiveDate> {
    return easter_sun.expect("Easter should exist").checked_sub_days(Days::new(46));
}

fn get_palm_sunday(easter_sun: Option<NaiveDate>) -> Option<NaiveDate> {
    return easter_sun.expect("Easter should exist").checked_sub_days(Days::new(7));
}

fn get_holy_thursday(easter_sun: Option<NaiveDate>) -> Option<NaiveDate> {
    return easter_sun.expect("Easter should exist").checked_sub_days(Days::new(3));
}

fn get_good_friday(easter_sun: Option<NaiveDate>) -> Option<NaiveDate> {
    return easter_sun.expect("Easter should exist").checked_sub_days(Days::new(2));
}

fn get_holy_saturday(easter_sun: Option<NaiveDate>) -> Option<NaiveDate> {
    return easter_sun.expect("Easter should exist").checked_sub_days(Days::new(1));
}

// Gregorian Easter Sunday. Valid for years >= 1583.
fn get_easter(year: i32) -> Option<NaiveDate> {
    let a = year % 19;
    let b = year / 100;
    let g = (b - (b + 8) / 25 + 1) / 3;
    let h = (19 * a + b - b / 4 - g + 15) % 30;
    let h = h - (a + 11 * h) / 319; // lunar cycle edge cases

    let full_moon = NaiveDate::from_ymd_opt(year, 3, 21)? + TimeDelta::days(h.into());
    let to_sunday = 7 - full_moon.weekday().num_days_from_sunday();

    Some(full_moon + TimeDelta::days(to_sunday.into()))
}

fn get_pentecost(easter_sun: Option<NaiveDate>) -> Option<NaiveDate> {
    return easter_sun.expect("Easter should exist").checked_add_days(Days::new(49));
}

fn get_start_of_advent(year:i32) -> u32 {
    let dates: [NaiveDate; 7] = [
        NaiveDate::from_ymd_opt(year, 11, 27).expect("date exists"),
        NaiveDate::from_ymd_opt(year, 11, 28).expect("date exists"),
        NaiveDate::from_ymd_opt(year, 11, 29).expect("date exists"),
        NaiveDate::from_ymd_opt(year, 11, 30).expect("date exists"),
        NaiveDate::from_ymd_opt(year, 12, 1).expect("date exists"),
        NaiveDate::from_ymd_opt(year, 12, 2).expect("date exists"),
        NaiveDate::from_ymd_opt(year, 12, 3).expect("date exists"),
    ];

    for date in dates {
        if date.weekday() == Weekday::Sun {
            return date.day();
        }
    }

    return 0;
}

#[cfg(test)]
mod tests;
