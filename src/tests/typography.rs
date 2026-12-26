use gpui::{FontFeatures, FontWeight, TestAppContext, TextSystem, px};

use super::{
    BUNDLED_INTER_VARIABLE_ITALIC, BUNDLED_INTER_VARIABLE_REGULAR, DEFAULT_UI_FONT_FAMILY,
    TypographyScaleStep, TypographyTokens, ensure_default_fonts_registered, tabular_features,
};

#[test]
fn test_typography_scale_and_fallback_stacks() {
    let t = TypographyTokens::default();
    assert_eq!(
        t.size_3xs,
        TypographyScaleStep {
            font_size: px(10.0),
            line_height: px(12.0),
        }
    );
    assert_eq!(
        t.size_2xs,
        TypographyScaleStep {
            font_size: px(11.0),
            line_height: px(14.0),
        }
    );
    assert_eq!(
        t.size_xs,
        TypographyScaleStep {
            font_size: px(12.0),
            line_height: px(16.0),
        }
    );
    assert_eq!(
        t.size_sm,
        TypographyScaleStep {
            font_size: px(13.0),
            line_height: px(18.0),
        }
    );
    assert_eq!(
        t.size_base,
        TypographyScaleStep {
            font_size: px(14.0),
            line_height: px(20.0),
        }
    );
    assert_eq!(
        t.size_lg,
        TypographyScaleStep {
            font_size: px(16.0),
            line_height: px(24.0),
        }
    );
    assert_eq!(
        t.size_xl,
        TypographyScaleStep {
            font_size: px(18.0),
            line_height: px(24.0),
        }
    );

    assert_eq!(t.control_height_sm, px(32.0));
    assert_eq!(t.control_height_md, px(36.0));
    assert_eq!(t.control_padding_x_sm, px(10.0));
    assert_eq!(t.control_padding_x_md, px(12.0));

    let ui = t.ui_font(FontWeight::MEDIUM);
    assert_eq!(ui.family.as_ref(), DEFAULT_UI_FONT_FAMILY);
    let ui_fallbacks = ui
        .fallbacks
        .as_ref()
        .map(|f| f.fallback_list())
        .unwrap_or_default();
    assert!(ui_fallbacks.iter().any(|f| f == "Inter var"));
    assert!(ui_fallbacks.iter().any(|f| f == "Inter Variable"));
    assert!(ui_fallbacks.iter().any(|f| f == "Inter"));
    assert!(ui_fallbacks.iter().any(|f| f == "Manrope"));
    assert!(ui_fallbacks.iter().any(|f| f == ".SystemUIFont"));

    let mono = t.mono_font(FontWeight::NORMAL);
    assert_eq!(mono.family.as_ref(), "Geist Mono");
    let mono_fallbacks = mono
        .fallbacks
        .as_ref()
        .map(|f| f.fallback_list())
        .unwrap_or_default();
    assert!(mono_fallbacks.iter().any(|f| f == "JetBrains Mono"));
    assert!(mono_fallbacks.iter().any(|f| f == "Consolas"));
}

#[test]
fn test_tabular_numerals_enabled_on_tabular_ui_and_mono_fonts() {
    let t = TypographyTokens::default();
    let expected = vec![("tnum".to_string(), 1)];

    assert_eq!(tabular_features().tag_value_list(), expected.as_slice());

    let ui = t.ui_font(FontWeight::NORMAL);
    assert_eq!(ui.features, FontFeatures::default());

    let tabular_ui = t.tabular_ui_font(FontWeight::SEMIBOLD);
    assert_eq!(tabular_ui.features.tag_value_list(), expected.as_slice());

    let mono = t.mono_font(FontWeight::NORMAL);
    assert_eq!(mono.features.tag_value_list(), expected.as_slice());
}

#[test]
fn test_bundled_inter_variable_ttf_headers_are_valid() {
    const TRUETYPE_SFNT_VERSION: &[u8] = &[0x00, 0x01, 0x00, 0x00];

    assert!(BUNDLED_INTER_VARIABLE_REGULAR.starts_with(TRUETYPE_SFNT_VERSION));
    assert!(BUNDLED_INTER_VARIABLE_ITALIC.starts_with(TRUETYPE_SFNT_VERSION));
}

#[gpui::test]
async fn test_ensure_default_fonts_registered_succeeds_in_test_context(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let result = ensure_default_fonts_registered(cx.text_system());
        assert!(
            matches!(result, Ok((ref family, true)) if family.as_ref() == DEFAULT_UI_FONT_FAMILY),
            "expected Ok(({DEFAULT_UI_FONT_FAMILY}, true)), got {result:?}"
        );
    });
}

#[test]
#[cfg(target_os = "windows")]
fn test_platform_text_system_loads_bundled_inter_variable_idempotently() {
    let platform = gpui_platform::current_platform(false);
    let platform_text = platform.text_system();
    let text_system = TextSystem::new(platform_text.clone());

    let first = ensure_default_fonts_registered(&text_system);
    let Ok((resolved_family, _)) = first else {
        panic!("bundled Inter Variable font registration must succeed on platform text system: {first:?}");
    };

    let tokens = TypographyTokens {
        ui_family: resolved_family.clone(),
        ..Default::default()
    };

    for weight in [
        FontWeight::NORMAL,
        FontWeight::MEDIUM,
        FontWeight::SEMIBOLD,
        FontWeight::BOLD,
    ] {
        let ui_font = tokens.ui_font(weight);
        let direct_id = platform_text.font_id(&ui_font);
        assert!(
            direct_id.is_ok(),
            "DirectWrite must resolve {resolved_family} at weight {weight:?} after registration: {direct_id:?}"
        );
    }

    // Calling a second time must be a no-op because the runtime now has the font.
    let second = ensure_default_fonts_registered(&text_system);
    assert!(
        matches!(second, Ok((ref family, false)) if family == &resolved_family),
        "expected second registration to be skipped with {resolved_family}, got {second:?}"
    );
}
