// SPDX-FileCopyrightText: 2016 John Colagioia <john@colagioia.net>
//
// SPDX-License-Identifier: AGPL-3.0-or-later

extern crate getopts;
extern crate time;

use std::collections::LinkedList;
use std::str::Split;

mod args;

fn main() {
    let args: std::env::Args = std::env::args();
    let opts = args::parse_args(args);
    let dow = [
        "Duinday",
        "Sitaday",
        "Wikiday",
        "Tuxday",
        "Gnuday",
        "Commonday",
    ];
    let moy = [
        "Jabim", "Zodrak", "Trogool", "Yanar", "Shkumbe", "Habniah", "Skarl", "Mikon", "Pertunda",
        "Kib", "Broket",
    ];
    let dpm = 33;
    let dpw = dow.len();
    let mpy = moy.len();
    let (year, month, day, yoff) = current_day(time::now());
    let mut select_year = year;
    let mut select_yoff = yoff;
    if opts.has_year && opts.year < i16::max_value() {
        select_year = i32::from(opts.year);
        select_yoff = year_offset(select_year);
    }

    let wd = (select_yoff + month * 3 + day - 1) % dpw;
    let mut moff = select_yoff;
    let mut months_across = LinkedList::<String>::new();

    if opts.exit {
        return;
    }

    if !opts.date_only {
        if opts.has_month {
            let mut select_month = month;
            if opts.month < usize::max_value() {
                select_month = opts.month;
            }

            let spaces = (17 - moy[select_month].len()) / 2;
            let mut month_text = "".to_string();
            for _ in 0..spaces {
                month_text = format!("{} ", month_text);
            }

            month_text = format!("{}{}", month_text, moy[select_month]);
            for _ in 0..(18 - spaces - moy[select_month].len()) {
                month_text = format!("{} ", month_text);
            }

            month_text = format!("{}\n", month_text);
            for dd in dow.iter().take(dpw) {
                let mut abbrd = String::from(*dd);
                abbrd.truncate(2);
                month_text = format!("{}{} ", month_text, abbrd);
            }

            let dd = if select_month == month { day } else { 1000 };
            let offset = (select_yoff + select_month * dpm) % dpw;
            let days = format_days(offset, dpm, dpw, dd);
            month_text = format!("{}{}", month_text, days.0);
            if select_month == 2 {
                month_text = format!("{}--  Peer  Day  --", month_text);
            } else if select_month == 6 {
                month_text = format!("{}--Torrent Feast--", month_text);
            } else if is_leap_year(select_year) && select_month == 10 {
                month_text = format!("{}--Immersion Day--", month_text);
            }

            println!("{}", month_text);
        } else {
            for (mm, mon) in moy.iter().enumerate().take(mpy) {
                let spaces = (17 - mon.len()) / 2;
                let mut month_text = format!("");
                for _ in 0..spaces {
                    month_text = format!("{} ", month_text);
                }

                month_text = format!("{}{}", month_text, moy[mm]);
                for _ in 0..(18 - spaces - mon.len()) {
                    month_text = format!("{} ", month_text);
                }

                month_text = format!("{}\n", month_text);
                for dd in dow.iter().take(dpw) {
                    let mut abbrd = String::from(*dd);
                    abbrd.truncate(2);
                    month_text = format!("{}{} ", month_text, abbrd);
                }

                let dd = if mm == month { day } else { 1000 };
                let days = format_days(moff, dpm, dpw, dd);
                month_text = format!("{}{}", month_text, days.0);
                moff = days.1;
                if mm == 2 {
                    month_text = format!("{}--  Peer  Day  --", month_text);
                } else if mm == 6 {
                    month_text = format!("{}--Torrent Feast--", month_text);
                } else if is_leap_year(select_year) && mm == 10 {
                    month_text = format!("{}--Immersion Day--", month_text);
                }

                month_text = format!("{}\n", month_text);
                months_across.push_back(month_text);
                if mm % 4 == 3 {
                    month_zipper(months_across.clone(), "   ", 1);
                    months_across.clear();
                }
            }

            month_zipper(months_across.clone(), "   ", 11);
        }
    }

    if !opts.has_year && !opts.has_month {
        let mut datestr = format!("{}, {:02} of {}", dow[wd], day, moy[month]);
        let mut daystr = format!("{:02}.{:02}", month + 1, day);
        if day == 34 {
            if month == 2 {
                datestr = "Peer Day".to_string();
                daystr = "P".to_string();
            } else if month == 6 {
                datestr = "Torrent Feast".to_string();
                daystr = "T".to_string();
            } else if month == 10 {
                datestr = "Immersion Feast".to_string();
                daystr = "T".to_string();
            }
        }

        let hol = what_holiday(month, day);
        println!(
            "Today is {} {}{}.  [{}.{}]",
            datestr, year, hol, year, daystr
        );
    }
}

fn format_days(moff: usize, dpm: usize, dpw: usize, highlight: usize) -> (String, usize) {
    let mut month = format!("");

    if moff != 0 {
        month = format!("{}\n", month);
    }

    for _ in 0..moff {
        month = format!("{}   ", month);
    }

    for day in 1..dpm + 1 {
        if (day + moff) % dpw == 1 {
            month = format!("{}\n", month);
        }

        let ch = if day == highlight {
            ">"
        } else if day + 1 == highlight {
            "<"
        } else {
            " "
        };
        month = format!("{}{:2}{}", month, day, ch);
    }

    for _ in 0..(3 - moff) {
        month = format!("{}   ", month);
    }

    month = format!("{}\n", month);
    (month, if moff == 0 { 3 } else { 0 })
}

