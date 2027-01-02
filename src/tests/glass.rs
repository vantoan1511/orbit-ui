use gpui::{TestAppContext, WindowBackgroundAppearance, prelude::*, px};

use super::{
    GlassBackgroundMode, GlassBorderStyle, GlassConfig, GlassTier, compute_outer_shadow_rings,
    directional_shadow_extents, resolve_glass_surface_style, resolve_glass_tokens,
    resolve_glass_window_tint, resolve_overlay_scrim,
};
use crate::components::glass::GlassSurface;
use crate::theme::OrbitTheme;

#[test]
fn test_glass_tokens_differ_across_polarity_and_stay_translucent() {
    let dark = resolve_glass_tokens(true);
    let light = resolve_glass_tokens(false);

    assert_ne!(dark.window_tint, light.window_tint);
    assert_ne!(dark.floating_top, light.floating_top);
    assert!(dark.window_tint.a > 0.0 && dark.window_tint.a < 1.0);
    assert!(light.window_tint.a > 0.0 && light.window_tint.a < 1.0);
    assert!(dark.floating_top.a > dark.floating_bottom.a);
    assert!(light.floating_top.a > light.floating_bottom.a);
}

#[test]
fn test_glass_surface_style_escalates_with_tier_and_spring_lift() {
    let theme = OrbitTheme::dark().with_glass_config(GlassConfig {
        border: GlassBorderStyle::Normal,
        ..GlassConfig::default()
    });
    let subtle = resolve_glass_surface_style(GlassTier::Subtle, 0.0, None, &theme);
    let floating = resolve_glass_surface_style(GlassTier::Floating, 0.0, None, &theme);
    let lifted = resolve_glass_surface_style(GlassTier::Floating, 1.0, None, &theme);
    let pill = resolve_glass_surface_style(GlassTier::Pill, 0.0, None, &theme);

    assert!(floating.fill_top.a > subtle.fill_top.a);
    assert!(lifted.fill_top.a > floating.fill_top.a);
    assert!(lifted.border.a > floating.border.a);
    assert_eq!(pill.radius, theme.radius.pill);
    // Subtle single top hairline highlight only when border != Off (zero all-around edge glare).
    assert_eq!(subtle.inset_shadows.len(), 1);
    assert!(subtle.inset_shadows.iter().all(|s| s.inset));
    assert_eq!(floating.inset_shadows.len(), 1);
    assert!(floating.inset_shadows.iter().all(|s| s.inset));

    // Default GlassConfig uses Border::Off, 50% tint, 50% shadows, 50% round corners.
    let default_theme = OrbitTheme::dark();
    assert_eq!(default_theme.glass_config.tint, 0.50);
    assert_eq!(default_theme.glass_config.shadows, 0.50);
    assert_eq!(default_theme.glass_config.round_corners, 0.50);
    assert_eq!(default_theme.glass_config.border, GlassBorderStyle::Off);
    let default_floating =
        resolve_glass_surface_style(GlassTier::Floating, 0.0, None, &default_theme);
    assert!(default_floating.inset_shadows.is_empty());
    assert_eq!(default_floating.border.a, 0.0);

    // Outer-only halo shadow scales across tiers and spring lift without darkening interior fill.
    let (Some(subtle_outer), Some(floating_outer), Some(lifted_outer)) = (
        subtle.outer_shadow,
        floating.outer_shadow,
        lifted.outer_shadow,
    ) else {
        panic!("default shadows > 0 should resolve outer_shadow");
    };
    assert!(floating_outer.blur > subtle_outer.blur);
    assert!(floating_outer.color.a > subtle_outer.color.a);
    assert!(lifted_outer.blur > floating_outer.blur);
    assert!(lifted_outer.color.a > floating_outer.color.a);

    // Non-finite or negative lift must be sanitized cleanly.
    let nan_lift = resolve_glass_surface_style(GlassTier::Floating, f32::NAN, None, &theme);
    assert_eq!(nan_lift.fill_top, floating.fill_top);
}

