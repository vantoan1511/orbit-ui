use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{App, Bounds, Image, ImageFormat, Pixels, Window};

const WALLPAPER_MAX_DIM: usize = 224;
const WALLPAPER_BLUR_RADIUS: usize = 7;
const WALLPAPER_BLUR_PASSES: usize = 3;
const FALLBACK_ACCENT_HEX: u32 = 0x749bff;

/// Pre-blurred desktop wallpaper texture and its extracted dominant accent color.
///
/// Used to render vivid, low-GPU-cost frosted wallpaper glass (matching Smooth's `Wallpaper`
/// mode without Windows DWM dark-mode Mica crushing wallpaper luminosity) and to drive
/// automatic wallpaper-following accent colors.
#[derive(Clone, Debug)]
pub struct WallpaperBackdrop {
    /// Pre-blurred wallpaper encoded as an in-memory GPUI [`Image`], ready for `gpui::img(...)`.
    pub image: Arc<Image>,
    /// Vibrant RGB hex accent color extracted from the wallpaper (e.g. `0x5a9ce8`).
    pub dominant_accent_hex: u32,
}

/// Screen-aligned layout rectangle (in window-local coordinates) for painting a full-monitor
/// wallpaper image anchored to the desktop behind a moving window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallpaperViewportRect {
    pub left: Pixels,
    pub top: Pixels,
    pub width: Pixels,
    pub height: Pixels,
}

/// Computes the window-local origin and size needed to anchor a monitor-sized wallpaper image
/// to the display's desktop coordinates as the window moves or resizes.
pub fn compute_wallpaper_viewport_rect(
    window_bounds: Bounds<Pixels>,
    display_bounds: Bounds<Pixels>,
) -> WallpaperViewportRect {
    WallpaperViewportRect {
        left: display_bounds.origin.x - window_bounds.origin.x,
        top: display_bounds.origin.y - window_bounds.origin.y,
        width: display_bounds.size.width,
        height: display_bounds.size.height,
    }
}

/// Convenience helper computing [`WallpaperViewportRect`] directly from the active GPUI window.
pub fn wallpaper_viewport_rect_for_window(
    window: &Window,
    cx: &App,
) -> Option<WallpaperViewportRect> {
    let display = window.display(cx)?;
    Some(compute_wallpaper_viewport_rect(
        window.bounds(),
        display.bounds(),
    ))
}

/// Returns the default OS desktop wallpaper cache path when available.
pub fn system_wallpaper_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var_os("APPDATA")?;
        let path = PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Themes")
            .join("TranscodedWallpaper");
        path.is_file().then_some(path)
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

/// Loads, downsamples, blurs, and extracts the dominant accent color from the OS desktop wallpaper.
///
/// Returns `None` gracefully when no wallpaper file is accessible or decoding fails.
pub fn load_system_wallpaper_backdrop(cx: &App) -> Option<WallpaperBackdrop> {
    let path = system_wallpaper_path()?;
    load_wallpaper_backdrop_from_path(&path, cx)
}

/// Loads and processes a wallpaper image file into a frosted [`WallpaperBackdrop`].
pub fn load_wallpaper_backdrop_from_path(path: &Path, cx: &App) -> Option<WallpaperBackdrop> {
    let bytes = std::fs::read(path).ok()?;
    build_wallpaper_backdrop_from_bytes(&bytes, cx)
}

/// Decodes raw image bytes via GPUI's built-in image decoder, applies a 3-pass separable Gaussian
/// approximation blur on a downsampled buffer, and extracts a vibrant dominant accent color.
pub fn build_wallpaper_backdrop_from_bytes(bytes: &[u8], cx: &App) -> Option<WallpaperBackdrop> {
    let format = detect_image_format(bytes)?;
    let decoded = Image::from_bytes(format, bytes.to_vec())
        .to_image_data(cx.svg_renderer())
        .ok()?;
    let raw_bgra = decoded.as_bytes(0)?;
    let size = decoded.size(0);
    let src_w = usize::try_from(size.width.0).ok()?;
    let src_h = usize::try_from(size.height.0).ok()?;
    if src_w == 0 || src_h == 0 || raw_bgra.len() < src_w.saturating_mul(src_h).saturating_mul(4) {
        return None;
    }

    let (dst_w, dst_h, mut small_bgra) =
        downsample_bgra_box(raw_bgra, src_w, src_h, WALLPAPER_MAX_DIM);
    let dominant_accent_hex = extract_dominant_accent_hex(&small_bgra);
    blur_bgra_separable(
        &mut small_bgra,
        dst_w,
        dst_h,
        WALLPAPER_BLUR_RADIUS,
        WALLPAPER_BLUR_PASSES,
    );

    let bmp_bytes = encode_bgra_as_bmp(&small_bgra, dst_w, dst_h)?;
    Some(WallpaperBackdrop {
        image: Arc::new(Image::from_bytes(ImageFormat::Bmp, bmp_bytes)),
        dominant_accent_hex,
    })
}

