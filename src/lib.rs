use chrono::{DateTime, Datelike, Duration, FixedOffset, Local, NaiveDate, Timelike, Utc};
use slint::{Model, ModelRc, VecModel};
slint::include_modules!();
mod appearance;
pub mod glass;
mod holidays;
mod memos;
mod sync;
use std::{cell::RefCell, path::PathBuf, rc::Rc};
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
const MONTH_NOTES: [&str; 12] = [
    "梅影初动",
    "灯火照春",
    "桃枝向暖",
    "细雨入檐",
    "荷风初起",
    "蝉声渐远",
    "竹影清凉",
    "桂香在途",
    "雁字向南",
    "菊色入秋",
    "霜意渐深",
    "雪落有声",
];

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
// A scene begins on the civil date of its solar term, including the
// winter-solstice scene that spans New Year until the start of spring.
fn active_term(dates: &[NaiveDate; 24], date: NaiveDate) -> usize {
    (dates.partition_point(|day| *day <= date) + 23) % 24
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
// The narrowest layout has space for two short lines beside the scene.
// Never abbreviate a cross-month span or lose a coinciding holiday.
fn day_note(
    month: u32,
    title: &str,
    tradition: Option<&str>,
    schedule: Option<holidays::Schedule>,
) -> String {
    let Some(s) = schedule else {
        return tradition
            .unwrap_or(MONTH_NOTES[(month - 1) as usize])
            .to_owned();
    };
    if s.badge == 2 {
        return format!("{}调休 · 今天补班", s.name);
    }
    let days = (s.end - s.start).num_days() + 1;
    let start = format!("{}月{}日", s.start.month(), s.start.day());
    let period = if days == 1 {
        format!("{start} · 休1天")
    } else if s.start.month() == s.end.month() {
        format!("{start}—{}日 · {days}天", s.end.day())
    } else {
        format!("{start}—{}月{}日 · {days}天", s.end.month(), s.end.day())
    };
    match tradition {
        Some(note) if s.name.starts_with(title.trim_end_matches('节')) => {
            format!("{note}\n{period}")
        }
        Some(note) => format!("{} · {note}\n{period}", s.name),
        None if title == s.name => period,
        None => format!("{}\n{period}", s.name),
    }
}

fn next_day_reminder(date: NaiveDate) -> String {
    let tomorrow = date + Duration::days(1);
    if memos::has(tomorrow) {
        return format!("明天记得：{}", memos::get(tomorrow));
    }
    let tomorrow_event = year_data(tomorrow.year())
        .events
        .iter()
        .find(|event| event.date == tomorrow)
        .map(|event| event.name);
    match (tomorrow_event, holidays::schedule(tomorrow)) {
        (Some(name), Some(s)) if s.badge == 2 => format!("明天是{name}，需要补班。"),
        (Some(name), _) => format!("明天是{name}，给自己留一点从容。"),
        (None, Some(s)) if s.badge == 2 => "明天需要补班，今晚早点准备。".to_owned(),
        (None, Some(s)) if s.start == tomorrow => {
            format!("明天开始{}，愿你安排得轻松些。", s.name)
        }
        (None, Some(s)) if s.end == tomorrow => format!("明天是{}最后一天。", s.name),
        (None, Some(s)) => format!(
            "明天是{}第{}天。",
            s.name,
            (tomorrow - s.start).num_days() + 1
        ),
        (None, None) => String::new(),
    }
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
    let previous_year = ui.get_year();
    ui.set_today_date(today.into());
    ui.set_year(y);
    ui.set_month(m as i32);
    ui.set_selected_date(format!("{}月{}日 · 星期{}", m, day, wd).into());
    let events: Vec<_> = data
        .events
        .iter()
        .filter(|event| event.date == date)
        .collect();
    let term = term_exact(&data.terms, date);
    let schedule = holidays::schedule(date);
    ui.invoke_show_term(active_term(&data.terms, date) as i32);
    // A background holiday refresh must not replace a draft on the same day.
    let memo_date = date.to_string();
    if ui.get_memo_date() != memo_date.as_str() {
        ui.set_memo_date(memo_date.into());
        ui.set_memo_text(memos::get(date).into());
    }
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
    let tradition = events
        .iter()
        .find(|event| event.kind == holidays::Kind::Traditional)
        .map(|event| event.note);
    ui.set_month_note(day_note(m, &title, tradition, schedule).into());
    ui.set_focus_term(title.into());
    ui.set_reminder(next_day_reminder(date).into());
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
    if previous_year != 0 && previous_year != y {
        sync::request(y, ui.as_weak());
    }
}

impl From<NaiveDate> for CalendarDate {
    fn from(date: NaiveDate) -> Self {
        Self {
            year: date.year(),
            month: date.month() as i32,
            day: date.day() as i32,
        }
    }
}

fn refresh_calendar(ui: &MainWindow, today: NaiveDate) {
    update_calendar(
        ui,
        ui.get_year(),
        ui.get_month() as u32,
        selected_day(ui),
        today,
    );
}

// Midnight, a timezone change or resuming the app must not navigate away
// from the date being viewed or discard the active memo draft.
fn refresh_today(ui: &MainWindow, today: NaiveDate) {
    if ui.get_today_date() != CalendarDate::from(today) {
        refresh_calendar(ui, today);
    }
}

fn schedule_date_check(ui: &MainWindow) {
    let now = Local::now();
    // Re-align to the next local minute even when a timer fired late.
    let millis = (60 - now.second()) * 1000 - now.timestamp_subsec_millis().min(999);
    let weak = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(millis.into()), move || {
        if let Some(ui) = weak.upgrade() {
            refresh_today(&ui, Local::now().date_naive());
            schedule_date_check(&ui);
        }
    });
}