#[test]
fn test_glass_surface_accent_tint_shifts_fill_and_rim() {
    let theme = OrbitTheme::dark().with_glass_config(GlassConfig {
        border: GlassBorderStyle::Normal,
        ..GlassConfig::default()
    });
    let plain = resolve_glass_surface_style(GlassTier::Floating, 0.0, None, &theme);
    let tinted =
        resolve_glass_surface_style(GlassTier::Floating, 0.0, Some(theme.accent.accent), &theme);

    assert_ne!(tinted.fill_top, plain.fill_top);
    assert_ne!(tinted.border, plain.border);
}

#[test]
fn test_glass_config_controls_tint_shadows_corners_and_border() {
    let base = OrbitTheme::dark();
    let low_tint = base.with_glass_config(GlassConfig {
        tint: 0.0,
        shadows: 0.0,
        round_corners: 0.0,
        border: GlassBorderStyle::Off,
    });
    let high_tint = base.with_glass_config(GlassConfig {
        tint: 1.0,
        shadows: 1.0,
        round_corners: 1.0,
        border: GlassBorderStyle::Clearer,
    });

    assert_eq!(
        GlassBackgroundMode::Wallpaper.window_background_appearance(),
        WindowBackgroundAppearance::MicaAltBackdrop
    );
    assert_eq!(
        resolve_glass_window_tint(&low_tint, GlassBackgroundMode::Wallpaper).a,
        0.0
    );
    assert_eq!(
        resolve_glass_window_tint(&low_tint, GlassBackgroundMode::Live).a,
        0.0
    );
    assert_eq!(
        resolve_glass_window_tint(&low_tint, GlassBackgroundMode::Solid).a,
        1.0
    );
    assert!(
        resolve_glass_window_tint(&high_tint, GlassBackgroundMode::Live).a
            > resolve_glass_window_tint(&low_tint, GlassBackgroundMode::Live).a
    );
    assert!(
        resolve_glass_window_tint(&base, GlassBackgroundMode::Wallpaper).a
            < resolve_glass_window_tint(&base, GlassBackgroundMode::Live).a
    );

    let off_style = resolve_glass_surface_style(GlassTier::Floating, 0.0, None, &low_tint);
    let max_style = resolve_glass_surface_style(GlassTier::Floating, 0.0, None, &high_tint);

    assert_eq!(off_style.border.a, 0.0);
    assert!(max_style.border.a > 0.15);
    assert_eq!(off_style.radius, px(0.0));
    assert!(max_style.radius > px(20.0));
    // shadows = 0.0 and border = Off strips both outer halo shadows and inset rim highlights.
    assert!(off_style.inset_shadows.is_empty());
    assert!(off_style.outer_shadow.is_none());
    assert_eq!(max_style.inset_shadows.len(), 1);
    let Some(max_outer) = max_style.outer_shadow else {
        panic!("shadows = 1.0 should produce layered outer shadow");
    };
    assert!(max_outer.blur > px(20.0));
    assert!(max_outer.color.a > 0.20 && max_outer.color.a <= 0.42);

    // Changing only `shadows` from 0.0 -> 1.0 must never darken the interior glass fill.
    let zero_shadow_theme = base.with_glass_config(GlassConfig {
        shadows: 0.0,
        ..GlassConfig::default()
    });
    let full_shadow_theme = base.with_glass_config(GlassConfig {
        shadows: 1.0,
        ..GlassConfig::default()
    });
    let zero_style = resolve_glass_surface_style(GlassTier::Subtle, 0.0, None, &zero_shadow_theme);
    let full_style = resolve_glass_surface_style(GlassTier::Subtle, 0.0, None, &full_shadow_theme);
    assert_eq!(zero_style.fill_top, full_style.fill_top);
    assert_eq!(zero_style.fill_bottom, full_style.fill_bottom);
    assert!(zero_style.outer_shadow.is_none());
    assert!(full_style.outer_shadow.is_some());
}