/// Sniffs common raster image formats from file magic bytes (e.g. Windows `TranscodedWallpaper`
/// has no file extension).
pub fn detect_image_format(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        Some(ImageFormat::Jpeg)
    } else if bytes.len() >= 8 && &bytes[..8] == b"\x89PNG\r\n\x1a\n" {
        Some(ImageFormat::Png)
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some(ImageFormat::Webp)
    } else if bytes.len() >= 2 && &bytes[..2] == b"BM" {
        Some(ImageFormat::Bmp)
    } else {
        None
    }
}

/// Box-average downscales a BGRA pixel buffer so its longest edge is at most `max_dim`.
pub(crate) fn downsample_bgra_box(
    src: &[u8],
    src_w: usize,
    src_h: usize,
    max_dim: usize,
) -> (usize, usize, Vec<u8>) {
    let max_dim = max_dim.max(1);
    let (dst_w, dst_h) = if src_w <= max_dim && src_h <= max_dim {
        (src_w, src_h)
    } else if src_w >= src_h {
        let h = ((src_h * max_dim) / src_w).max(1);
        (max_dim, h)
    } else {
        let w = ((src_w * max_dim) / src_h).max(1);
        (w, max_dim)
    };

    let mut dst = vec![0u8; dst_w * dst_h * 4];
    for dy in 0..dst_h {
        let y0 = (dy * src_h) / dst_h;
        let y1 = (((dy + 1) * src_h) / dst_h).max(y0 + 1).min(src_h);
        for dx in 0..dst_w {
            let x0 = (dx * src_w) / dst_w;
            let x1 = (((dx + 1) * src_w) / dst_w).max(x0 + 1).min(src_w);

            let (mut sb, mut sg, mut sr) = (0u64, 0u64, 0u64);
            for sy in y0..y1 {
                let row = sy * src_w;
                for sx in x0..x1 {
                    let idx = (row + sx) * 4;
                    sb += u64::from(src[idx]);
                    sg += u64::from(src[idx + 1]);
                    sr += u64::from(src[idx + 2]);
                }
            }

            let count = ((y1 - y0) * (x1 - x0)) as u64;
            let out = (dy * dst_w + dx) * 4;
            if let (Some(b), Some(g), Some(r)) = (
                sb.checked_div(count),
                sg.checked_div(count),
                sr.checked_div(count),
            ) {
                dst[out] = b as u8;
                dst[out + 1] = g as u8;
                dst[out + 2] = r as u8;
                dst[out + 3] = 255;
            }
        }
    }

    (dst_w, dst_h, dst)
}

/// Applies `passes` iterations of edge-clamped separable box blur (3 passes closely approximate
/// a true Gaussian blur) in-place on a packed BGRA buffer.
pub(crate) fn blur_bgra_separable(
    buf: &mut [u8],
    width: usize,
    height: usize,
    radius: usize,
    passes: usize,
) {
    if width == 0 || height == 0 || radius == 0 || passes == 0 || buf.len() < width * height * 4 {
        return;
    }

    let mut scratch = vec![0u8; width * height * 4];
    let span = (radius * 2 + 1) as u32;

    for _ in 0..passes {
        // Horizontal pass: buf -> scratch.
        for y in 0..height {
            let row = y * width;
            let mut sb = 0u32;
            let mut sg = 0u32;
            let mut sr = 0u32;

            for k in -(radius as isize)..=(radius as isize) {
                let sx = k.clamp(0, (width - 1) as isize) as usize;
                let idx = (row + sx) * 4;
                sb += u32::from(buf[idx]);
                sg += u32::from(buf[idx + 1]);
                sr += u32::from(buf[idx + 2]);
            }

            for x in 0..width {
                let out = (row + x) * 4;
                scratch[out] = (sb / span) as u8;
                scratch[out + 1] = (sg / span) as u8;
                scratch[out + 2] = (sr / span) as u8;
                scratch[out + 3] = 255;

                let old_x = x.saturating_sub(radius);
                let new_x = (x + radius + 1).min(width - 1);
                let old_idx = (row + old_x) * 4;
                let new_idx = (row + new_x) * 4;
                sb = sb + u32::from(buf[new_idx]) - u32::from(buf[old_idx]);
                sg = sg + u32::from(buf[new_idx + 1]) - u32::from(buf[old_idx + 1]);
                sr = sr + u32::from(buf[new_idx + 2]) - u32::from(buf[old_idx + 2]);
            }
        }

        // Vertical pass: scratch -> buf.
        for x in 0..width {
            let mut sb = 0u32;
            let mut sg = 0u32;
            let mut sr = 0u32;

            for k in -(radius as isize)..=(radius as isize) {
                let sy = k.clamp(0, (height - 1) as isize) as usize;
                let idx = (sy * width + x) * 4;
                sb += u32::from(scratch[idx]);
                sg += u32::from(scratch[idx + 1]);
                sr += u32::from(scratch[idx + 2]);
            }

            for y in 0..height {
                let out = (y * width + x) * 4;
                buf[out] = (sb / span) as u8;
                buf[out + 1] = (sg / span) as u8;
                buf[out + 2] = (sr / span) as u8;
                buf[out + 3] = 255;

                let old_y = y.saturating_sub(radius);
                let new_y = (y + radius + 1).min(height - 1);
                let old_idx = (old_y * width + x) * 4;
                let new_idx = (new_y * width + x) * 4;
                sb = sb + u32::from(scratch[new_idx]) - u32::from(scratch[old_idx]);
                sg = sg + u32::from(scratch[new_idx + 1]) - u32::from(scratch[old_idx + 1]);
                sr = sr + u32::from(scratch[new_idx + 2]) - u32::from(scratch[old_idx + 2]);
            }
        }
    }
}

