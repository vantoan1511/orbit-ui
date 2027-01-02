pub mod color;
pub mod glass;
pub mod spacing;
pub mod typography;
pub mod wallpaper;

pub use color::{
    AccentTokens, BorderTokens, SemanticShade, SemanticTokens, SurfaceTokens, TextTokens,
    resolve_accent_tokens, resolve_accent_tokens_from_hex, resolve_noir_palette,
    resolve_on_accent_color, resolve_semantic_tokens, rgb_hex, rgba_hex, rgba_u8,
};
pub use glass::{
    GlassBackgroundMode, GlassBorderStyle, GlassConfig, GlassOuterShadow, GlassSurfaceStyle,
    GlassTier, GlassTokens, OuterShadowRing, compute_outer_shadow_rings, paint_outer_glass_shadow,
    resolve_glass_surface_style, resolve_glass_tokens, resolve_glass_window_tint,
    resolve_overlay_scrim,
};
pub use spacing::{BorderWidthTokens, RadiusTokens, SpacingTokens};
pub use typography::{
    DEFAULT_UI_FONT_FAMILY, TypographyScaleStep, TypographyTokens, apply_text_step,
    ensure_default_fonts_registered, tabular_features,
};
pub use wallpaper::{
    WallpaperBackdrop, WallpaperViewportRect, build_wallpaper_backdrop_from_bytes,
    compute_wallpaper_viewport_rect, detect_image_format, load_system_wallpaper_backdrop,
    load_wallpaper_backdrop_from_path, system_wallpaper_path, wallpaper_viewport_rect_for_window,
};

use gpui::{App, Global, Pixels, Rgba, Styled, WindowAppearance, px};

use crate::motion::MotionConfig;

/// Theme polarity preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeMode {
    /// Resolves whether dark mode is active given the OS window appearance.
    pub fn resolve_is_dark(self, window_appearance: WindowAppearance) -> bool {
        match self {
            Self::Dark => true,
            Self::Light => false,
            Self::System => matches!(
                window_appearance,
                WindowAppearance::Dark | WindowAppearance::VibrantDark
            ),
        }
    }
}

/// Root GPUI theme global holding Orbit's Noir tokens, spacing, radii, and typography.
#[derive(Debug, Clone)]
pub struct OrbitTheme {
    pub mode: ThemeMode,
    pub is_dark: bool,
    pub surface: SurfaceTokens,
    pub border: BorderTokens,
    pub border_width: BorderWidthTokens,
    pub text: TextTokens,
    pub accent: AccentTokens,
    pub semantic: SemanticTokens,
    pub glass: GlassTokens,
    pub glass_config: GlassConfig,
    pub motion: MotionConfig,
    pub spacing: SpacingTokens,
    pub radius: RadiusTokens,
    pub typography: TypographyTokens,
}

impl Global for OrbitTheme {}

impl Default for OrbitTheme {
    fn default() -> Self {
        Self::dark()
    }
}

impl OrbitTheme {
    /// Constructs the canonical Noir dark theme.
    pub fn dark() -> Self {
        Self::resolve(ThemeMode::Dark, WindowAppearance::Dark)
    }

    /// Constructs the canonical Noir light theme.
    pub fn light() -> Self {
        Self::resolve(ThemeMode::Light, WindowAppearance::Light)
    }

    /// Resolves a complete `OrbitTheme` for `mode` and the current `window_appearance`.
    pub fn resolve(mode: ThemeMode, window_appearance: WindowAppearance) -> Self {
        let is_dark = mode.resolve_is_dark(window_appearance);
        let (surface, border, text) = resolve_noir_palette(is_dark);
        let accent = resolve_accent_tokens(is_dark);
        let semantic = resolve_semantic_tokens(is_dark);
        let glass = resolve_glass_tokens(is_dark);

        Self {
            mode,
            is_dark,
            surface,
            border,
            border_width: BorderWidthTokens::default(),
            text,
            accent,
            semantic,
            glass,
            glass_config: GlassConfig::default(),
            motion: MotionConfig::default(),
            spacing: SpacingTokens::default(),
            radius: RadiusTokens::default(),
            typography: TypographyTokens::default(),
        }
    }

