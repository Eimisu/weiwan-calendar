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

fn sample(bg: &RgbImage, x: f32, y: f32) -> [f32; 3] {
    let x = x.clamp(0., (bg.width() - 1) as f32);
    let y = y.clamp(0., (bg.height() - 1) as f32);
    let (x0, y0) = (x as u32, y as u32);
    let (x1, y1) = ((x0 + 1).min(bg.width() - 1), (y0 + 1).min(bg.height() - 1));
    let (fx, fy) = (x.fract(), y.fract());
    std::array::from_fn(|c| {
        let top =
            bg.get_pixel(x0, y0).0[c] as f32 * (1. - fx) + bg.get_pixel(x1, y0).0[c] as f32 * fx;
        let bottom =
            bg.get_pixel(x0, y1).0[c] as f32 * (1. - fx) + bg.get_pixel(x1, y1).0[c] as f32 * fx;
        top * (1. - fy) + bottom * fy
    })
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
    if [x, y, w, h, radius, vw, vh].iter().any(|v| !v.is_finite())
        || w < 1.
        || h < 1.
        || vw < 1.
        || vh < 1.
        || radius <= 0.
    {
        return Image::default();
    }
    let bg = backdrop(wide);
    // Render around half-resolution. Slint caches the pane, avoiding pixel work
    // on pointer movement while keeping rounded edges smooth at phone scale.
    let scale = (240_000. / (w * h)).sqrt().min(2.);
    let (width, height) = ((w * scale).ceil() as u32, (h * scale).ceil() as u32);
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    let r = radius.min(w * 0.5).min(h * 0.5);
    let bevel = r * 0.60;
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
        for (col, p) in line.as_chunks_mut::<4>().0.iter_mut().enumerate() {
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
            let curve = t * t * (3. - 2. * t);
            // A rounded meniscus bends the landscape at the perimeter. A
            // gentle central magnification keeps the glass from looking flat.
            let shift = curve * bevel * 1.7;
            let magnify = 1. + 0.012 * (1. - curve);
            let px = (x + w * 0.5 + (u - w * 0.5) / magnify - nx * shift) / cover_scale + crop_x;
            let py = (y + h * 0.5 + (v - h * 0.5) / magnify - ny * shift) / cover_scale + crop_y;
            let rgb = sample(bg, px, py);
            let dispersion = 0.85 * curve / cover_scale;
            let red = if curve > 0.01 {
                sample(bg, px + nx * dispersion, py + ny * dispersion)[0]
            } else {
                rgb[0]
            };
            let blue = if curve > 0.01 {
                sample(bg, px - nx * dispersion, py - ny * dispersion)[2]
            } else {
                rgb[2]
            };
            let rgb = [red, rgb[1], blue];
            let facing = nx * -0.62 + ny * -0.78;
            let primary = facing.max(0.).powi(6);
            let secondary = (-facing).max(0.).powi(8);
            let rim = (1. - (d - 0.65).abs() / 1.25).max(0.);
            let inner = (1. - (d - 3.0).abs() / 2.0).max(0.);
            let shine = (rim * (0.13 + primary * 0.68 + secondary * 0.34)
                + curve.powi(4) * (primary * 0.15 + secondary * 0.08)
                + inner * (primary * 0.12 + secondary * 0.045))
                .min(0.90);
            let trans = if lens.control { 0.69 } else { 0.60 };
            let sheen = ((1. - v / h) * 0.024 + (1. - u / w) * 0.009) * (1. - curve);
            for channel in 0..3 {
                let tint = [10., 22., 48.][channel];
                let glass_color = tint * (1. - trans) + rgb[channel] * trans;
                let shadow = 1. - curve * (1. - facing.abs()) * 0.07;
                p[channel] = (glass_color * shadow + (255. - glass_color) * (shine + sheen))
                    .clamp(0., 255.) as u8;
            }
            // Fully composite the wallpaper through the tint. This keeps the
            // software renderer fast and gives both AMOLED panels a stable pane.
            p[3] = ((d * scale + 0.5).clamp(0., 1.) * 255.) as u8;
        }
    }
    Image::from_rgba8(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bilinear_sampling_interpolates_and_clamps() {
        let bg = RgbImage::from_fn(2, 2, |x, y| {
            image::Rgb([(x * 100) as u8, (y * 100) as u8, 50])
        });
        assert_eq!(sample(&bg, 0.5, 0.5), [50., 50., 50.]);
        assert_eq!(sample(&bg, -5., 9.), [0., 100., 50.]);
    }
}
