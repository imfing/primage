//! Preprocessors: rotate and resize.

use fast_image_resize::{FilterType, ResizeAlg, ResizeOptions, Resizer};
use image::{RgbaImage, imageops};

use crate::cli::{ResizeFilter, Rotation};

pub fn rotate(img: &RgbaImage, rotation: Rotation) -> RgbaImage {
    match rotation {
        Rotation::R90 => imageops::rotate90(img),
        Rotation::R180 => imageops::rotate180(img),
        Rotation::R270 => imageops::rotate270(img),
    }
}

pub fn resize(
    img: &RgbaImage,
    width: Option<u32>,
    height: Option<u32>,
    filter: ResizeFilter,
) -> RgbaImage {
    let (w, h) = resolve_dimensions(img.width(), img.height(), width, height);
    if (w, h) == (img.width(), img.height()) {
        return img.clone();
    }
    resize_rgba(img, w, h, filter)
}

/// Shrink so the longest side is at most `max`, preserving aspect ratio.
/// No-op if the image already fits.
pub fn fit_within(img: &RgbaImage, max: u32, filter: ResizeFilter) -> RgbaImage {
    let (w, h) = (img.width(), img.height());
    let scale = f64::from(max) / f64::from(w.max(h));
    if scale >= 1.0 {
        return img.clone();
    }
    let (nw, nh) = (
        (w as f64 * scale).round().max(1.0) as u32,
        (h as f64 * scale).round().max(1.0) as u32,
    );
    resize_rgba(img, nw, nh, filter)
}

/// Shrink to a maximum width, preserving aspect ratio. No-op if it fits.
pub fn fit_width(img: &RgbaImage, max_width: u32, filter: ResizeFilter) -> RgbaImage {
    let max_width = max_width.max(1);
    if img.width() <= max_width {
        return img.clone();
    }
    resize(img, Some(max_width), None, filter)
}

fn resize_rgba(img: &RgbaImage, width: u32, height: u32, filter: ResizeFilter) -> RgbaImage {
    let mut dst = RgbaImage::new(width, height);
    let options = ResizeOptions::new().resize_alg(resize_alg(filter));
    Resizer::new()
        .resize(img, &mut dst, &options)
        .expect("source and destination are valid RGBA8 images");
    dst
}

fn resize_alg(filter: ResizeFilter) -> ResizeAlg {
    match filter {
        ResizeFilter::Triangle => ResizeAlg::Convolution(FilterType::Bilinear),
        ResizeFilter::Catrom => ResizeAlg::Convolution(FilterType::CatmullRom),
        ResizeFilter::Gaussian => ResizeAlg::Convolution(FilterType::Gaussian),
        ResizeFilter::Lanczos3 => ResizeAlg::Convolution(FilterType::Lanczos3),
        ResizeFilter::Nearest => ResizeAlg::Nearest,
    }
}

/// Resolve target dimensions, preserving aspect ratio when one side is unset.
fn resolve_dimensions(
    orig_w: u32,
    orig_h: u32,
    width: Option<u32>,
    height: Option<u32>,
) -> (u32, u32) {
    let scale = |a: u32, b: u32, new_a: u32| {
        // new_b = b * (new_a / a), rounded to nearest, clamped to >= 1
        ((u64::from(b) * u64::from(new_a) + u64::from(a) / 2) / u64::from(a)).max(1) as u32
    };
    match (width, height) {
        (Some(w), Some(h)) => (w, h),
        (Some(w), None) => (w, scale(orig_w, orig_h, w)),
        (None, Some(h)) => (scale(orig_h, orig_w, h), h),
        (None, None) => (orig_w, orig_h),
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::{fit_width, fit_within, resize, resolve_dimensions};
    use crate::cli::ResizeFilter;

    #[test]
    fn resolve_dims() {
        assert_eq!(
            resolve_dimensions(1920, 1080, Some(960), Some(540)),
            (960, 540)
        );
        assert_eq!(resolve_dimensions(1920, 1080, Some(960), None), (960, 540));
        assert_eq!(resolve_dimensions(1920, 1080, None, Some(540)), (960, 540));
        assert_eq!(resolve_dimensions(100, 100, None, None), (100, 100));
        // Odd aspect ratios round to nearest and never hit zero.
        assert_eq!(resolve_dimensions(3, 1, Some(1), None), (1, 1));
        assert_eq!(resolve_dimensions(4000, 3, Some(1000), None), (1000, 1));
    }

    #[test]
    fn fit_width_shrinks_without_upscaling() {
        let wide = RgbaImage::new(3230, 2124);
        let fitted = fit_width(&wide, 1200, ResizeFilter::Nearest);
        assert_eq!(fitted.dimensions(), (1200, 789));

        let small = RgbaImage::new(320, 200);
        let fitted = fit_width(&small, 1200, ResizeFilter::Nearest);
        assert_eq!(fitted.dimensions(), (320, 200));
    }

    #[test]
    fn fit_within_constrains_longest_side() {
        let portrait = RgbaImage::from_pixel(60, 120, Rgba([10, 20, 30, 255]));
        let fitted = fit_within(&portrait, 60, ResizeFilter::Lanczos3);
        assert_eq!(fitted.dimensions(), (30, 60));

        let already_small = fit_within(&portrait, 200, ResizeFilter::Lanczos3);
        assert_eq!(already_small.dimensions(), (60, 120));
    }

    #[test]
    fn all_filters_resize_down_and_up() {
        let src = RgbaImage::from_pixel(16, 12, Rgba([40, 120, 200, 255]));
        for filter in [
            ResizeFilter::Triangle,
            ResizeFilter::Catrom,
            ResizeFilter::Gaussian,
            ResizeFilter::Lanczos3,
            ResizeFilter::Nearest,
        ] {
            let down = resize(&src, Some(8), Some(6), filter);
            assert_eq!(down.dimensions(), (8, 6));
            assert_eq!(down.get_pixel(4, 3).0, [40, 120, 200, 255]);

            let up = resize(&src, Some(24), Some(18), filter);
            assert_eq!(up.dimensions(), (24, 18));
            assert_eq!(up.get_pixel(12, 9).0, [40, 120, 200, 255]);
        }
    }

    #[test]
    fn premultiplied_alpha_avoids_transparent_color_bleed() {
        let img = RgbaImage::from_fn(4, 4, |x, _| {
            if x < 2 {
                Rgba([0, 255, 0, 255])
            } else {
                Rgba([255, 0, 0, 0])
            }
        });
        let resized = resize(&img, Some(2), Some(2), ResizeFilter::Triangle);
        for pixel in resized.pixels() {
            if pixel.0[3] > 0 {
                assert_eq!(pixel.0[0], 0);
                assert_eq!(pixel.0[1], 255);
            }
        }
    }
}
