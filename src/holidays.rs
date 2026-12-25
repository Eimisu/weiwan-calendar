//! Small offline festival data. Rest/work overrides intentionally cover only
//! Chinese traditional holidays, not the country's complete work calendar.
use chrono::{Datelike, Duration, NaiveDate, Weekday};

const TRADITIONAL: &[u8; 4000] = include_bytes!("../data/traditional-dates.bin");
const NAMES: [&str; 10] = [
    "腊八节",
    "除夕",
    "春节",
    "元宵节",
    "清明",
    "端午节",
    "七夕",
    "中秋节",
    "重阳节",
    "腊八节",
];
const LUNAR: [&str; 10] = [
    "农历腊月初八",
    "农历岁末",
    "农历正月初一",
    "农历正月十五",
    "踏青祭祖",
    "农历五月初五",
    "农历七月初七",
    "农历八月十五",
    "农历九月初九",
    "农历腊月初八",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Traditional = 2,
    American = 3,
}

#[derive(Clone, Debug)]
pub struct Event {
    pub date: NaiveDate,
    pub name: &'static str,
    pub kind: Kind,
    pub note: &'static str,
}

fn date(year: i32, month: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month, day).expect("valid holiday date")
}

fn nth_weekday(year: i32, month: u32, weekday: Weekday, nth: u32) -> NaiveDate {
    let first = date(year, month, 1);
    let offset = (weekday.num_days_from_monday() + 7 - first.weekday().num_days_from_monday()) % 7
        + 7 * (nth - 1);
    first + Duration::days(offset as i64)
}

// Gregorian Easter, Meeus/Jones/Butcher algorithm. No network or extra crate.
fn easter(year: i32) -> NaiveDate {
    let a = year.rem_euclid(19);
    let b = year.div_euclid(100);
    let c = year.rem_euclid(100);
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15).rem_euclid(30);
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k).rem_euclid(7);
    let m = (a + 11 * h + 22 * l) / 451;
    let n = h + l - 7 * m + 114;
    date(year, (n / 31) as u32, (n % 31 + 1) as u32)
}

pub fn events(year: i32) -> Vec<Event> {
    let mut events = Vec::with_capacity(24);
    if (1901..=2100).contains(&year) {
        let start = (year - 1901) as usize * 20;
        for (index, bytes) in TRADITIONAL[start..start + 20]
            .as_chunks::<2>()
            .0
            .iter()
            .enumerate()
        {
            let ordinal = u16::from_le_bytes([bytes[0], bytes[1]]) as u32;
            if let Some(date) = NaiveDate::from_yo_opt(year, ordinal) {
                events.push(Event {
                    date,
                    name: NAMES[index],
                    kind: Kind::Traditional,
                    note: LUNAR[index],
                });
            }
        }
    }
    let mut american = |date, name| {
        events.push(Event {
            date,
            name,
            kind: Kind::American,
            note: "美国常见节日 · 不参与中国休班标记",
        })
    };
    for (month, day, name) in [
        (1, 1, "新年"),
        (2, 14, "情人节"),
        (7, 4, "独立日"),
        (10, 31, "万圣节"),
        (12, 24, "平安夜"),
        (12, 25, "圣诞节"),
    ] {
        american(date(year, month, day), name);
    }
    american(easter(year), "复活节");
    american(nth_weekday(year, 5, Weekday::Sun, 2), "母亲节");
    american(nth_weekday(year, 6, Weekday::Sun, 3), "父亲节");
    american(nth_weekday(year, 9, Weekday::Mon, 1), "劳动节");
    american(nth_weekday(year, 11, Weekday::Thu, 4), "感恩节");
    // Stable sort retains Chinese-first ordering when holidays coincide.
    events.sort_by_key(|event| event.date);
    events
}

struct Break {
    start: (u32, u32),
    end: (u32, u32),
    work: &'static [(u32, u32)],
    name: &'static str,
}