fn current_day(current_time: time::Tm) -> (i32, usize, usize, usize) {
    let epoch_days_offset = 1483889;
    let seconds_per_day = 86400;
    let now = current_time.to_timespec();
    let days_since_epoch = (epoch_days_offset + now.sec.div_euclid(seconds_per_day)) as i32;
    date_from_days(days_since_epoch)
}

fn year_offset(year: i32) -> usize {
    year.rem_euclid(2) as usize * 3
}

fn date_from_days(mut days: i32) -> (i32, usize, usize, usize) {
    // Day zero is 1 Jabim. Subtract only complete years and months.
    let year_length = |year| 365 + i32::from(is_leap_year(year));
    let mut year = 0;
    while days < 0 {
        year -= 1;
        days += year_length(year);
    }
    while days >= year_length(year) {
        days -= year_length(year);
        year += 1;
    }

    // Peer Day and the Torrent Feast follow months 3 and 7. Any leap
    // day stays at the end of month 11, just as in the printed calendar.
    let mut month = 0;
    while month < 10 {
        let length = if month == 2 || month == 6 { 34 } else { 33 };
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    (year, month, days as usize + 1, year_offset(year))
}

fn is_leap_year(year: i32) -> bool {
    let position = year.rem_euclid(33);
    if position == 0 || position % 4 != 0 {
        return false;
    }
    // Skip the first leap after each 4,264-year boundary. Year zero
    // starts the calendar, so the first cycle still has all eight leaps.
    let previous_leap = year - if position == 4 { 5 } else { 4 };
    let boundary = (year - 1).div_euclid(4264) * 4264;
    boundary == 0 || previous_leap > boundary
}

fn what_holiday(month: usize, day: usize) -> String {
    let mut result = "".to_string();
    if month == 0 && day == 1 {
        result = ", New Year's Day".to_string();
    } else if month == 2 && day == 12 {
        result = ", Purification Day".to_string();
    } else if month == 2 && day == 24 {
        result = ", Document Freedom Day".to_string();
    } else if month == 3 && day == 33 {
        result = ", Hardware Freedom Day".to_string();
    } else if month == 5 && day == 4 {
        result = ", Harvest Gift".to_string();
    } else if month == 5 && day == 9 {
        result = ", Culture Freedom Day".to_string();
    } else if month == 7 && day == 29 {
        result = ", Familytide".to_string();
    } else if month == 8 && day == 33 {
        result = ", Software Freedom Day".to_string();
    } else if month == 9 && day == 30 {
        result = ", Open Access Day".to_string();
    } else if month == 10 && day == 21 {
        result = ", Freedom Day".to_string();
    } else if month == 0 && day == 27 {
        result = ", International Workers' Day".to_string();
    }

    result
}

fn month_zipper(months: LinkedList<String>, buffer: &str, front: usize) {
    let mut length = 0;
    let mut split_months = LinkedList::<Split<char>>::new();
    for m in months.iter() {
        let split = m.split('\n');

        if split.clone().count() > length {
            length = split.clone().count();
        }

        split_months.push_back(split);
    }

    for i in 0..(length - 1) {
        for _ in 0..front {
            print!(" ");
        }

        let mut full_line = format!("");
        for m in split_months.iter() {
            let line = m.clone().nth(i);

            if let Some(l) = line {
                let part = if l.is_empty() {
                    "                  "
                } else {
                    l
                };
                full_line = format!("{}{}{}", full_line, part, buffer);
            }
        }

        println!("{}", full_line.trim_end());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_date_in_a_full_cycle() {
        let mut elapsed = 0;
        for year in 0..33 {
            let leap = [4, 8, 12, 16, 20, 24, 28, 32].contains(&year);
            assert_eq!(is_leap_year(year), leap);
            for month in 0..11 {
                let last = match month {
                    2 | 6 => 34,
                    10 if leap => 34,
                    _ => 33,
                };
                for day in 1..=last {
                    assert_eq!(
                        date_from_days(elapsed),
                        (year, month, day, year as usize % 2 * 3)
                    );
                    elapsed += 1;
                }
            }
        }
        assert_eq!(elapsed, 33 * 365 + 8);
        assert_eq!(date_from_days(elapsed), (33, 0, 1, 3));
    }

    #[test]
    fn epoch_and_readme_example() {
        assert_eq!(date_from_days(-1), (-1, 10, 34, 3));
        assert_eq!(date_from_days(0), (0, 0, 1, 0));
        // 2016-05-31 UTC, the example in the README.
        let example = time::at_utc(time::Timespec::new(1_464_652_800, 0));
        assert_eq!(current_day(example), (4109, 1, 28, 3));
    }

    #[test]
    fn the_first_leap_after_4264_is_skipped() {
        assert!(is_leap_year(4261));
        assert!(!is_leap_year(4265));
        assert!(is_leap_year(4269));
        let start = 4265 * 365 + 129 * 8 + 1;
        assert_eq!(date_from_days(start + 364), (4265, 10, 33, 3));
        assert_eq!(date_from_days(start + 365), (4266, 0, 1, 0));
    }
}
