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
    let cover = std::env::args().any(|s| s == "--cover");
    let window = MinimalSoftwareWindow::new(Default::default());
    let size = if phone_landscape {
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
    ui.set_show_cover(cover);
    ui.on_glass(weiwan_calendar::glass::render);
    let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
    let days = weiwan_calendar::preview_days(2026, 12, 15, date);
    ui.set_year(2026);
    ui.set_month(12);
    ui.set_selected_date("12月15日 · 星期二".into());
    ui.set_focus_term("节气".into());
    ui.set_term_time("7天后 · 冬至 · 12月22日".into());
    let (symbol, note) = weiwan_calendar::month_mood(12);
    ui.set_month_symbol(symbol.into());
    ui.set_month_note(note.into());
    ui.set_month_art(weiwan_calendar::month_art(12));
    ui.set_days(slint::ModelRc::new(slint::VecModel::from(days)));
    let mut out = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::new(size.0 as u32, size.1 as u32);
    slint::platform::update_timers_and_animations();
    window.draw_if_needed(|r| {
        r.render(out.make_mut_slice(), size.0 as usize);
    });
    let im = image::RgbImage::from_raw(out.width(), out.height(), out.as_bytes().to_vec()).unwrap();
    im.save(if cover && phone_landscape {
        "previews/app-cover-landscape.png"
    } else if cover {
        "previews/app-cover.png"
    } else if phone_landscape {
        "previews/redmi-k80-pro-landscape.png"
    } else if wide {
        "previews/oppo-pad-4-pro.png"
    } else {
        "previews/redmi-k80-pro.png"
    })
    .unwrap();
}
