use std::borrow::Cow;
use std::sync::Arc;

use gpui::{
    Font, FontFallbacks, FontFeatures, FontStyle, FontWeight, Pixels, SharedString, Styled,
    TextSystem, px,
};

/// Default UI font family name matching the bundled Inter Variable font on the current platform.
///
/// Windows DirectWrite exposes Inter v4's variable font under its WWS family name
/// (`"Inter Variable Text"`) due to the `opsz` STAT axis, while CoreText and Fontconfig expose
/// `"Inter Variable"`.
#[cfg(target_os = "windows")]
pub const DEFAULT_UI_FONT_FAMILY: &str = "Inter Variable Text";

/// Default UI font family name matching the bundled Inter Variable font on the current platform.
#[cfg(not(target_os = "windows"))]
pub const DEFAULT_UI_FONT_FAMILY: &str = "Inter Variable";

/// Inter variable family names recognized in the runtime environment before loading bundled fonts.
const INTER_VAR_FAMILY_CANDIDATES: &[&str] =
    &["Inter var", "Inter Variable", "Inter Variable Text"];

const BUNDLED_INTER_VARIABLE_REGULAR: &[u8] =
    include_bytes!("../../assets/fonts/InterVariable.ttf");
const BUNDLED_INTER_VARIABLE_ITALIC: &[u8] =
    include_bytes!("../../assets/fonts/InterVariable-Italic.ttf");

fn find_installed_inter_var_family(text_system: &TextSystem) -> Option<SharedString> {
    let available = text_system.all_font_names();
    INTER_VAR_FAMILY_CANDIDATES.iter().find_map(|candidate| {
        available
            .iter()
            .find(|name| name.eq_ignore_ascii_case(candidate))
            .cloned()
            .map(SharedString::from)
    })
}

/// Ensures an Inter variable font family is available on `text_system`, registering the bundled
/// Inter Variable Regular & Italic faces only when the runtime does not already provide one.
///
/// Returns `(family_name, registered_bundled)` where `family_name` is the exact font family name
/// exposed by `text_system` (or [`DEFAULT_UI_FONT_FAMILY`] on headless/noop text systems), and
/// `registered_bundled` is `true` iff the bundled font bytes were added in this call.
pub fn ensure_default_fonts_registered(
    text_system: &TextSystem,
) -> gpui::Result<(SharedString, bool)> {
    if let Some(existing_family) = find_installed_inter_var_family(text_system) {
        return Ok((existing_family, false));
    }

    text_system.add_fonts(vec![
        Cow::Borrowed(BUNDLED_INTER_VARIABLE_REGULAR),
        Cow::Borrowed(BUNDLED_INTER_VARIABLE_ITALIC),
    ])?;

    let resolved_family = find_installed_inter_var_family(text_system)
        .unwrap_or_else(|| SharedString::from(DEFAULT_UI_FONT_FAMILY));

    Ok((resolved_family, true))
}

/// Returns OpenType font features enabling tabular numerals (`tnum = 1`).
pub fn tabular_features() -> FontFeatures {
    FontFeatures(Arc::new(vec![("tnum".to_string(), 1)]))
}

/// Paired font size and line-height for a typography scale step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypographyScaleStep {
    pub font_size: Pixels,
    pub line_height: Pixels,
}

/// Canonical Orbit UI and monospace typography tokens.
#[derive(Debug, Clone)]
pub struct TypographyTokens {
    pub ui_family: SharedString,
    pub ui_fallbacks: FontFallbacks,
    pub mono_family: SharedString,
    pub mono_fallbacks: FontFallbacks,
    pub size_3xs: TypographyScaleStep,
    pub size_2xs: TypographyScaleStep,
    pub size_xs: TypographyScaleStep,
    pub size_sm: TypographyScaleStep,
    pub size_base: TypographyScaleStep,
    pub size_lg: TypographyScaleStep,
    pub size_xl: TypographyScaleStep,
    pub control_height_sm: Pixels,
    pub control_height_md: Pixels,
    pub control_padding_x_sm: Pixels,
    pub control_padding_x_md: Pixels,
}

impl Default for TypographyTokens {
    fn default() -> Self {
        Self {
            ui_family: SharedString::from(DEFAULT_UI_FONT_FAMILY),
            ui_fallbacks: FontFallbacks::from_fonts(vec![
                "Inter var".to_string(),
                "Inter Variable".to_string(),
                "Inter".to_string(),
                "Manrope".to_string(),
                ".SystemUIFont".to_string(),
            ]),
            mono_family: SharedString::from("Geist Mono"),
            mono_fallbacks: FontFallbacks::from_fonts(vec![
                "JetBrains Mono".to_string(),
                "Cascadia Code".to_string(),
                "Fira Code".to_string(),
                "Consolas".to_string(),
            ]),
            size_3xs: TypographyScaleStep {
                font_size: px(10.0),
                line_height: px(12.0),
            },
            size_2xs: TypographyScaleStep {
                font_size: px(11.0),
                line_height: px(14.0),
            },
            size_xs: TypographyScaleStep {
                font_size: px(12.0),
                line_height: px(16.0),
            },
            size_sm: TypographyScaleStep {
                font_size: px(13.0),
                line_height: px(18.0),
            },
            size_base: TypographyScaleStep {
                font_size: px(14.0),
                line_height: px(20.0),
            },
            size_lg: TypographyScaleStep {
                font_size: px(16.0),
                line_height: px(24.0),
            },
            size_xl: TypographyScaleStep {
                font_size: px(18.0),
                line_height: px(24.0),
            },
            control_height_sm: px(32.0),
            control_height_md: px(36.0),
            control_padding_x_sm: px(10.0),
            control_padding_x_md: px(12.0),
        }
    }
}

impl TypographyTokens {
    /// Standard UI font for prose, labels, and names (proportional numerals).
    pub fn ui_font(&self, weight: FontWeight) -> Font {
        Font {
            family: self.ui_family.clone(),
            features: FontFeatures::default(),
            fallbacks: Some(self.ui_fallbacks.clone()),
            weight,
            style: FontStyle::Normal,
        }
    }

    /// UI font with OpenType `tnum` enabled for KPI counters and numeric UI summaries.
    pub fn tabular_ui_font(&self, weight: FontWeight) -> Font {
        Font {
            family: self.ui_family.clone(),
            features: tabular_features(),
            fallbacks: Some(self.ui_fallbacks.clone()),
            weight,
            style: FontStyle::Normal,
        }
    }

    /// Monospace font with OpenType `tnum` always enabled for numeric/technical columns and code.
    pub fn mono_font(&self, weight: FontWeight) -> Font {
        Font {
            family: self.mono_family.clone(),
            features: tabular_features(),
            fallbacks: Some(self.mono_fallbacks.clone()),
            weight,
            style: FontStyle::Normal,
        }
    }
}

/// Applies font size and line height from a `TypographyScaleStep` onto a styled element.
pub fn apply_text_step<E: Styled>(el: E, step: TypographyScaleStep) -> E {
    el.text_size(step.font_size).line_height(step.line_height)
}

#[cfg(test)]
#[path = "../tests/typography.rs"]
mod tests;