/// Extracts a readable, vibrant RGB hex accent color from a BGRA pixel buffer by weighting
/// chromatic mid-luminance pixels above neutral shadows and blown-out highlights.
pub(crate) fn extract_dominant_accent_hex(bgra: &[u8]) -> u32 {
    let mut sum_r = 0.0_f64;
    let mut sum_g = 0.0_f64;
    let mut sum_b = 0.0_f64;
    let mut weight_sum = 0.0_f64;

    for px in bgra.chunks_exact(4) {
        let b = f64::from(px[0]) / 255.0;
        let g = f64::from(px[1]) / 255.0;
        let r = f64::from(px[2]) / 255.0;

        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        let chroma = max_c - min_c;
        let sat = if max_c > 0.01 { chroma / max_c } else { 0.0 };
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;

        // Favor vibrant mid-tones so the extracted accent pops nicely on both dark & light glass.
        let luma_weight = 1.0 - ((luma - 0.52).abs() * 1.75).min(0.95);
        let weight = (sat * sat * 6.0 + 0.04) * luma_weight.max(0.05);

        sum_r += r * weight;
        sum_g += g * weight;
        sum_b += b * weight;
        weight_sum += weight;
    }

    if weight_sum <= 1e-6 {
        return FALLBACK_ACCENT_HEX;
    }

    let mut r = (sum_r / weight_sum) as f32;
    let mut g = (sum_g / weight_sum) as f32;
    let mut b = (sum_b / weight_sum) as f32;

    // Lift overly dark wallpaper averages so accents remain legible on dark frosted surfaces.
    let peak = r.max(g).max(b);
    if peak > 0.01 && peak < 0.78 {
        let gain = (0.78 / peak).min(2.2);
        r = (r * gain).clamp(0.0, 1.0);
        g = (g * gain).clamp(0.0, 1.0);
        b = (b * gain).clamp(0.0, 1.0);
    }

    let ru = (r * 255.0).round() as u32;
    let gu = (g * 255.0).round() as u32;
    let bu = (b * 255.0).round() as u32;
    (ru << 16) | (gu << 8) | bu
}

/// Encodes a top-down packed BGRA buffer as an uncompressed 32-bit bottom-up BMP byte vector
/// so GPUI's built-in image pipeline can upload it directly without extra crate dependencies.
pub(crate) fn encode_bgra_as_bmp(bgra: &[u8], width: usize, height: usize) -> Option<Vec<u8>> {
    let pixel_bytes = width.checked_mul(height)?.checked_mul(4)?;
    if width == 0 || height == 0 || bgra.len() < pixel_bytes {
        return None;
    }
    let width_i32 = i32::try_from(width).ok()?;
    let height_i32 = i32::try_from(height).ok()?;
    let file_size = u32::try_from(54usize.checked_add(pixel_bytes)?).ok()?;
    let image_size = u32::try_from(pixel_bytes).ok()?;

    let mut out = Vec::with_capacity(file_size as usize);
    // BITMAPFILEHEADER (14 bytes)
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&file_size.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());

    // BITMAPINFOHEADER (40 bytes)
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&width_i32.to_le_bytes());
    out.extend_from_slice(&height_i32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // planes
    out.extend_from_slice(&32u16.to_le_bytes()); // bpp (BGRA)
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB (uncompressed)
    out.extend_from_slice(&image_size.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes()); // 72 DPI
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    // Standard bottom-up scanlines (BGRA matches BMP 32-bit channel order).
    let row_bytes = width * 4;
    for y in (0..height).rev() {
        let start = y * row_bytes;
        out.extend_from_slice(&bgra[start..start + row_bytes]);
    }
    Some(out)
}

#[cfg(test)]
#[path = "../tests/wallpaper.rs"]
mod tests;
