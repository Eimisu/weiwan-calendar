//! Optics for our static background. Slint caches each lens as a property
//! binding, so pointer / date changes do not run this pixel loop.
use crate::Lens;
use image::RgbImage;
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::sync::OnceLock;

fn backdrop(wide: bool, season: i32) -> &'static RgbImage {
    macro_rules! pair {
        ($name:literal) => {
            [
                include_bytes!(concat!("../ui/seasons/", $name, "-soft.jpg")).as_slice(),
                include_bytes!(concat!("../ui/seasons/", $name, "-wide-soft.jpg")).as_slice(),
            ]
        };
    }
    const MAPS: [[&[u8]; 2]; 8] = [
        pair!("lichun"),
        pair!("chunfen"),
        pair!("lixia"),
        pair!("xiazhi"),
        [
            include_bytes!("../ui/dusk-soft.jpg"),
            include_bytes!("../ui/wide-soft.jpg"),
        ],
        pair!("qiufen"),
        pair!("lidong"),
        pair!("dongzhi"),
    ];
    static CACHE: [[OnceLock<RgbImage>; 2]; 8] = [const { [const { OnceLock::new() }; 2] }; 8];
    let (index, orientation) = (season.clamp(0, 7) as usize, wide as usize);
    CACHE[index][orientation].get_or_init(|| {
        image::load_from_memory(MAPS[index][orientation])
            .unwrap()
            .into_rgb8()
    })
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

// Preserve the deep colours of the lake and night sky. Above the knee,
// compress all three channels together so bright mist keeps its hue without
// making the date grid disappear. The curve stays monotonic up to pure white.
fn transmission(luma: f32, control: bool) -> f32 {
    let base = if control { 0.60 } else { 0.55 };
    base / (1. + (luma - 82.).max(0.) * 0.0096)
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
    let bg = backdrop(wide, lens.season);
    // Render around half-resolution. Slint caches the pane, avoiding pixel work
    // on pointer movement while keeping rounded edges smooth at phone scale.
    let scale = (240_000. / (w * h)).sqrt().min(2.);
    let (width, height) = ((w * scale).ceil() as u32, (h * scale).ceil() as u32);
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    let r = radius.min(w * 0.5).min(h * 0.5);
    let bevel = (r * 0.55).min(18.);
    // Match Slint's top-centered `image-fit: cover` transform. Sampling the same
    // cropped coordinates prevents a circular light source from ovaling in
    // extra-wide phone landscape windows.
    let cover_scale = (vw / bg.width() as f32).max(vh / bg.height() as f32);
    let crop_x = (bg.width() as f32 - vw / cover_scale) * 0.5;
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
            let shift = curve * bevel * (1.6 + 0.6 * t);
            let magnify = 1. + 0.012 * (1. - curve);
            let px = (x + w * 0.5 + (u - w * 0.5) / magnify - nx * shift) / cover_scale + crop_x;
            let py = (y + h * 0.5 + (v - h * 0.5) / magnify - ny * shift) / cover_scale;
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
            // The two edges catch different amounts of sky as the surface curves.
            let glint = (1. - (u / w + v / h - 1.).abs()).powi(4);
            let shine = (rim * (0.16 + primary * 0.66 + secondary * 0.40 + glint * 0.22)
                + curve.powi(4) * (primary * 0.15 + secondary * 0.08)
                + inner * (primary * 0.12 + secondary * 0.045))
                .min(0.90);
            let luminance = rgb[0] * 0.21 + rgb[1] * 0.72 + rgb[2] * 0.07;
            let trans = transmission(luminance, lens.control);
            let sheen = ((1. - v / h) * 0.028 + (1. - u / w) * 0.009) * (1. - curve);
            for channel in 0..3 {
                let tint = [10., 22., 48.][channel];
                let glass_color = tint * (1. - trans) + rgb[channel] * trans;
                let shadow = 1.
                    - curve * (1. - facing.abs()) * 0.11
                    - (1. - (d - 5.).abs() / 4.).max(0.) * 0.075;
                p[channel] = (glass_color * shadow + (255. - glass_color) * (shine + sheen))
                    .clamp(0., 255.) as u8;
            }
            // Transmit a little moving light through the center. The rim
            // remains opaque so a sharp second contour cannot bleed through.
            let alpha = 0.93 + 0.07 * curve;
            p[3] = ((d * scale + 0.5).clamp(0., 1.) * alpha * 255.) as u8;
        }
    }
    Image::from_rgba8(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glass_preserves_shadows_and_rolls_off_highlights() {
        for control in [false, true] {
            let level = |y: f32| 21. + (y - 21.) * transmission(y, control);
            assert_eq!(transmission(0., control), transmission(80., control));
            for y in 1..=255 {
                assert!(level(y as f32) > level((y - 1) as f32));
            }
            // Include the brightest sheen and 7% of unfiltered white behind it.
            let max = level(255.) + (255. - level(255.)) * 0.037;
            assert!(max * 0.93 + 255. * 0.07 < 96.);
        }
    }

    #[test]
    fn bilinear_sampling_interpolates_and_clamps() {
        let bg = RgbImage::from_fn(2, 2, |x, y| {
            image::Rgb([(x * 100) as u8, (y * 100) as u8, 50])
        });
        assert_eq!(sample(&bg, 0.5, 0.5), [50., 50., 50.]);
        assert_eq!(sample(&bg, -5., 9.), [0., 100., 50.]);
    }
}
