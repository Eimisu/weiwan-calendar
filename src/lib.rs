use chrono::{DateTime, Datelike, Duration, FixedOffset, Local, NaiveDate, Utc};
use slint::{Model, ModelRc, VecModel};
slint::include_modules!();
pub mod glass;
mod holidays;
mod memos;
mod sync;
use std::{cell::RefCell, rc::Rc};
const TERMS: [(u32, u32, &str); 24] = [
    (1, 5, "小寒"),
    (1, 20, "大寒"),
    (2, 4, "立春"),
    (2, 19, "雨水"),
    (3, 6, "惊蛰"),
    (3, 21, "春分"),
    (4, 5, "清明"),
    (4, 20, "谷雨"),
    (5, 6, "立夏"),
    (5, 21, "小满"),
    (6, 6, "芒种"),
    (6, 21, "夏至"),
    (7, 7, "小暑"),
    (7, 23, "大暑"),
    (8, 8, "立秋"),
    (8, 23, "处暑"),
    (9, 8, "白露"),
    (9, 23, "秋分"),
    (10, 8, "寒露"),
    (10, 23, "霜降"),
    (11, 7, "立冬"),
    (11, 22, "小雪"),
    (12, 7, "大雪"),
    (12, 21, "冬至"),
];
fn solar_longitude(julian_day: f64) -> f64 {
    let t = (julian_day - 2_451_545.0) / 36_525.0;
    let l0 = (280.46646 + t * (36_000.769_83 + 0.0003032 * t)).rem_euclid(360.0);
    let m = (357.52911 + t * (35_999.050_29 - 0.0001537 * t)).to_radians();
    let center = m.sin() * (1.914602 - t * (0.004817 + 0.000014 * t))
        + (2.0 * m).sin() * (0.019993 - 0.000101 * t)
        + (3.0 * m).sin() * 0.000289;
    let omega = (125.04 - 1_934.136 * t).to_radians();
    (l0 + center - 0.00569 - 0.00478 * omega.sin()).rem_euclid(360.0)
}

fn solar_term_date(year: i32, index: usize) -> NaiveDate {
    let (month, day, _) = TERMS[index];
    let seed = NaiveDate::from_ymd_opt(year, month, day)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap()
        .and_utc();
    let mut jd = seed.timestamp() as f64 / 86_400.0 + 2_440_587.5;
    let target = (285.0 + 15.0 * index as f64).rem_euclid(360.0);
    for _ in 0..5 {
        let error = (solar_longitude(jd) - target + 180.0).rem_euclid(360.0) - 180.0;
        if error.abs() < 0.00001 {
            break;
        }
        // The Sun moves about 0.986 degrees per day around the ecliptic.
        jd -= error / 0.98564736;
    }
    let unix_seconds = ((jd - 2_440_587.5) * 86_400.0).round() as i64;
    let utc: DateTime<Utc> = DateTime::from_timestamp(unix_seconds, 0).unwrap();
    utc.with_timezone(&FixedOffset::east_opt(8 * 60 * 60).unwrap())
        .date_naive()
}

fn term_dates(year: i32) -> [NaiveDate; 24] {
    std::array::from_fn(|index| solar_term_date(year, index))
}

