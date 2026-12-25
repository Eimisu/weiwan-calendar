//! Silent, bounded updates from the State Council's own search and notices.
use chrono::{Datelike, NaiveDate};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Mutex, OnceLock},
    time::{Duration as Timeout, Instant},
};

#[derive(Clone, Debug)]
struct Break {
    start: NaiveDate,
    end: NaiveDate,
    work: Vec<NaiveDate>,
    name: &'static str,
}
#[derive(Serialize, Deserialize)]
struct CachedNotice {
    year: i32,
    url: String,
    html: String,
}
static DIRECTORY: OnceLock<PathBuf> = OnceLock::new();
static DATA: Mutex<BTreeMap<i32, Vec<Break>>> = Mutex::new(BTreeMap::new());
static CHECKED: Mutex<BTreeMap<i32, Instant>> = Mutex::new(BTreeMap::new());
const INTERVAL: Timeout = Timeout::from_secs(6 * 60 * 60);
const LIMIT: usize = 512_000;

pub fn initialize(directory: PathBuf) {
    let _ = DIRECTORY.set(directory.clone());
    let Ok(files) = std::fs::read_dir(directory) else {
        return;
    };
    for file in files.flatten().take(250) {
        let path = file.path();
        if path.extension().is_none_or(|s| s != "json")
            || file.metadata().map_or(true, |m| m.len() > LIMIT as u64)
        {
            continue;
        }
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let Ok(cached) = serde_json::from_slice::<CachedNotice>(&bytes) else {
            continue;
        };
        if !official_url(&cached.url) {
            continue;
        }
        if let Some(breaks) = parse_notice(cached.year, &cached.html) {
            DATA.lock().unwrap().insert(cached.year, breaks);
        }
    }
}

pub fn schedule(day: NaiveDate) -> Option<crate::holidays::Schedule> {
    let data = DATA.lock().unwrap();
    for holiday in data.get(&day.year())? {
        let badge = if (holiday.start..=holiday.end).contains(&day) {
            1
        } else if holiday.work.contains(&day) {
            2
        } else {
            continue;
        };
        return Some(crate::holidays::Schedule {
            badge,
            name: holiday.name,
            start: holiday.start,
            end: holiday.end,
        });
    }
    None
}
pub fn has_year(year: i32) -> bool {
    DATA.lock().unwrap().contains_key(&year)
}

fn official_url(url: &str) -> bool {
    url.starts_with("https://www.gov.cn/zhengce/")
        && !url.contains(['?', '#', '@', '\\'])
        && url.ends_with(".htm")
}
fn text(html: &str) -> String {
    let tags = Regex::new("<[^>]*>").unwrap();
    tags.replace_all(html, "")
        .replace("&nbsp;", "")
        .replace("&#32;", "")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect()
}
fn parse_notice(year: i32, html: &str) -> Option<Vec<Break>> {
    if !(1901..=2100).contains(&year) || html.len() > LIMIT {
        return None;
    }
    let article = html.find("id=\"UCAP-CONTENT\"").map_or(html, |start| {
        let tail = &html[start..];
        &tail[..tail.find("</td>").unwrap_or(tail.len())]
    });
    let body = text(article);
    if !body.contains(&format!("国务院办公厅关于{year}年部分节假日安排的通知")) {
        return None;
    }
    let sections = Regex::new("[一二三四五六七八九十]+、((?:元旦|春节|清明节|劳动节|端午节|中秋节|国庆节)(?:、(?:中秋节|国庆节))?)：").ok()?;
    let date_re = Regex::new(r"([0-9]{1,2})月([0-9]{1,2})日").ok()?;
    let until = Regex::new(r"至(?:([0-9]{1,2})月)?([0-9]{1,2})日").ok()?;
    let duration = Regex::new(r"(?:共|放假)([0-9]{1,2})天").ok()?;
    let mut result = Vec::new();
    let parts: Vec<_> = sections.captures_iter(&body).collect();
    for (index, captures) in parts.iter().enumerate() {
        let heading = &captures[1];
        let content = &body[captures.get(0)?.end()
            ..parts
                .get(index + 1)
                .map_or(body.len(), |c| c.get(0).unwrap().start())];
        let name = if heading.contains("春节") {
            "春节假期"
        } else if heading.contains("清明") {
            "清明假期"
        } else if heading.contains("端午") {
            "端午假期"
        } else if heading.contains("中秋") {
            if heading == "中秋节" {
                "中秋假期"
            } else {
                "中秋合并假期"
            }
        } else {
            continue;
        };
        if heading.len() > 35 {
            continue;
        }
        let (rest, after) = content.split_once('。')?;
        if !rest.contains("放假") {
            return None;
        }
        let first = date_re.captures(rest)?;
        let month = first[1].parse::<u32>().ok()?;
        let start = NaiveDate::from_ymd_opt(year, month, first[2].parse().ok()?)?;
        let end = if let Some(last) = until.captures(rest) {
            NaiveDate::from_ymd_opt(
                year,
                last.get(1)
                    .map_or(Some(month), |m| m.as_str().parse().ok())?,
                last[2].parse().ok()?,
            )?
        } else {
            start
        };
        if !(0..=14).contains(&(end - start).num_days()) {
            return None;
        }
        let count = duration.captures(rest)?[1].parse::<i64>().ok()?;
        if count != (end - start).num_days() + 1 {
            return None;
        }
        let mut work = Vec::new();
        if let Some((before, _)) = after.split_once("上班") {
            if before.len() > 160 {
                return None;
            }
            for captures in date_re.captures_iter(before) {
                let day = NaiveDate::from_ymd_opt(
                    year,
                    captures[1].parse().ok()?,
                    captures[2].parse().ok()?,
                )?;
                if (start..=end).contains(&day) || (day - start).num_days().abs() > 40 {
                    return None;
                }
                work.push(day);
            }
            if work.is_empty() || work.len() > 4 {
                return None;
            }
        }
        if result.iter().any(|b: &Break| b.name == name) {
            continue;
        }
        result.push(Break {
            start,
            end,
            work,
            name,
        });
    }
    // Accept a complete annual notice only, never partial search snippets.
    if result.len() != 4 {
        return None;
    }
    result.sort_by_key(|b| b.start);
    if result.windows(2).any(|p| p[0].end >= p[1].start) {
        return None;
    }
    Some(result)
}

