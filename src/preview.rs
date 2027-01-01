use slint::platform::{software_renderer::MinimalSoftwareWindow, Platform, WindowAdapter};
use std::rc::Rc;
use std::time::Instant;
struct PreviewPlatform {
    window: Rc<MinimalSoftwareWindow>,
    started: Instant,
}
impl Platform for PreviewPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }
    fn duration_since_start(&self) -> std::time::Duration {
        self.started.elapsed()
    }
}
fn main() {
    let wide = std::env::args().any(|s| s == "--wide");
    let phone_landscape = std::env::args().any(|s| s == "--phone-landscape");
    let args: Vec<_> = std::env::args().collect();
    let option = |name: &str| args.windows(2).find(|p| p[0] == name).map(|p| p[1].clone());
    let date = option("--date")
        .map(|value| {
            chrono::NaiveDate::parse_from_str(&value, "%Y-%m-%d").expect("--date YYYY-MM-DD")
        })
        .unwrap_or_else(|| chrono::NaiveDate::from_ymd_opt(2026, 12, 25).unwrap());
    let window = MinimalSoftwareWindow::new(Default::default());
    let size = if let Some(dimensions) = option("--size") {
        let (width, height) = dimensions.split_once('x').expect("--size WIDTHxHEIGHT");
        (width.parse().unwrap(), height.parse().unwrap())
    } else if phone_landscape {
        (1200, 540)
    } else if wide {
        (1920, 1358)
    } else {
        (540, 1200)
    };
    window.set_size(slint::PhysicalSize::new(size.0, size.1));
    slint::platform::set_platform(Box::new(PreviewPlatform {
        window: window.clone(),
        started: Instant::now(),
    }))
    .unwrap();
    let ui = weiwan_calendar::MainWindow::new().unwrap();
    ui.on_clock_seconds(|| 10 * 3600 + 10 * 60 + 35);
    ui.set_colorful(args.iter().any(|s| s == "--colorful"));
    ui.set_show_today_date(!args.iter().any(|s| s == "--hide-today-date"));
    let today = option("--today")
        .map(|value| {
            chrono::NaiveDate::parse_from_str(&value, "%Y-%m-%d").expect("--today YYYY-MM-DD")
        })
        .unwrap_or(date);
    use chrono::Datelike;
    weiwan_calendar::update_calendar(&ui, date.year(), date.month(), date.day(), today);
    weiwan_calendar::glass::install(&ui, size.0 >= 560 && size.0 > size.1);
    let mut out = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(size.0, size.1);
    slint::platform::update_timers_and_animations();
    window.draw_if_needed(|r| {
        r.render(out.make_mut_slice(), size.0 as usize);
    });
    let im = image::RgbImage::from_raw(out.width(), out.height(), out.as_bytes().to_vec()).unwrap();
    let output = option("--output").unwrap_or_else(|| {
        if phone_landscape {
            "previews/redmi-k80-pro-landscape.png"
        } else if wide {
            "previews/oppo-pad-4-pro.png"
        } else {
            "previews/redmi-k80-pro.png"
        }
        .to_owned()
    });
    im.save(output).unwrap();
}