fn term_exact(dates: &[NaiveDate; 24], date: NaiveDate) -> Option<&'static str> {
    TERMS
        .iter()
        .enumerate()
        .find_map(|(index, (_, _, name))| (dates[index] == date).then_some(*name))
}
pub fn month_mood(month: u32) -> (&'static str, &'static str) {
    match month {
        1 => ("梅", "梅影初动"),
        2 => ("灯", "灯火照春"),
        3 => ("桃", "桃枝向暖"),
        4 => ("雨", "细雨入檐"),
        5 => ("荷", "荷风初起"),
        6 => ("蝉", "蝉声渐远"),
        7 => ("竹", "竹影清凉"),
        8 => ("桂", "桂香在途"),
        9 => ("雁", "雁字向南"),
        10 => ("菊", "菊色入秋"),
        11 => ("霜", "霜意渐深"),
        _ => ("雪", "雪落有声"),
    }
}
thread_local! {
    static MONTH_ART: [slint::Image; 12] = {
        [
            include_bytes!("../ui/month-01.svg").as_slice(),
            include_bytes!("../ui/month-02.svg").as_slice(),
            include_bytes!("../ui/month-03.svg").as_slice(),
            include_bytes!("../ui/month-04.svg").as_slice(),
            include_bytes!("../ui/month-05.svg").as_slice(),
            include_bytes!("../ui/month-06.svg").as_slice(),
            include_bytes!("../ui/month-07.svg").as_slice(),
            include_bytes!("../ui/month-08.svg").as_slice(),
            include_bytes!("../ui/month-09.svg").as_slice(),
            include_bytes!("../ui/month-10.svg").as_slice(),
            include_bytes!("../ui/month-11.svg").as_slice(),
            include_bytes!("../ui/month-12.svg").as_slice(),
        ]
        .map(|svg| slint::Image::load_from_svg_data(svg).expect("valid monthly illustration"))
    };
}
pub fn month_art(month: u32) -> slint::Image {
    MONTH_ART.with(|art| art[(month - 1) as usize].clone())
}
struct YearData {
    terms: [NaiveDate; 24],
    events: Vec<holidays::Event>,
}
thread_local! {
    // Keep two years so December's next-term lookup also reuses its data.
    static YEAR_CACHE: RefCell<Vec<(i32, Rc<YearData>)>> = const { RefCell::new(Vec::new()) };
}
fn year_data(year: i32) -> Rc<YearData> {
    YEAR_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((_, data)) = cache.iter().find(|(cached_year, _)| *cached_year == year) {
            return data.clone();
        }
        let data = Rc::new(YearData {
            terms: term_dates(year),
            events: holidays::events(year),
        });
        if cache.len() == 2 {
            cache.remove(0);
        }
        cache.push((year, data.clone()));
        data
    })
}
fn next_term(date: NaiveDate) -> (NaiveDate, &'static str) {
    for year in [date.year(), date.year() + 1] {
        let data = year_data(year);
        if let Some((index, day)) = data.terms.iter().enumerate().find(|(_, day)| **day > date) {
            return (*day, TERMS[index].2);
        }
    }
    unreachable!("every year has solar terms")
}
pub fn preview_days(year: i32, month: u32, selected: u32, today: NaiveDate) -> Vec<DayCell> {
    let data = year_data(year);
    let first = NaiveDate::from_ymd_opt(year, month, 1).expect("valid month");
    let start = first - Duration::days(first.weekday().num_days_from_monday() as i64);
    (0..42)
        .map(|offset| {
            let date = start + Duration::days(offset);
            let in_month = date.month() == month;
            let event = data.events.iter().find(|event| event.date == date);
            let term = term_exact(&data.terms, date);
            DayCell {
                day: date.day() as i32,
                in_month,
                selected: in_month && date.day() == selected,
                today: date == today,
                label: if in_month {
                    event.map(|e| e.name).or(term).unwrap_or("")
                } else {
                    ""
                }
                .into(),
                kind: if !in_month {
                    0
                } else if let Some(event) = event {
                    event.kind as i32
                } else {
                    i32::from(term.is_some())
                },
                workday: if in_month {
                    holidays::schedule(date).map_or(0, |s| s.badge)
                } else {
                    0
                },
                memo: in_month && memos::has(date),
            }
        })
        .collect()
}
fn selected_day(ui: &MainWindow) -> u32 {
    ui.get_days()
        .iter()
        .find(|d| d.selected)
        .map(|d| d.day as u32)
        .unwrap_or(1)
}
/// Populate both the live UI and offscreen previews through the same code path.
pub fn update_calendar(ui: &MainWindow, y: i32, m: u32, d: u32, today: NaiveDate) {
    let data = year_data(y);
    let next = if m == 12 {
        NaiveDate::from_ymd_opt(y + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(y, m + 1, 1).unwrap()
    };
    let day = d.min((next - Duration::days(1)).day()).max(1);
    let date = NaiveDate::from_ymd_opt(y, m, day).unwrap();
    let wd =
        ["一", "二", "三", "四", "五", "六", "日"][date.weekday().num_days_from_monday() as usize];
    ui.set_year(y);
    ui.set_month(m as i32);
    let (symbol, note) = month_mood(m);
    ui.set_month_symbol(symbol.into());
    ui.set_month_art(month_art(m));
    ui.set_selected_date(format!("{}月{}日 · 星期{}", m, day, wd).into());
    let events: Vec<_> = data
        .events
        .iter()
        .filter(|event| event.date == date)
        .collect();
    let term = term_exact(&data.terms, date);
    let schedule = holidays::schedule(date);
    ui.set_memo_text(memos::get(date).into());
    let mut titles: Vec<&str> = events.iter().map(|event| event.name).collect();
    if let Some(term) = term {
        if !titles.contains(&term) {
            titles.push(term);
        }
    }
    let title = if titles.is_empty() {
        schedule.map_or("寻常好日", |s| s.name).to_owned()
    } else {
        titles.join(" · ")
    };
    ui.set_focus_term(title.into());
    let mut details = Vec::new();
    if let Some(event) = events
        .iter()
        .find(|event| event.kind == holidays::Kind::Traditional)
    {
        details.push(event.note.to_owned());
    }
    if let Some(s) = schedule {
        if s.badge == 2 {
            details.push(format!("{}调休 · 今天补班", s.name));
        } else {
            details.push(format!(
                "{} · {}月{}日—{}月{}日（{}天）",
                s.name,
                s.start.month(),
                s.start.day(),
                s.end.month(),
                s.end.day(),
                (s.end - s.start).num_days() + 1
            ));
        }
    }
    let tomorrow = date + Duration::days(1);
    let tomorrow_event = year_data(tomorrow.year())
        .events
        .iter()
        .find(|event| event.date == tomorrow)
        .map(|event| event.name);
    let reminder = if memos::has(tomorrow) {
        format!("明天记得：{}", memos::get(tomorrow))
    } else if let Some(name) = tomorrow_event {
        format!("明天是{}，给自己留一点从容。", name)
    } else if let Some(s) = holidays::schedule(tomorrow) {
        if s.badge == 1 {
            format!("明天开始{}，愿你安排得轻松些。", s.name)
        } else {
            "明天需要补班，今晚早点准备。".to_owned()
        }
    } else {
        String::new()
    };
    ui.set_reminder(reminder.into());
    ui.set_month_note(
        if details.is_empty() {
            note.to_owned()
        } else {
            details.join("\n")
        }
        .into(),
    );
    let (upcoming, name) = next_term(date);
    ui.set_term_time(
        format!(
            "{}天后 · {} · {}月{}日",
            (upcoming - date).num_days(),
            name,
            upcoming.month(),
            upcoming.day()
        )
        .into(),
    );
    ui.set_days(ModelRc::new(VecModel::from(preview_days(y, m, day, today))));
    sync::request(y, ui.as_weak());
}
pub fn run() -> Result<(), slint::PlatformError> {
    #[cfg(not(target_os = "android"))]
    if let Some(home) = std::env::var_os("HOME") {
        let root = std::path::PathBuf::from(home).join(".weiwan-calendar");
        sync::initialize(root.join("holidays"));
        memos::initialize(root.join("memos"));
    }
    let ui = MainWindow::new()?;
    let today = Local::now().date_naive();
    update_calendar(&ui, today.year(), today.month(), today.day(), today);
    ui.on_glass(glass::render);
    sync::request(today.year() + 1, ui.as_weak());
    let refresh_timer = slint::Timer::default();
    refresh_timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_secs(3600),
        {
            let weak = ui.as_weak();
            move || {
                if let Some(ui) = weak.upgrade() {
                    let year = Local::now().year();
                    for year in [ui.get_year(), year, year + 1] {
                        sync::request(year, ui.as_weak());
                    }
                }
            }
        },
    );
    ui.on_change_month({
        let weak = ui.as_weak();
        move |delta| {
            if let Some(ui) = weak.upgrade() {
                let d = selected_day(&ui);
                let current =
                    NaiveDate::from_ymd_opt(ui.get_year(), ui.get_month() as u32, 1).unwrap();
                let next = if delta < 0 {
                    current - Duration::days(1)
                } else {
                    current + Duration::days(32)
                };
                update_calendar(&ui, next.year(), next.month(), d, Local::now().date_naive());
            }
        }
    });
    ui.on_select_day({
        let weak = ui.as_weak();
        move |index| {
            if let Some(ui) = weak.upgrade() {
                let cells = ui.get_days();
                if let Some(item) = cells.row_data(index as usize) {
                    if item.in_month {
                        update_calendar(
                            &ui,
                            ui.get_year(),
                            ui.get_month() as u32,
                            item.day as u32,
                            Local::now().date_naive(),
                        );
                    }
                }
            }
        }
    });
    ui.on_go_today({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                let today = Local::now().date_naive();
                update_calendar(&ui, today.year(), today.month(), today.day(), today);
            }
        }
    });
    ui.on_jump_term({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                let date = NaiveDate::from_ymd_opt(
                    ui.get_year(),
                    ui.get_month() as u32,
                    selected_day(&ui),
                )
                .unwrap();
                let (next, _) = next_term(date);
                update_calendar(
                    &ui,
                    next.year(),
                    next.month(),
                    next.day(),
                    Local::now().date_naive(),
                );
            }
        }
    });
    ui.on_save_memo({
        let weak = ui.as_weak();
        move |text| {
            if let Some(ui) = weak.upgrade() {
                let date = NaiveDate::from_ymd_opt(
                    ui.get_year(),
                    ui.get_month() as u32,
                    selected_day(&ui),
                )
                .unwrap();
                memos::set(date, text.as_str());
                update_calendar(
                    &ui,
                    date.year(),
                    date.month(),
                    date.day(),
                    Local::now().date_naive(),
                );
            }
        }
    });
    ui.run()
}
#[cfg(target_os = "android")]
fn register_xiaomi_fonts() {
    use std::path::Path;

    // HyperOS keeps its MiSans family in system/product font partitions and
    // selects Han glyph fallbacks through Xiaomi's fonts.xml overlay. Slint's
    // Android scanner does not consistently consume that OEM fallback chain,
    // so register the installed files directly before it initializes.
    let candidates = [
        "/system/fonts/MiSansVF.ttf",
        "/product/fonts/MiSansVF.ttf",
        "/system/fonts/MiSansL3.otf",
        "/product/fonts/MiSansL3.otf",
    ];
    let mi_sans_paths: Vec<std::path::PathBuf> = candidates
        .iter()
        .map(Path::new)
        .filter(|path| path.is_file())
        .map(Path::to_path_buf)
        .collect();
    let mut paths = mi_sans_paths.clone();

    if let Some(existing) = std::env::var_os("SLINT_FONT_PATH") {
        paths.extend(std::env::split_paths(&existing));
    }

    if !paths.is_empty() {
        if let Ok(font_paths) = std::env::join_paths(paths) {
            std::env::set_var("SLINT_FONT_PATH", font_paths);
        }
    }

    if mi_sans_paths.is_empty() {
        eprintln!("未完日历字体初始化：未找到 MiSans，使用 Android 系统字体回退");
    } else {
        eprintln!(
            "未完日历字体初始化：注册 {}",
            mi_sans_paths
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: slint::android::AndroidApp) {
    if let Some(path) = app.internal_data_path() {
        sync::initialize(path.join("holiday-cache"));
        memos::initialize(path.join("memos"));
    }
    register_xiaomi_fonts();
    slint::android::init(app).expect("Android backend");
    if let Err(e) = run() {
        eprintln!("{e}")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn solar_terms_keep_beijing_dates() {
        assert_eq!(TERMS.len(), 24);
        let dates = term_dates(2026);
        assert_eq!(
            term_exact(&dates, NaiveDate::from_ymd_opt(2026, 12, 22).unwrap()),
            Some("冬至")
        );
        assert_eq!(
            term_exact(&dates, NaiveDate::from_ymd_opt(2026, 12, 21).unwrap()),
            None
        );
        assert_eq!(dates[23].day(), 22);
        assert_eq!(dates[0], NaiveDate::from_ymd_opt(2026, 1, 5).unwrap());
        assert_eq!(term_dates(2027)[23].day(), 22);
    }
    #[test]
    fn calendar_is_monday_first() {
        let d = preview_days(2026, 12, 15, NaiveDate::from_ymd_opt(2026, 12, 15).unwrap());
        assert_eq!(d[0].day, 30);
        assert!(!d[0].today);
        assert!(d.iter().any(|x| x.today));
    }
    #[test]
    fn grid_exposes_holidays_and_official_badges() {
        let today = NaiveDate::from_ymd_opt(2026, 2, 17).unwrap();
        let cells = preview_days(2026, 2, 17, today);
        assert_eq!(cells.len(), 42);
        let day = |n| cells.iter().find(|c| c.in_month && c.day == n).unwrap();
        assert_eq!(day(17).label, "春节");
        assert_eq!(day(17).kind, 2);
        assert_eq!(day(17).workday, 1);
        assert!(day(17).today && day(17).selected);
        assert_eq!(day(14).workday, 2);
        assert_eq!(day(28).workday, 2);
        assert_eq!(day(24).workday, 0);
        assert!(cells
            .iter()
            .filter(|c| !c.in_month)
            .all(|c| c.label.is_empty() && c.workday == 0));
        let december = preview_days(2026, 12, 25, today);
        let christmas = december.iter().find(|c| c.in_month && c.day == 25).unwrap();
        assert_eq!(christmas.label, "圣诞节");
        assert_eq!(christmas.kind, 3);
        assert_eq!(christmas.workday, 0);
        let unsupported = preview_days(2028, 2, 1, today);
        assert!(unsupported.iter().all(|c| c.workday == 0));
    }
    #[test]
    fn same_year_selections_reuse_annual_data_and_terms_cross_years() {
        let first = year_data(2026);
        assert!(Rc::ptr_eq(&first, &year_data(2026)));
        assert!(!Rc::ptr_eq(&first, &year_data(2027)));
        let (day, name) = next_term(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
        assert_eq!(day, NaiveDate::from_ymd_opt(2027, 1, 5).unwrap());
        assert_eq!(name, "小寒");
    }
}