#[test]
fn test_elevated_glass_tier_balances_translucency_and_legibility_across_tints_and_polarities() {
    for base in [OrbitTheme::dark(), OrbitTheme::light()] {
        let floor = if base.is_dark { 0.93 } else { 0.95 };
        for tint in [0.0_f32, 0.16, 0.50, 1.0] {
            let theme = base.with_glass_config(GlassConfig {
                tint,
                ..GlassConfig::default()
            });
            let style = resolve_glass_surface_style(GlassTier::Elevated, 0.0, None, &theme);
            assert!(
                style.fill_top.a >= floor && style.fill_top.a <= 1.0,
                "elevated fill_top alpha {} out of readable glass range at tint={tint}",
                style.fill_top.a
            );
            assert!(
                style.fill_bottom.a >= floor && style.fill_bottom.a <= 1.0,
                "elevated fill_bottom alpha {} out of readable glass range at tint={tint}",
                style.fill_bottom.a
            );
        }

        // Default glass tint stays slightly translucent (not flat 1.0 opaque) while blocking ghost text.
        let default_glass = base.with_glass_config(GlassConfig::default());
        let glass_style = resolve_glass_surface_style(GlassTier::Elevated, 0.0, None, &default_glass);
        assert!(glass_style.fill_top.a >= floor && glass_style.fill_top.a < 0.995);
        assert!(glass_style.fill_bottom.a >= floor && glass_style.fill_bottom.a < 0.995);
        // Elevated retains a subtle optical hairline rim and soft top bevel even when Border::Off.
        assert!(
            glass_style.border.a > 0.05 && glass_style.border.a < 0.16,
            "expected subtle optical rim for Elevated under Border::Off, got {}",
            glass_style.border.a
        );
        assert_eq!(glass_style.inset_shadows.len(), 1);
        assert!(glass_style.inset_shadows[0].inset);
        // Floating remains strictly borderless under Border::Off.
        let floating_default =
            resolve_glass_surface_style(GlassTier::Floating, 0.0, None, &default_glass);
        assert_eq!(floating_default.border.a, 0.0);
        assert!(floating_default.inset_shadows.is_empty());

        // Flat solid tint (1.0) resolves to fully opaque elevated overlays.
        let flat_theme = base.with_glass_config(GlassConfig::flat());
        let flat_style = resolve_glass_surface_style(GlassTier::Elevated, 0.0, None, &flat_theme);
        assert_eq!(flat_style.fill_top.a, 1.0);
        assert_eq!(flat_style.fill_bottom.a, 1.0);

        // Even if a host supplies a low-alpha `surface.bg_overlay`, Elevated clamps above the
        // readability floor so popovers and dropdown menus never bleed underlying text through.
        let mut leaky_theme = base.clone();
        leaky_theme.surface.bg_overlay.a = 0.25;
        let clamped = resolve_glass_surface_style(GlassTier::Elevated, 0.0, None, &leaky_theme);
        assert!(clamped.fill_top.a >= floor);
        assert!(clamped.fill_bottom.a >= floor);
    }

    // Dark elevated overlays apply a subtle cool sky-lit top sheen over `bg_overlay`.
    let dark_elevated = resolve_glass_surface_style(GlassTier::Elevated, 0.0, None, &OrbitTheme::dark());
    assert!(dark_elevated.fill_top.r > dark_elevated.fill_bottom.r);
    assert!(dark_elevated.fill_top.b > dark_elevated.fill_bottom.b);

    // Directional layered shadows cast mostly downward (top < side < bottom).
    let (top, side, bottom) = directional_shadow_extents(16.0);
    assert!(top < side && side < bottom);
}

