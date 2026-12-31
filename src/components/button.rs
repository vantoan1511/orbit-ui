use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, RenderOnce, Rgba, SharedString, Window,
    div, prelude::*, px,
};

use crate::components::TRANSPARENT_RGBA;
use crate::components::render_shortcut_chip;
use crate::components::tooltip::{Tooltip, tooltip_view};
use crate::theme::{OrbitTheme, apply_text_step, rgba_hex, rgba_u8};

/// Click callback invoked when an interactive [`Button`] is activated.
pub type ButtonClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Visual hierarchy variants for [`Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonVariant {
    Primary,
    #[default]
    Secondary,
    Outline,
    Ghost,
    Danger,
}

/// Vertical density and padding sizes for [`Button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ButtonSize {
    Xs,
    Sm,
    #[default]
    Md,
}

/// Resolved token colors for rendering a [`Button`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonStyle {
    pub bg: Rgba,
    pub hover_bg: Rgba,
    pub active_bg: Rgba,
    pub fg: Rgba,
    pub border: Rgba,
    pub shortcut_bg: Rgba,
    pub shortcut_fg: Rgba,
}

/// Resolves surface, hover, active, foreground, border, and shortcut chip colors for a [`Button`].
pub fn resolve_button_style(
    variant: ButtonVariant,
    disabled: bool,
    loading: bool,
    theme: &OrbitTheme,
) -> ButtonStyle {
    if disabled || loading {
        let bg = match variant {
            ButtonVariant::Ghost | ButtonVariant::Outline => TRANSPARENT_RGBA,
            ButtonVariant::Primary | ButtonVariant::Secondary | ButtonVariant::Danger => {
                if theme.is_dark {
                    rgba_hex(0xffffff, 0.06)
                } else {
                    rgba_hex(0x0f172a, 0.05)
                }
            }
        };
        let border = match variant {
            ButtonVariant::Ghost => TRANSPARENT_RGBA,
            ButtonVariant::Primary
            | ButtonVariant::Secondary
            | ButtonVariant::Outline
            | ButtonVariant::Danger => theme.control_border(),
        };
        return ButtonStyle {
            bg,
            hover_bg: bg,
            active_bg: bg,
            fg: theme.text.disabled,
            border,
            shortcut_bg: bg,
            shortcut_fg: theme.text.disabled,
        };
    }

    match variant {
        ButtonVariant::Primary => ButtonStyle {
            bg: theme.accent.accent,
            hover_bg: theme.accent.hover,
            active_bg: theme.accent.active,
            fg: theme.text.on_accent,
            border: theme.control_border(),
            shortcut_bg: rgba_u8(0, 0, 0, 0.18),
            shortcut_fg: theme.text.on_accent,
        },
        ButtonVariant::Secondary => {
            let (bg, hover_bg, active_bg, shortcut_bg) = if theme.is_dark {
                (
                    rgba_hex(0xffffff, 0.11),
                    rgba_hex(0xffffff, 0.18),
                    rgba_hex(0xffffff, 0.24),
                    rgba_hex(0xffffff, 0.08),
                )
            } else {
                (
                    rgba_hex(0x0f172a, 0.07),
                    rgba_hex(0x0f172a, 0.12),
                    rgba_hex(0x0f172a, 0.17),
                    rgba_hex(0x0f172a, 0.06),
                )
            };
            ButtonStyle {
                bg,
                hover_bg,
                active_bg,
                fg: theme.text.primary,
                border: theme.control_border(),
                shortcut_bg,
                shortcut_fg: theme.text.secondary,
            }
        }
        ButtonVariant::Outline => {
            let (hover_bg, active_bg, border) = if theme.is_dark {
                (
                    rgba_hex(0xffffff, 0.10),
                    rgba_hex(0xffffff, 0.16),
                    rgba_hex(0xffffff, 0.18),
                )
            } else {
                (
                    rgba_hex(0x0f172a, 0.06),
                    rgba_hex(0x0f172a, 0.11),
                    rgba_hex(0x0f172a, 0.18),
                )
            };
            ButtonStyle {
                bg: TRANSPARENT_RGBA,
                hover_bg,
                active_bg,
                fg: theme.text.primary,
                border,
                shortcut_bg: hover_bg,
                shortcut_fg: theme.text.secondary,
            }
        }
        ButtonVariant::Ghost => {
            let (hover_bg, active_bg) = if theme.is_dark {
                (rgba_hex(0xffffff, 0.10), rgba_hex(0xffffff, 0.16))
            } else {
                (rgba_hex(0x0f172a, 0.07), rgba_hex(0x0f172a, 0.12))
            };
            ButtonStyle {
                bg: TRANSPARENT_RGBA,
                hover_bg,
                active_bg,
                fg: theme.text.secondary,
                border: TRANSPARENT_RGBA,
                shortcut_bg: hover_bg,
                shortcut_fg: theme.text.muted,
            }
        }
        ButtonVariant::Danger => {
            let solid = theme.semantic.danger.solid;
            ButtonStyle {
                bg: solid,
                hover_bg: Rgba { a: 0.88, ..solid },
                active_bg: Rgba { a: 0.78, ..solid },
                fg: theme.text.on_accent,
                border: theme.control_border(),
                shortcut_bg: rgba_u8(0, 0, 0, 0.16),
                shortcut_fg: theme.text.on_accent,
            }
        }
    }
}