fn fetch(agent: &ureq::Agent, url: &str) -> Option<String> {
    let mut response = agent.get(url).call().ok()?;
    response
        .body_mut()
        .with_config()
        .limit(LIMIT as u64)
        .read_to_string()
        .ok()
}
fn refresh(year: i32) -> Option<()> {
    let directory = DIRECTORY.get()?;
    let path = directory.join(format!("{year}.json"));
    if path
        .metadata()
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age < INTERVAL)
        && has_year(year)
    {
        return None;
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .timeout_global(Some(Timeout::from_secs(18)))
        .user_agent("WeiwanCalendar/0.2")
        .build()
        .into();
    let query = format!("{year}年部分节假日安排");
    let encoded: String = query
        .as_bytes()
        .iter()
        .map(|b| format!("%{b:02X}"))
        .collect();
    let search = fetch(&agent, &format!("https://sousuo.www.gov.cn/search-gov/data?t=zhengcelibrary&q={encoded}&searchfield=title&sort=pubtime&p=1&n=10"))?;
    let json: serde_json::Value = serde_json::from_str(&search).ok()?;
    let results = json
        .pointer("/searchVO/catMap/gongwen/listVO")?
        .as_array()?;
    for item in results.iter().take(10) {
        let title = text(item.get("title")?.as_str()?);
        if title != format!("国务院办公厅关于{year}年部分节假日安排的通知") {
            continue;
        }
        let url = item.get("url")?.as_str()?;
        if !official_url(url) {
            continue;
        }
        let html = fetch(&agent, url)?;
        let breaks = parse_notice(year, &html)?;
        let cached = CachedNotice {
            year,
            url: url.to_owned(),
            html,
        };
        let bytes = serde_json::to_vec(&cached).ok()?;
        std::fs::create_dir_all(directory).ok()?;
        let temp = path.with_extension("tmp");
        std::fs::write(&temp, bytes).ok()?;
        std::fs::rename(temp, &path).ok()?;
        DATA.lock().unwrap().insert(year, breaks);
        return Some(());
    }
    None
}

pub fn request(year: i32, weak: slint::Weak<crate::MainWindow>) {
    if DIRECTORY.get().is_none() || !(1901..=2100).contains(&year) {
        return;
    }
    {
        let mut checked = CHECKED.lock().unwrap();
        if checked.get(&year).is_some_and(|t| t.elapsed() < INTERVAL) {
            return;
        }
        checked.insert(year, Instant::now());
    }
    let _ = std::thread::Builder::new()
        .name("calendar-update".into())
        .spawn(move || {
            if refresh(year).is_some() {
                let _ = weak.upgrade_in_event_loop(|ui| {
                    let today = chrono::Local::now().date_naive();
                    crate::update_calendar(
                        &ui,
                        ui.get_year(),
                        ui.get_month() as u32,
                        crate::selected_day(&ui),
                        today,
                    );
                });
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn official_notices_parse_to_the_bundled_schedule() {
        for (year, html) in [
            (2025, include_str!("../data/tests/2025.html")),
            (2026, include_str!("../data/tests/2026.html")),
            (2027, include_str!("../data/tests/2027.html")),
        ] {
            let parsed =
                parse_notice(year, html).unwrap_or_else(|| panic!("failed parsing {year}"));
            assert_eq!(parsed.len(), 4);
            for holiday in parsed {
                let mut day = holiday.start;
                while day <= holiday.end {
                    assert_eq!(crate::holidays::schedule(day).unwrap().badge, 1, "{day}");
                    day += chrono::Duration::days(1);
                }
                for day in holiday.work {
                    assert_eq!(crate::holidays::schedule(day).unwrap().badge, 2, "{day}");
                }
            }
        }
    }
    #[test]
    fn untrusted_or_incomplete_content_is_rejected() {
        assert!(!official_url(
            "https://www.gov.cn.evil.test/zhengce/fake.htm"
        ));
        assert!(!official_url("http://www.gov.cn/zhengce/fake.htm"));
        assert!(!official_url("https://www.gov.cn/zhengce/@other.htm"));
        assert!(parse_notice(2028, include_str!("../data/tests/2027.html")).is_none());
        assert!(parse_notice(2027, "春节放假").is_none());
        let corrupt = include_str!("../data/tests/2027.html").replace("2月5日", "2月35日");
        assert!(parse_notice(2027, &corrupt).is_none());
    }
    #[test]
    #[ignore = "contacts the State Council's HTTPS service"]
    fn live_official_update_and_cache() {
        let directory = std::env::temp_dir().join(format!("weiwan-sync-{}", std::process::id()));
        initialize(directory.clone());
        assert!(refresh(2027).is_some());
        assert!(directory.join("2027.json").exists());
        DATA.lock().unwrap().clear();
        initialize(directory.clone());
        assert_eq!(
            schedule(NaiveDate::from_ymd_opt(2027, 1, 31).unwrap())
                .unwrap()
                .badge,
            2
        );
        assert!(refresh(2027).is_none()); // A fresh cache avoids another request.
        std::fs::remove_dir_all(directory).unwrap();
    }
}