    /// Returns the registered `OrbitTheme` global from `cx`.
    pub fn get(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    /// Returns the registered `OrbitTheme` global if `orbit_ui::init` has been called.
    pub fn try_get(cx: &App) -> Option<&Self> {
        cx.try_global::<Self>()
    }

    /// Returns a new theme resolved for `mode` and `window_appearance`, preserving typography
    /// and glass configuration.
    pub fn with_mode(&self, mode: ThemeMode, window_appearance: WindowAppearance) -> Self {
        let mut resolved = Self::resolve(mode, window_appearance);
        resolved.typography = self.typography.clone();
        resolved.glass_config = self.glass_config;
        resolved.motion = self.motion;
        resolved
    }

    /// Resolves interactive control corner radius (`Button`, `Input`, `Tabs`, `SegmentedControl`),
    /// scaling smoothly with [`GlassConfig::round_corners`].
    pub fn control_radius(&self) -> Pixels {
        let corners = self.glass_config.sanitized().round_corners;
        px(crate::motion::lerp(2.0, 18.0, corners))
    }

    /// Resolves pill corner radius (`Badge`, `SegmentedControl`, capsules), collapsing toward
    /// crisp corners when [`GlassConfig::round_corners`] is near zero.
    pub fn pill_radius(&self) -> Pixels {
        let corners = self.glass_config.sanitized().round_corners;
        if corners < 0.08 {
            px(4.0)
        } else {
            self.radius.pill
        }
    }

    /// Resolves a control hairline rim color according to [`GlassConfig::border`].
    pub fn control_border(&self) -> Rgba {
        match self.glass_config.border {
            GlassBorderStyle::Off => Rgba {
                a: 0.0,
                ..self.glass.border_rim
            },
            GlassBorderStyle::Normal => self.glass.border_rim,
            GlassBorderStyle::Clearer => Rgba {
                a: (self.glass.border_rim.a * 2.15).clamp(0.0, 1.0),
                ..self.glass.border_rim
            },
        }
    }

    /// Returns a clone with updated [`GlassConfig`] (tint, shadows, round corners, border style).
    pub fn with_glass_config(&self, config: GlassConfig) -> Self {
        let mut next = self.clone();
        next.glass_config = config.sanitized();
        next
    }

    /// Returns a clone with updated [`MotionConfig`] (`MotionPreference`, `SpringCharacter`, `MotionSpeed`).
    pub fn with_motion_config(&self, motion: MotionConfig) -> Self {
        let mut next = self.clone();
        next.motion = motion;
        next
    }

    /// Returns a clone whose accent ramp and `on_accent` contrast derive from `accent_hex`.
    pub fn with_accent_hex(&self, accent_hex: u32) -> Self {
        let mut next = self.clone();
        next.accent = resolve_accent_tokens_from_hex(accent_hex, self.is_dark);
        next.text.on_accent = resolve_on_accent_color(accent_hex);
        next
    }

    /// Returns a clone with `ui_family` updated on `typography`.
    pub fn with_ui_font_family(&self, family: impl Into<gpui::SharedString>) -> Self {
        let mut next = self.clone();
        next.typography.ui_family = family.into();
        next
    }

    /// Returns a theme with the opposite polarity (`Dark` <-> `Light`), preserving typography.
    pub fn toggle_polarity(&self) -> Self {
        if self.is_dark {
            self.with_mode(ThemeMode::Light, WindowAppearance::Light)
        } else {
            self.with_mode(ThemeMode::Dark, WindowAppearance::Dark)
        }
    }

    /// Applies canonical card surface, 1px hairline border, and card radius.
    pub fn style_card<E: Styled>(&self, el: E) -> E {
        el.bg(self.surface.bg_card)
            .border_1()
            .border_color(self.border.card)
            .rounded(self.radius.card)
    }

    /// Applies canonical control surface, 1px hairline border, and control radius.
    pub fn style_control<E: Styled>(&self, el: E) -> E {
        el.bg(self.surface.bg_elevated)
            .border_1()
            .border_color(self.border.default)
            .rounded(self.radius.control)
    }

    /// Applies canonical overlay surface, strong 1px hairline border, and card radius.
    pub fn style_overlay<E: Styled>(&self, el: E) -> E {
        el.bg(self.surface.bg_overlay)
            .border_1()
            .border_color(self.border.strong)
            .rounded(self.radius.card)
    }

    /// Applies translucent glass gradient, hairline rim, and inset specular highlight.
    ///
    /// Use [`crate::GlassSurface`] for full outer-only elevation shadows without interior bleed.
    pub fn style_glass<E: Styled>(&self, el: E, tier: GlassTier) -> E {
        let style = resolve_glass_surface_style(tier, 0.0, None, self);
        el.bg(style.background())
            .border_1()
            .border_color(style.border)
            .rounded(style.radius)
            .shadow(style.inset_shadows)
    }
}

#[cfg(test)]
#[path = "../tests/theme.rs"]
mod tests;