fn breaks(year: i32) -> &'static [Break] {
    // Sources and precise scope are documented in data/README.md.
    match year {
        2025 => &[
            Break {
                start: (1, 28),
                end: (2, 4),
                work: &[(1, 26), (2, 8)],
                name: "春节假期",
            },
            Break {
                start: (4, 4),
                end: (4, 6),
                work: &[],
                name: "清明假期",
            },
            Break {
                start: (5, 31),
                end: (6, 2),
                work: &[],
                name: "端午假期",
            },
            Break {
                start: (10, 1),
                end: (10, 8),
                work: &[(9, 28), (10, 11)],
                name: "中秋合并假期",
            },
        ],
        2026 => &[
            Break {
                start: (2, 15),
                end: (2, 23),
                work: &[(2, 14), (2, 28)],
                name: "春节假期",
            },
            Break {
                start: (4, 4),
                end: (4, 6),
                work: &[],
                name: "清明假期",
            },
            Break {
                start: (6, 19),
                end: (6, 21),
                work: &[],
                name: "端午假期",
            },
            Break {
                start: (9, 25),
                end: (9, 27),
                work: &[],
                name: "中秋假期",
            },
        ],
        2027 => &[
            Break {
                start: (2, 5),
                end: (2, 13),
                work: &[(1, 31), (2, 14)],
                name: "春节假期",
            },
            Break {
                start: (4, 3),
                end: (4, 5),
                work: &[],
                name: "清明假期",
            },
            Break {
                start: (6, 9),
                end: (6, 9),
                work: &[],
                name: "端午假期",
            },
            Break {
                start: (9, 15),
                end: (9, 15),
                work: &[],
                name: "中秋假期",
            },
        ],
        _ => &[],
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Schedule {
    /// 1 = official traditional-holiday break, 2 = compensatory workday.
    pub badge: i32,
    pub name: &'static str,
    pub start: NaiveDate,
    pub end: NaiveDate,
}

pub fn schedule(day: NaiveDate) -> Option<Schedule> {
    if crate::sync::has_year(day.year()) {
        return crate::sync::schedule(day);
    }
    for holiday in breaks(day.year()) {
        let start = date(day.year(), holiday.start.0, holiday.start.1);
        let end = date(day.year(), holiday.end.0, holiday.end.1);
        let badge = if (start..=end).contains(&day) {
            1
        } else if holiday.work.contains(&(day.month(), day.day())) {
            2
        } else {
            continue;
        };
        return Some(Schedule {
            badge,
            name: holiday.name,
            start,
            end,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn traditional_dates_match_observatory_including_leap_months() {
        for (y, m, d, name) in [
            (2025, 1, 28, "除夕"),
            (2025, 1, 29, "春节"),
            (2025, 5, 31, "端午节"),
            (2025, 8, 29, "七夕"),
            (2025, 10, 6, "中秋节"),
            (2025, 10, 29, "重阳节"),
            (2026, 2, 16, "除夕"),
            (2026, 2, 17, "春节"),
            (2026, 3, 3, "元宵节"),
            (2026, 6, 19, "端午节"),
            (2026, 9, 25, "中秋节"),
            (2027, 2, 5, "除夕"),
            (2027, 2, 6, "春节"),
            (2027, 9, 15, "中秋节"),
        ] {
            assert!(
                events(y)
                    .iter()
                    .any(|e| e.date == date(y, m, d) && e.name == name),
                "{y}-{m}-{d} {name}"
            );
        }
        for y in 1901..=2100 {
            let traditional: Vec<_> = events(y)
                .into_iter()
                .filter(|e| e.kind == Kind::Traditional)
                .collect();
            assert!((8..=10).contains(&traditional.len()));
            assert_eq!(traditional.iter().filter(|e| e.name == "春节").count(), 1);
            let eve = traditional.iter().find(|e| e.name == "除夕").unwrap().date;
            let spring = traditional.iter().find(|e| e.name == "春节").unwrap().date;
            assert_eq!((spring - eve).num_days(), 1);
        }
        assert_eq!(
            events(2022).iter().filter(|e| e.name == "腊八节").count(),
            2
        );
        assert!(!events(2101).iter().any(|e| e.kind == Kind::Traditional));
    }

    #[test]
    fn american_fixed_and_variable_dates() {
        for (y, m, d, name) in [
            (2026, 12, 25, "圣诞节"),
            (2026, 11, 26, "感恩节"),
            (2027, 11, 25, "感恩节"),
            (2026, 5, 10, "母亲节"),
            (2026, 6, 21, "父亲节"),
            (2026, 9, 7, "劳动节"),
            (2026, 4, 5, "复活节"),
            (2027, 3, 28, "复活节"),
            (2025, 4, 20, "复活节"),
        ] {
            assert!(events(y)
                .iter()
                .any(|e| e.date == date(y, m, d) && e.name == name));
        }
    }

    #[test]
    fn official_breaks_workdays_and_merged_mid_autumn() {
        for (y, m, d, badge) in [
            (2025, 1, 28, 1),
            (2025, 2, 4, 1),
            (2025, 2, 8, 2),
            (2025, 9, 28, 2),
            (2025, 10, 1, 1),
            (2025, 10, 8, 1),
            (2025, 10, 11, 2),
            (2026, 2, 14, 2),
            (2026, 2, 15, 1),
            (2026, 2, 23, 1),
            (2026, 2, 28, 2),
            (2026, 4, 6, 1),
            (2026, 6, 21, 1),
            (2026, 9, 27, 1),
            (2027, 1, 31, 2),
            (2027, 2, 5, 1),
            (2027, 2, 13, 1),
            (2027, 2, 14, 2),
            (2027, 6, 9, 1),
            (2027, 9, 15, 1),
        ] {
            assert_eq!(schedule(date(y, m, d)).map(|s| s.badge), Some(badge));
        }
        for day in [
            date(2026, 2, 13),
            date(2026, 2, 24),
            date(2027, 6, 10),
            date(2028, 2, 1),
        ] {
            assert_eq!(schedule(day), None);
        }
    }

    #[test]
    fn chinese_political_and_nontraditional_holidays_are_excluded() {
        for year in 2025..=2027 {
            let all = events(year);
            for (m, d) in [(8, 1), (10, 1), (5, 1), (7, 1)] {
                assert!(!all
                    .iter()
                    .any(|e| e.date == date(year, m, d) && e.kind == Kind::Traditional));
            }
            assert!(all
                .iter()
                .all(|e| !["建军节", "建党节", "国庆节"].contains(&e.name)));
        }
        assert_eq!(schedule(date(2026, 10, 1)), None);
    }
}
