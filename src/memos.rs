//! Small, private memo storage for dates selected in the calendar.
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

const FILE_NAME: &str = "memos.json";
const MAX_MEMO_CHARS: usize = 180;
static DIRECTORY: OnceLock<PathBuf> = OnceLock::new();
static MEMOS: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

#[derive(Serialize, Deserialize, Default)]
struct MemoFile(BTreeMap<String, String>);

pub fn initialize(directory: PathBuf) {
    let _ = DIRECTORY.set(directory.clone());
    let Ok(bytes) = std::fs::read(directory.join(FILE_NAME)) else {
        return;
    };
    let Ok(file) = serde_json::from_slice::<MemoFile>(&bytes) else {
        return;
    };
    let mut memos = MEMOS.lock().unwrap();
    for (date, memo) in file.0 {
        if NaiveDate::parse_from_str(&date, "%Y-%m-%d").is_ok() && !memo.is_empty() {
            memos.insert(date, memo.chars().take(MAX_MEMO_CHARS).collect());
        }
    }
}

pub fn get(date: NaiveDate) -> String {
    MEMOS
        .lock()
        .unwrap()
        .get(&date.to_string())
        .cloned()
        .unwrap_or_default()
}

pub fn has(date: NaiveDate) -> bool {
    MEMOS.lock().unwrap().contains_key(&date.to_string())
}

pub fn set(date: NaiveDate, text: &str) {
    let key = date.to_string();
    let value: String = text.trim().chars().take(MAX_MEMO_CHARS).collect();
    let mut memos = MEMOS.lock().unwrap();
    if value.is_empty() {
        memos.remove(&key);
    } else {
        memos.insert(key, value);
    }
    persist_locked(&memos);
}

fn persist_locked(memos: &BTreeMap<String, String>) {
    let Some(directory) = DIRECTORY.get() else {
        return;
    };
    if std::fs::create_dir_all(directory).is_err() {
        return;
    }
    let path = directory.join(FILE_NAME);
    let temp = path.with_extension("tmp");
    let Ok(bytes) = serde_json::to_vec(&MemoFile(memos.clone())) else {
        return;
    };
    if std::fs::write(&temp, bytes).is_ok() {
        let _ = std::fs::rename(temp, path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memo_is_trimmed_and_can_be_cleared() {
        let day = NaiveDate::from_ymd_opt(2099, 12, 31).unwrap();
        set(day, "  留一点时间给自己  ");
        assert_eq!(get(day), "留一点时间给自己");
        assert!(has(day));
        set(day, "   ");
        assert!(!has(day));
    }
}