#[test]
fn test_resolve_overlay_scrim_adapts_to_polarity_and_tint_and_sanitizes_nan() {
    for base in [OrbitTheme::dark(), OrbitTheme::light()] {
        let (min_a, max_a) = if base.is_dark { (0.35, 0.72) } else { (0.25, 0.52) };
        let low_tint = base.with_glass_config(GlassConfig {
            tint: 0.0,
            ..GlassConfig::default()
        });
        let high_tint = base.with_glass_config(GlassConfig {
            tint: 1.0,
            ..GlassConfig::default()
        });
        let scrim_low = resolve_overlay_scrim(&low_tint);
        let scrim_high = resolve_overlay_scrim(&high_tint);

        assert!(
            scrim_low.a > scrim_high.a,
            "expected stronger scrim at tint=0.0 ({}) than tint=1.0 ({})",
            scrim_low.a,
            scrim_high.a
        );
        assert!(scrim_low.a >= min_a && scrim_low.a <= max_a);
        assert!(scrim_high.a >= min_a && scrim_high.a <= max_a);

        // NaN tint must be sanitized cleanly without producing NaN channels.
        let mut nan_theme = base.clone();
        nan_theme.glass_config.tint = f32::NAN;
        let scrim_nan = resolve_overlay_scrim(&nan_theme);
        assert!(scrim_nan.r.is_finite() && scrim_nan.g.is_finite() && scrim_nan.b.is_finite());
        assert!(scrim_nan.a.is_finite() && scrim_nan.a >= min_a && scrim_nan.a <= max_a);
    }
}

#[test]
fn test_outer_shadow_rings_composite_to_exact_peak_alpha_and_decay_monotonically() {
    assert!(compute_outer_shadow_rings(0.0, 0.4).is_empty());
    assert!(compute_outer_shadow_rings(20.0, 0.0).is_empty());
    assert!(compute_outer_shadow_rings(f32::NAN, 0.4).is_empty());
    assert!(compute_outer_shadow_rings(20.0, f32::INFINITY).is_empty());

    let peak = 0.46_f32;
    let rings = compute_outer_shadow_rings(28.0, peak);
    assert!(rings.len() >= 10);

    // Spreads strictly increase up to blur radius and every per-ring alpha stays in (0, 1).
    for pair in rings.windows(2) {
        assert!(pair[1].spread_px > pair[0].spread_px);
    }
    assert!((rings[rings.len() - 1].spread_px - 28.0).abs() < 1e-3);
    assert!(rings.iter().all(|r| r.alpha > 0.0 && r.alpha < 1.0));

    // Porter-Duff `over` composite of all rings at the inner edge reproduces `peak` exactly.
    let mut transmittance = 1.0_f32;
    for ring in &rings {
        transmittance *= 1.0 - ring.alpha;
    }
    let composited_inner = 1.0 - transmittance;
    assert!(
        (composited_inner - peak).abs() < 1e-3,
        "expected inner alpha {peak}, got {composited_inner}"
    );

    // Outermost ring fades softly toward zero.
    assert!(rings[rings.len() - 1].alpha < 0.05);
}

#[gpui::test]
fn test_glass_surface_component_renders_children_and_custom_style(cx: &mut TestAppContext) {
    cx.update(crate::init);

    let (_view, cx) = cx.add_window_view(|_window, _cx| {
        struct Host;
        impl Render for Host {
            fn render(&mut self, _window: &mut gpui::Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
                GlassSurface::with_tier(GlassTier::Pill)
                    .lift(0.6)
                    .p(px(12.0))
                    .child("Frosted Pill")
            }
        }
        Host
    });

    cx.run_until_parked();
}

#[gpui::test]
fn test_glass_background_mode_apply_to_window_cycles_cleanly(cx: &mut TestAppContext) {
    cx.update(crate::init);

    let (_view, cx) = cx.add_window_view(|window, _cx| {
        for mode in [
            GlassBackgroundMode::Live,
            GlassBackgroundMode::Wallpaper,
            GlassBackgroundMode::Live,
            GlassBackgroundMode::Solid,
            GlassBackgroundMode::Wallpaper,
        ] {
            mode.apply_to_window(window);
        }

        struct Host;
        impl Render for Host {
            fn render(
                &mut self,
                _window: &mut gpui::Window,
                _cx: &mut gpui::Context<Self>,
            ) -> impl IntoElement {
                GlassSurface::new().child("Backdrop Ready")
            }
        }
        Host
    });

    cx.run_until_parked();
}
