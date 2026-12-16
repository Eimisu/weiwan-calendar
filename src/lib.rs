use chrono::{DateTime, Datelike, Duration, FixedOffset, Local, NaiveDate, Utc, Weekday};
use slint::{Model, ModelRc, VecModel};
slint::include_modules!();
pub mod glass;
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
    let l0 = (280.46646 + t * (36_000.76983 + 0.0003032 * t)).rem_euclid(360.0);
    let m = (357.52911 + t * (35_999.05029 - 0.0001537 * t)).to_radians();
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

fn terms_month(dates: &[NaiveDate; 24], month: u32) -> Vec<(NaiveDate, &'static str)> {
    TERMS
        .iter()
        .enumerate()
        .filter_map(|(i, (_, _, name))| (dates[i].month() == month).then_some((dates[i], *name)))
        .collect()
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
pub fn preview_days(year: i32, month: u32, selected: u32, today: NaiveDate) -> Vec<DayCell> {
    let terms = term_dates(year);
    let first = NaiveDate::from_ymd_opt(year, month, 1).expect("valid month");
    let start = first - Duration::days(first.weekday().num_days_from_monday() as i64);
    (0..42)
        .map(|offset| {
            let date = start + Duration::days(offset);
            DayCell {
                day: date.day() as i32,
                in_month: date.month() == month,
                selected: date.month() == month && date.day() == selected,
                today: date == today,
                solar_term: if date.month() == month {
                    term_exact(&terms, date).unwrap_or("").into()
                } else {
                    String::new().into()
                },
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
fn update(ui: &MainWindow, y: i32, m: u32, d: u32, today: NaiveDate) {
    let terms = term_dates(y);
    let next = if m == 12 {
        NaiveDate::from_ymd_opt(y + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(y, m + 1, 1).unwrap()
    };
    let day = d.min((next - Duration::days(1)).day());
    let date = NaiveDate::from_ymd_opt(y, m, day).unwrap();
    let wd = match date.weekday() {
        Weekday::Mon => "一",
        Weekday::Tue => "二",
        Weekday::Wed => "三",
        Weekday::Thu => "四",
        Weekday::Fri => "五",
        Weekday::Sat => "六",
        Weekday::Sun => "日",
    };
    ui.set_year(y);
    ui.set_month(m as i32);
    let (symbol, note) = month_mood(m);
    ui.set_month_symbol(symbol.into());
    ui.set_month_note(note.into());
    ui.set_month_art(month_art(m));
    ui.set_selected_date(format!("{}月{}日 · 星期{}", m, day, wd).into());
    let month_terms = terms_month(&terms, m);
    if let Some(name) = term_exact(&terms, date) {
        ui.set_focus_term(name.into());
        ui.set_term_time(if name == "冬至" && y == 2026 {
            "12月22日 · 北京时间".into()
        } else {
            "今日交节".into()
        });
    } else {
        ui.set_focus_term("节气".into());
        let upcoming = month_terms.iter().find(|(term_date, _)| *term_date > date);
        if let Some((term_date, name)) = upcoming {
            ui.set_term_time(
                format!(
                    "{}天后 · {} · {}月{}",
                    (*term_date - date).num_days(),
                    name,
                    m,
                    term_date.day()
                )
                .into(),
            )
        } else {
            ui.set_term_time("看一眼本月节气".into())
        }
    }
    ui.set_days(ModelRc::new(VecModel::from(preview_days(y, m, day, today))));
}
pub fn run() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    ui.set_show_cover(true);
    let today = Local::now().date_naive();
    update(&ui, today.year(), today.month(), today.day(), today);
    ui.on_glass(glass::render);
    ui.on_open_calendar({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_show_cover(false);
            }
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
                update(&ui, next.year(), next.month(), d, today);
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
                        update(
                            &ui,
                            ui.get_year(),
                            ui.get_month() as u32,
                            item.day as u32,
                            today,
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
                update(&ui, today.year(), today.month(), today.day(), today);
            }
        }
    });
    ui.on_jump_term({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                let mut base = NaiveDate::from_ymd_opt(
                    ui.get_year(),
                    ui.get_month() as u32,
                    selected_day(&ui),
                )
                .unwrap();
                for _ in 0..24 {
                    let annual_terms = term_dates(base.year());
                    let upcoming = TERMS
                        .iter()
                        .enumerate()
                        .find(|(i, _)| annual_terms[*i] > base);
                    if let Some((index, _)) = upcoming {
                        let term = annual_terms[index];
                        update(&ui, term.year(), term.month(), term.day(), today);
                        return;
                    }
                    base = NaiveDate::from_ymd_opt(base.year(), base.month(), 1).unwrap()
                        + Duration::days(32);
                }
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
    fn only_celestial_season_markers_are_listed() {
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
        assert!(d[0].today == false);
        assert!(d.iter().any(|x| x.today));
    }
}
