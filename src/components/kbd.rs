use gpui::{
    App, FontWeight, IntoElement, Keystroke, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::theme::{GlassBorderStyle, OrbitTheme, apply_text_step, rgba_hex};

/// Formats a GPUI [`Keystroke`] into human-readable keycap labels (e.g. `["Ctrl", "Shift", "K"]`).
pub fn format_keystroke_parts(keystroke: &Keystroke) -> Vec<SharedString> {
    let mut parts = Vec::with_capacity(5);
    if keystroke.modifiers.control {
        parts.push(SharedString::from("Ctrl"));
    }
    if keystroke.modifiers.alt {
        parts.push(SharedString::from(if cfg!(target_os = "macos") {
            "⌥"
        } else {
            "Alt"
        }));
    }
    if keystroke.modifiers.shift {
        parts.push(SharedString::from("Shift"));
    }
    if keystroke.modifiers.platform {
        parts.push(SharedString::from(if cfg!(target_os = "macos") {
            "⌘"
        } else {
            "Super"
        }));
    }

    let key = match keystroke.key.to_ascii_lowercase().as_str() {
        "escape" => "Esc".to_string(),
        "enter" => "Enter".to_string(),
        "backspace" => "Backspace".to_string(),
        "delete" => "Del".to_string(),
        "tab" => "Tab".to_string(),
        "space" => "Space".to_string(),
        "up" => "↑".to_string(),
        "down" => "↓".to_string(),
        "left" => "←".to_string(),
        "right" => "→".to_string(),
        other if other.len() == 1 => other.to_ascii_uppercase(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        }
    };
    if !key.is_empty() {
        parts.push(SharedString::from(key));
    }
    parts
}

/// Tactile glass keycap badge displaying a keyboard shortcut or key combination.
#[derive(IntoElement)]
pub struct Kbd {
    parts: Vec<SharedString>,
}

impl Kbd {
    /// Creates a single keycap badge from a display label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            parts: vec![label.into()],
        }
    }

    /// Creates a keycap group formatted from a GPUI [`Keystroke`].
    pub fn from_keystroke(keystroke: &Keystroke) -> Self {
        Self {
            parts: format_keystroke_parts(keystroke),
        }
    }
}

impl RenderOnce for Kbd {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let bg = if theme.is_dark {
            rgba_hex(0xffffff, 0.08)
        } else {
            rgba_hex(0x0f172a, 0.06)
        };
        let border = match theme.glass_config.border {
            GlassBorderStyle::Off => rgba_hex(0xffffff, 0.0),
            GlassBorderStyle::Normal => theme.border.default,
            GlassBorderStyle::Clearer => theme.border.strong,
        };
        let radius = px(f32::from(theme.control_radius()).min(6.0));

        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .children(self.parts.into_iter().map(move |part| {
                apply_text_step(
                    div()
                        .px(px(6.0))
                        .py(px(2.0))
                        .min_w(px(20.0))
                        .rounded(radius)
                        .bg(bg)
                        .border_1()
                        .border_color(border)
                        .flex()
                        .items_center()
                        .justify_center(),
                    theme.typography.size_2xs,
                )
                .font(theme.typography.mono_font(FontWeight::MEDIUM))
                .text_color(theme.text.secondary)
                .child(part)
            }))
    }
}
