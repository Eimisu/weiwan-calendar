//! Display preferences share one small file, including the old color/light setting.
use crate::MainWindow;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Appearance {
    colorful: bool,
    show_today_date: bool,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            colorful: false,
            show_today_date: true,
        }
    }
}

impl Appearance {
    fn read(path: &Path) -> Self {
        let Ok(bytes) = fs::read(path) else {
            return Self::default();
        };
        match bytes.as_slice() {
            b"color" => Self {
                colorful: true,
                ..Self::default()
            },
            b"light" => Self::default(),
            _ => serde_json::from_slice(&bytes).unwrap_or_default(),
        }
    }

    fn save(&self, path: &Path) -> std::io::Result<()> {
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec(self)?)?;
        fs::rename(tmp, path)
    }
}

pub fn install(ui: &MainWindow, directory: &Path) {
    let path = directory.join("appearance");
    let settings = Appearance::read(&path);
    ui.set_colorful(settings.colorful);
    ui.set_show_today_date(settings.show_today_date);
    ui.on_remember_appearance(move |colorful, show_today_date| {
        let settings = Appearance {
            colorful,
            show_today_date,
        };
        if let Err(e) =
            fs::create_dir_all(path.parent().unwrap()).and_then(|()| settings.save(&path))
        {
            eprintln!("无法保存显示设置：{e}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_setting_survives_style_changes_and_reads_old_preferences() {
        let path = std::env::temp_dir().join(format!("weiwan-appearance-{}", std::process::id()));
        for old in ["light", "color", "{broken"] {
            fs::write(&path, old).unwrap();
            let settings = Appearance::read(&path);
            assert_eq!(settings.colorful, old == "color");
            assert!(settings.show_today_date);
        }
        for colorful in [true, false] {
            let settings = Appearance {
                colorful,
                show_today_date: false,
            };
            settings.save(&path).unwrap();
            assert_eq!(Appearance::read(&path), settings);
        }
        fs::remove_file(&path).unwrap();
    }
}
