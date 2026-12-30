use gpui::{Bounds, ImageFormat, TestAppContext, point, px, size};

use super::{
    WallpaperViewportRect, blur_bgra_separable, build_wallpaper_backdrop_from_bytes,
    compute_wallpaper_viewport_rect, detect_image_format, downsample_bgra_box, encode_bgra_as_bmp,
    extract_dominant_accent_hex,
};

#[test]
fn test_detect_image_format_sniffs_magic_bytes_and_rejects_garbage() {
    assert_eq!(
        detect_image_format(&[0xFF, 0xD8, 0xFF, 0xE0]),
        Some(ImageFormat::Jpeg)
    );
    assert_eq!(
        detect_image_format(b"\x89PNG\r\n\x1a\nxxxx"),
        Some(ImageFormat::Png)
    );
    assert_eq!(
        detect_image_format(b"RIFF1234WEBP"),
        Some(ImageFormat::Webp)
    );
    assert_eq!(detect_image_format(b"BM1234"), Some(ImageFormat::Bmp));
    assert_eq!(detect_image_format(b""), None);
    assert_eq!(detect_image_format(b"not an image"), None);
}

#[test]
fn test_downsample_and_separable_blur_preserve_smooth_color_without_channel_swap() {
    // 4x4 image: left half pure blue (BGRA = [255, 0, 0, 255]), right half pure teal ([220, 200, 40, 255]).
    let mut src = Vec::with_capacity(4 * 4 * 4);
    for _y in 0..4 {
        for x in 0..4 {
            if x < 2 {
                src.extend_from_slice(&[255, 0, 0, 255]);
            } else {
                src.extend_from_slice(&[220, 200, 40, 255]);
            }
        }
    }

    let (w, h, mut small) = downsample_bgra_box(&src, 4, 4, 4);
    assert_eq!((w, h), (4, 4));

    blur_bgra_separable(&mut small, w, h, 1, 2);
    // Center columns should now smoothly blend green channel between 0 and 200.
    let left_g = small[1];
    let mid_g = small[4 + 1];
    let right_g = small[3 * 4 + 1];
    assert!(left_g < mid_g && mid_g < right_g);

    // Dominant accent should pick up the strong blue/teal hues (blue > red).
    let accent = extract_dominant_accent_hex(&small);
    let r = (accent >> 16) & 0xFF;
    let b = accent & 0xFF;
    assert!(b > r, "expected blue-dominant accent, got #{accent:06x}");
}

#[test]
fn test_compute_wallpaper_viewport_rect_anchors_to_display_origin() {
    let display = Bounds::new(point(px(1920.0), px(0.0)), size(px(2560.0), px(1440.0)));
    let window = Bounds::new(point(px(2120.0), px(140.0)), size(px(1080.0), px(820.0)));

    let rect = compute_wallpaper_viewport_rect(window, display);
    assert_eq!(
        rect,
        WallpaperViewportRect {
            left: px(-200.0),
            top: px(-140.0),
            width: px(2560.0),
            height: px(1440.0),
        }
    );
}

#[gpui::test]
fn test_bmp_encoder_and_wallpaper_pipeline_roundtrip_via_gpui_decoder(cx: &mut TestAppContext) {
    // Build a 16x12 solid vibrant coral-red BGRA buffer: B=64, G=96, R=240, A=255.
    let mut bgra = Vec::with_capacity(16 * 12 * 4);
    for _ in 0..(16 * 12) {
        bgra.extend_from_slice(&[64, 96, 240, 255]);
    }
    let Some(bmp) = encode_bgra_as_bmp(&bgra, 16, 12) else {
        panic!("expected valid BMP bytes");
    };

    let backdrop = cx.read(|cx| build_wallpaper_backdrop_from_bytes(&bmp, cx));
    let Some(backdrop) = backdrop else {
        panic!("expected WallpaperBackdrop from encoded BMP");
    };

    // Decode the blurred output back through GPUI and confirm RGB channel order stayed intact.
    let decoded = cx.read(|cx| backdrop.image.to_image_data(cx.svg_renderer()));
    let Ok(render_img) = decoded else {
        panic!("expected GPUI to decode generated blurred BMP");
    };
    let Some(pixels) = render_img.as_bytes(0) else {
        panic!("expected frame 0 bytes");
    };
    assert_eq!(render_img.size(0).width.0, 16);
    assert_eq!(render_img.size(0).height.0, 12);
    // Pixel 0 BGRA should still be coral-red (R=240 >> B=64), verifying zero R/B swap.
    assert!(pixels[2] > 220 && pixels[0] < 80);

    let r = (backdrop.dominant_accent_hex >> 16) & 0xFF;
    let b = backdrop.dominant_accent_hex & 0xFF;
    assert!(
        r > b,
        "expected red-dominant accent, got #{:06x}",
        backdrop.dominant_accent_hex
    );
}