fn schedule_holidays(ui: &MainWindow, delay: std::time::Duration) {
    let weak = ui.as_weak();
    slint::Timer::single_shot(delay, move || {
        if let Some(ui) = weak.upgrade() {
            let year = Local::now().year();
            for year in [ui.get_year(), year, year + 1] {
                sync::request(year, ui.as_weak());
            }
            schedule_holidays(&ui, std::time::Duration::from_secs(3600));
        }
    });
}

#[cfg(not(target_os = "android"))]
pub fn run() -> Result<(), slint::PlatformError> {
    let root = std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".weiwan-calendar"));
    run_with_storage(MainWindow::new()?, root, "holidays", false)
}

fn run_with_storage(
    ui: MainWindow,
    root: Option<PathBuf>,
    holiday_cache: &str,
    initial_wide: bool,
) -> Result<(), slint::PlatformError> {
    if let Some(directory) = root {
        sync::initialize(directory.join(holiday_cache));
        memos::initialize(directory.join("memos"));
        appearance::install(&ui, &directory);
    }
    ui.on_clock_seconds(|| Local::now().num_seconds_from_midnight() as i32);
    let today = Local::now().date_naive();
    update_calendar(&ui, today.year(), today.month(), today.day(), today);
    glass::install(&ui, initial_wide);
    schedule_date_check(&ui);
    ui.set_effects_ready(false);
    let weak = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(160), move || {
        if let Some(ui) = weak.upgrade() {
            ui.set_effects_ready(true);
            schedule_holidays(&ui, std::time::Duration::ZERO);
        }
    });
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
                ui.set_memo_text(memos::get(date).into());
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
    let directory = app.internal_data_path();
    register_xiaomi_fonts();
    use slint::android::android_activity::{MainEvent, PollEvent};
    let config = app.config();
    let width = config.screen_width_dp().unwrap_or_default();
    let wide = width >= 560 && width > config.screen_height_dp().unwrap_or_default();
    let window = Rc::new(std::cell::OnceCell::<slint::Weak<MainWindow>>::new());
    let focus_window = window.clone();
    slint::android::init_with_event_listener(app, move |event| {
        if matches!(event, PollEvent::Main(MainEvent::GainedFocus)) {
            if let Some(ui) = focus_window.get().and_then(slint::Weak::upgrade) {
                refresh_today(&ui, Local::now().date_naive());
            }
        }
    })
    .expect("Android backend");
    let result = MainWindow::new().and_then(|ui| {
        let _ = window.set(ui.as_weak());
        run_with_storage(ui, directory, "holiday-cache", wide)
    });
    if let Err(e) = result {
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
    fn weather_follows_term_boundaries_and_wraps_at_new_year() {
        let dates = term_dates(2026);
        assert_eq!(
            active_term(&dates, NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()),
            23
        );
        for (i, date) in dates.iter().enumerate() {
            assert_eq!(active_term(&dates, *date), i);
            assert_eq!(
                active_term(&dates, *date - Duration::days(1)),
                (i + 23) % 24
            );
        }
    }
    #[test]
    fn reminder_distinguishes_the_start_of_a_break_from_its_middle() {
        let reminder = |day| next_day_reminder(NaiveDate::from_ymd_opt(2026, 2, day).unwrap());
        assert_eq!(reminder(13), "明天是情人节，需要补班。");
        assert!(reminder(14).contains("明天开始春节假期"));
        assert!(reminder(16).contains("明天是春节"));
        assert_eq!(reminder(17), "明天是春节假期第4天。");
        assert_eq!(reminder(22), "明天是春节假期最后一天。");
        assert!(reminder(23).is_empty());
    }

    #[test]
    fn local_midnight_updates_today_without_moving_the_selection_or_losing_a_draft() {
        use slint::platform::{software_renderer::MinimalSoftwareWindow, Platform, WindowAdapter};
        struct TestPlatform;
        impl Platform for TestPlatform {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(MinimalSoftwareWindow::new(Default::default()))
            }
        }
        slint::platform::set_platform(Box::new(TestPlatform)).unwrap();
        let ui = MainWindow::new().unwrap();
        let dec31 = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        let jan1 = dec31 + Duration::days(1);
        update_calendar(&ui, 2026, 12, 12, dec31);
        assert!(ui.get_show_today_date());
        assert_eq!(ui.get_today_date(), CalendarDate::from(dec31));
        let marked = || ui.get_days().iter().find(|day| day.today).unwrap();
        assert_eq!(marked().day, 31);
        ui.set_memo_text("尚未保存".into());
        ui.set_show_today_date(false);
        refresh_today(&ui, jan1);
        assert_eq!(ui.get_today_date(), CalendarDate::from(jan1));
        assert_eq!((marked().day, marked().in_month), (1, false));
        assert_eq!(
            (ui.get_year(), ui.get_month(), selected_day(&ui)),
            (2026, 12, 12)
        );
        assert_eq!(ui.get_memo_text(), "尚未保存");
        assert!(!ui.get_show_today_date());
        update_calendar(&ui, 2027, 2, 15, jan1);
        assert_eq!(ui.get_today_date(), CalendarDate::from(jan1));
        assert!(!ui.get_days().iter().any(|day| day.today));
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