/// Core interactive button atom styled strictly via `OrbitTheme`.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: Option<SharedString>,
    leading: Option<gpui::AnyElement>,
    trailing: Option<gpui::AnyElement>,
    variant: ButtonVariant,
    size: ButtonSize,
    selected: bool,
    disabled: bool,
    loading: bool,
    full_width: bool,
    shortcut_hint: Option<SharedString>,
    tooltip: Option<Tooltip>,
    on_click: Option<ButtonClickHandler>,
}

impl Button {
    /// Creates a medium secondary button with `id` and `label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: Some(label.into()),
            leading: None,
            trailing: None,
            variant: ButtonVariant::Secondary,
            size: ButtonSize::Md,
            selected: false,
            disabled: false,
            loading: false,
            full_width: false,
            shortcut_hint: None,
            tooltip: None,
            on_click: None,
        }
    }

    /// Creates an icon-only square button with `id` and an icon element.
    pub fn icon(id: impl Into<ElementId>, icon: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            label: None,
            leading: Some(icon.into_any_element()),
            trailing: None,
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            selected: false,
            disabled: false,
            loading: false,
            full_width: false,
            shortcut_hint: None,
            tooltip: None,
            on_click: None,
        }
    }

    /// Sets a leading icon or inline element rendered before the label.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// Sets a trailing icon or inline element rendered after the label.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Sets the visual hierarchy variant (`Primary`, `Secondary`, `Outline`, `Ghost`, or `Danger`).
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the button height and horizontal padding (`Xs`, `Sm`, or `Md`).
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Highlights the button in its active/selected accent state (useful for filter or toggle triggers).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Stretches the button to fill its container width.
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Disables pointer interaction and renders disabled typography tokens.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the button as busy, suppressing interaction and showing a loading indicator.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Displays an inline monospace shortcut hint chip inside the button.
    pub fn shortcut_hint(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut_hint = Some(shortcut.into());
        self
    }

    /// Attaches a hover [`Tooltip`] to the button.
    pub fn tooltip(mut self, tooltip: Tooltip) -> Self {
        self.tooltip = Some(tooltip);
        self
    }

    /// Registers a click callback executed only when `is_interactive()` is true.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Returns `true` when the button is neither disabled nor loading.
    pub fn is_interactive(&self) -> bool {
        !self.disabled && !self.loading
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let mut style = resolve_button_style(self.variant, self.disabled, self.loading, theme);
        let interactive = self.is_interactive();

        if self.selected && interactive {
            style.bg = theme.accent.soft;
            style.fg = theme.accent.accent;
            style.border = theme.accent.accent;
        }

        let (height, padding_x, text_step) = match self.size {
            ButtonSize::Xs => (px(24.0), theme.spacing.xs, theme.typography.size_2xs),
            ButtonSize::Sm => (
                theme.typography.control_height_sm,
                theme.typography.control_padding_x_sm,
                theme.typography.size_xs,
            ),
            ButtonSize::Md => (
                theme.typography.control_height_md,
                theme.typography.control_padding_x_md,
                theme.typography.size_sm,
            ),
        };

        let icon_only =
            self.label.is_none() && self.trailing.is_none() && self.shortcut_hint.is_none();

        let mut el = apply_text_step(div(), text_step)
            .id(self.id)
            .h(height)
            .rounded(theme.control_radius())
            .bg(style.bg)
            .border_1()
            .border_color(style.border)
            .font(theme.typography.ui_font(FontWeight::MEDIUM))
            .text_color(style.fg)
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(theme.spacing.xs)
            .flex_shrink_0();

        if self.full_width {
            el = el.w_full().px(padding_x);
        } else if icon_only {
            el = el.w(height);
        } else {
            el = el.px(padding_x);
        }

        if interactive {
            let hover_bg = style.hover_bg;
            let active_bg = style.active_bg;
            el = el
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .active(move |s| s.bg(active_bg));
            if let Some(handler) = self.on_click {
                el = el.on_click(move |event, window, cx| {
                    handler(event, window, cx);
                });
            }
        } else {
            el = el.cursor_default();
        }

        if let Some(tooltip) = self.tooltip {
            el = el.tooltip(tooltip_view(tooltip));
        }

        if self.loading {
            el = el.child(
                div()
                    .w(px(6.0))
                    .h(px(6.0))
                    .rounded(theme.radius.pill)
                    .border_1()
                    .border_color(style.fg)
                    .flex_shrink_0(),
            );
        }

        if let Some(leading) = self.leading {
            el = el.child(leading);
        }

        if let Some(label) = self.label {
            el = el.child(label);
        }

        if let Some(trailing) = self.trailing {
            el = el.child(trailing);
        }

        if let Some(shortcut) = self.shortcut_hint {
            el = el.child(render_shortcut_chip(
                shortcut,
                style.shortcut_fg,
                style.shortcut_bg,
                None,
                theme,
            ));
        }

        el
    }
}

#[cfg(test)]
#[path = "../tests/button.rs"]
mod tests;
