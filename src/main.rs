use chrono::prelude::*;
use chrono::TimeDelta;

#[derive(Clone, Copy)]
enum Season {
    Advent,
    Baptism,
    Christmas,
    Default,
    Easter,
    Epiphany,
    Ordinary
}

impl Season {
    fn as_str(self) -> &'static str {
        match self {
            Season::Advent => "Advent",
            Season::Baptism => "Baptism of the Lord",
            Season::Christmas => "The Natvity of the Lord (Christmas)",
            Season::Easter => "Easter Sunday of the Lord's Resurrection",
            Season::Epiphany => "The Epiphany of the Lord",
            Season::Ordinary => "Ordinary Time",
            _ => "I don't know what season it is..."
        }
    }

    fn color(self) -> &'static str {
        match self {
            Season::Advent => "Purple",
            Season::Baptism | Season::Christmas | Season::Easter | Season::Epiphany => "White",
            Season::Ordinary => "Green",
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
        if day == 1 {
            return Season::Advent;
        } else if day >= 2 && day <= 8 {
            if weekday == Weekday::Sun {
                return Season::Epiphany;
            }
        } else {
            let date_of_first_sunday = NaiveDate::from_weekday_of_month_opt(year, 1, Weekday::Sun, 1)
                .expect("A Sunday exists in Jan.")
                .day();
            let baptism_is_monday = matches!(date_of_first_sunday, 1 | 7);

            if baptism_is_monday && weekday == Weekday::Mon && matches!(day, 8 | 9) {
                return Season::Baptism;
            } else if baptism_is_monday && day > 8 {
                return Season::Ordinary;
            }
        }
    } else if month == 2 {
        // Feb
        return Season::Ordinary;
    } else if month == 3 {
        // Mar
        if easter(date.year()) == Some(date) {
            return Season::Easter;
        }
    } else if month == 4 {
        // Apr
        if easter(date.year()) == Some(date) {
            return Season::Easter;
        }
    } else if month == 12 {
        //Dec
        if day == 25 {
            return Season::Christmas;
        } else if day > 25 {
            return Season::Advent;
        }
    }

    return Season::Default;
}

// Gregorian Easter Sunday. Valid for years >= 1583.
fn easter(year: i32) -> Option<NaiveDate> {
    let a = year % 19;
    let b = year / 100;
    let g = (b - (b + 8) / 25 + 1) / 3;
    let h = (19 * a + b - b / 4 - g + 15) % 30;
    let h = h - (a + 11 * h) / 319; // lunar cycle edge cases

    let full_moon = NaiveDate::from_ymd_opt(year, 3, 21)? + TimeDelta::days(h.into());
    let to_sunday = 7 - full_moon.weekday().num_days_from_sunday();

    Some(full_moon + TimeDelta::days(to_sunday.into()))
}
