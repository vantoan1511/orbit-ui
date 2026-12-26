pub mod components;
pub mod theme;

pub use components::badge::{
    Badge, BadgeStyle, BadgeVariant, StatusDot, StatusTone, resolve_badge_style,
    resolve_status_shade,
};
pub use components::button::{
    Button, ButtonClickHandler, ButtonSize, ButtonStyle, ButtonVariant, resolve_button_style,
};
pub use components::input::{
    Input, InputClearHandler, InputSize, InputState, InputStyle, SearchInput, clear_input,
    create_input_state, focus_input, input_focus_handle, resolve_input_style,
};
pub use components::tabs::{
    TabItem, TabSelectHandler, TabStyle, TabVariant, Tabs, resolve_tab_style,
};
pub use components::tooltip::{Tooltip, tooltip_view};
pub use theme::{
    AccentTokens, BorderTokens, BorderWidthTokens, DEFAULT_UI_FONT_FAMILY, OrbitTheme,
    RadiusTokens, SemanticShade, SemanticTokens, SpacingTokens, SurfaceTokens, TextTokens,
    ThemeMode, TypographyScaleStep, TypographyTokens, apply_text_step,
    ensure_default_fonts_registered, rgb_hex, rgba_hex, rgba_u8, tabular_features,
};

/// Registers the bundled Inter Variable font (when missing from the runtime) and initializes
/// the default `OrbitTheme` global on `cx` if not already set.
pub fn init(cx: &mut gpui::App) {
    let resolved_ui_family = match ensure_default_fonts_registered(cx.text_system()) {
        Ok((family, _registered_bundled)) => Some(family),
        Err(err) => {
            eprintln!("orbit-ui: failed to register bundled {DEFAULT_UI_FONT_FAMILY} font: {err}");
            None
        }
    };

    if !cx.has_global::<OrbitTheme>() {
        let mut theme = OrbitTheme::default();
        if let Some(family) = resolved_ui_family {
            theme.typography.ui_family = family;
        }
        cx.set_global(theme);
    }
}

/// Replaces the active `OrbitTheme` global on `cx`.
pub fn set_theme(theme: OrbitTheme, cx: &mut gpui::App) {
    cx.set_global(theme);
}

#[cfg(test)]
#[path = "tests/cargo_isolation.rs"]
mod cargo_isolation_tests;
