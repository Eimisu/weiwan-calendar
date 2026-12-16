//! Optics for our static background. Slint caches each lens as a property
//! binding, so pointer / date changes do not run this pixel loop.
use crate::Lens;
use image::RgbImage;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::sync::OnceLock;

fn backdrop(wide: bool) -> &'static RgbImage {
    static TALL: OnceLock<RgbImage> = OnceLock::new();
    static WIDE: OnceLock<RgbImage> = OnceLock::new();
    let (slot, data): (_, &[u8]) = if wide {
        (&WIDE, include_bytes!("../ui/wide-soft.jpg"))
    } else {
        (&TALL, include_bytes!("../ui/dusk-soft.jpg"))
    };
    slot.get_or_init(|| image::load_from_memory(data).unwrap().into_rgb8())
}

pub fn render(lens: Lens) -> Image {
    let Lens {
        x,
        y,
        w,
        h,
        radius,
        vw,
        vh,
        wide,
        ..
    } = lens;
    if w < 1. || h < 1. || vw < 1. || vh < 1. {
        return Image::default();
    }
    let bg = backdrop(wide);
    // Render around half-resolution. Slint caches the pane, avoiding pixel work
    // on pointer movement while keeping rounded edges smooth at phone scale.
    let scale = (240_000. / (w * h)).sqrt().min(2.);
    let (width, height) = ((w * scale).ceil() as u32, (h * scale).ceil() as u32);
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    let r = radius.min(w * 0.5).min(h * 0.5);
    let bevel = r * 0.45;
    // Match Slint's centered `image-fit: cover` transform. Sampling the same
    // cropped coordinates prevents a circular light source from ovaling in
    // extra-wide phone landscape windows.
    let cover_scale = (vw / bg.width() as f32).max(vh / bg.height() as f32);
    let crop_x = (bg.width() as f32 - vw / cover_scale) * 0.5;
    let crop_y = (bg.height() as f32 - vh / cover_scale) * 0.5;
    for (row, line) in buf
        .make_mut_bytes()
        .chunks_exact_mut(width as usize * 4)
        .enumerate()
    {
        let v = (row as f32 + 0.5) * h / height as f32;
        let dy = v - v.clamp(r, h - r);
        for (col, p) in line.chunks_exact_mut(4).enumerate() {
            let u = (col as f32 + 0.5) * w / width as f32;
            let dx = u - u.clamp(r, w - r);
            // Rounded box distance and outward surface normal.
            let len = (dx * dx + dy * dy).sqrt();
            let d = r - len;
            if d < -0.4 {
                continue;
            }
            let nx = dx / len.max(0.001);
            let ny = dy / len.max(0.001);
            let t = (1. - d / bevel).clamp(0., 1.);
            // At grazing angles, sample the landscape farther inside the glass.
            let shift = t * t * bevel * 2.6;
            let px =
                ((x + u - nx * shift) / cover_scale + crop_x).clamp(0., (bg.width() - 1) as f32);
            let py =
                ((y + v - ny * shift) / cover_scale + crop_y).clamp(0., (bg.height() - 1) as f32);
            let rgb = bg.get_pixel(px as u32, py as u32).0;
            let light = (nx * 0.72 + ny * 0.69).abs();
            let rim = (1. - (d - 0.75).abs() / 1.0).max(0.);
            let shine = (rim * (0.16 + 0.92 * light.powi(4))
                + t.powi(5) * (0.09 + 0.22 * light)
                + 0.085 * (1. - (d - 4.).abs() / 3.0).max(0.) * light)
                .min(1.);
            let trans = if lens.control { 0.54 } else { 0.47 };
            for channel in 0..3 {
                let tint = [10., 22., 48.][channel];
                let glass_color = tint * (1. - trans) + rgb[channel] as f32 * trans;
                p[channel] = (glass_color + (255. - glass_color) * shine) as u8;
            }
            // Fully composite the wallpaper through the tint. This keeps the
            // software renderer fast and gives both AMOLED panels a stable pane.
            p[3] = 255;
        }
    }
    Image::from_rgba8(buf)
}
