use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, IntoElement, RenderOnce, Rgba, SharedString, Window, div,
    prelude::*, px,
};

use crate::components::tooltip::{Tooltip, tooltip_view};
use crate::theme::{OrbitTheme, apply_text_step, rgba_hex};

/// Callback invoked when a [`Checkbox`] is toggled, receiving the next checked boolean.
pub type CheckboxChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Density sizes for [`Checkbox`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CheckboxSize {
    Sm,
    #[default]
    Md,
}

/// Resolved token colors for rendering a [`Checkbox`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CheckboxStyle {
    pub box_bg: Rgba,
    pub box_hover_bg: Rgba,
    pub border: Rgba,
    pub mark_color: Rgba,
    pub label_color: Rgba,
}

/// Resolves indicator box, hover, border, mark, and label colors for a [`Checkbox`].
pub fn resolve_checkbox_style(
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    theme: &OrbitTheme,
) -> CheckboxStyle {
    let active = checked || indeterminate;
    if disabled {
        let box_bg = if active {
            theme.accent.soft
        } else if theme.is_dark {
            rgba_hex(0xffffff, 0.05)
        } else {
            rgba_hex(0x0f172a, 0.04)
        };
        return CheckboxStyle {
            box_bg,
            box_hover_bg: box_bg,
            border: theme.border.subtle,
            mark_color: theme.text.disabled,
            label_color: theme.text.disabled,
        };
    }

    if active {
        CheckboxStyle {
            box_bg: theme.accent.accent,
            box_hover_bg: theme.accent.hover,
            border: theme.accent.accent,
            mark_color: theme.text.on_accent,
            label_color: theme.text.primary,
        }
    } else {
        let (box_bg, box_hover_bg, border) = if theme.is_dark {
            (
                rgba_hex(0xffffff, 0.06),
                rgba_hex(0xffffff, 0.12),
                rgba_hex(0xffffff, 0.24),
            )
        } else {
            (
                rgba_hex(0x0f172a, 0.04),
                rgba_hex(0x0f172a, 0.08),
                rgba_hex(0x0f172a, 0.24),
            )
        };
        CheckboxStyle {
            box_bg,
            box_hover_bg,
            border,
            mark_color: theme.text.on_accent,
            label_color: theme.text.primary,
        }
    }
}

/// Interactive tri-state checkbox styled via [`OrbitTheme`].
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    size: CheckboxSize,
    label: Option<SharedString>,
    tooltip: Option<Tooltip>,
    on_change: Option<CheckboxChangeHandler>,
}

impl Checkbox {
    /// Creates an unchecked medium checkbox with `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            indeterminate: false,
            disabled: false,
            size: CheckboxSize::Md,
            label: None,
            tooltip: None,
            on_change: None,
        }
    }

    /// Sets the checked state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Sets the indeterminate (partial selection) state.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Disables pointer interaction and renders disabled tokens.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the indicator box and label density (`Sm` or `Md`).
    pub fn size(mut self, size: CheckboxSize) -> Self {
        self.size = size;
        self
    }

    /// Attaches an inline label beside the checkbox indicator.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Attaches a hover [`Tooltip`] to the checkbox.
    pub fn tooltip(mut self, tooltip: Tooltip) -> Self {
        self.tooltip = Some(tooltip);
        self
    }

    /// Registers a toggle callback invoked with the next checked boolean on click.
    pub fn on_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Returns `true` when pointer clicks invoke `on_change`.
    pub fn is_interactive(&self) -> bool {
        !self.disabled
    }
}

impl RenderOnce for Checkbox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let style = resolve_checkbox_style(self.checked, self.indeterminate, self.disabled, theme);
        let interactive = self.is_interactive();

        let (box_px, text_step, mark_px) = match self.size {
            CheckboxSize::Sm => (px(14.0), theme.typography.size_xs, px(10.0)),
            CheckboxSize::Md => (px(16.0), theme.typography.size_sm, px(11.0)),
        };

        let mut indicator = div()
            .w(box_px)
            .h(box_px)
            .rounded(px(4.0))
            .bg(style.box_bg)
            .border_1()
            .border_color(style.border)
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0();

        if self.indeterminate {
            indicator = indicator.child(
                div()
                    .w(px(8.0))
                    .h(px(2.0))
                    .rounded(theme.radius.pill)
                    .bg(style.mark_color),
            );
        } else if self.checked {
            indicator = indicator.child(
                div()
                    .text_size(mark_px)
                    .line_height(mark_px)
                    .font(theme.typography.ui_font(FontWeight::BOLD))
                    .text_color(style.mark_color)
                    .child("✓"),
            );
        }

        let mut row = div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .gap(theme.spacing.sm)
            .flex_shrink_0();

        if interactive {
            let hover_bg = style.box_hover_bg;
            indicator = indicator.hover(move |s| s.bg(hover_bg));
            row = row.cursor_pointer();
            if let Some(handler) = self.on_change {
                let next = !self.checked;
                row = row.on_click(move |_ev, window, cx| handler(&next, window, cx));
            }
        } else {
            row = row.cursor_default();
        }

        if let Some(tooltip) = self.tooltip {
            row = row.tooltip(tooltip_view(tooltip));
        }

        row = row.child(indicator);

        if let Some(label) = self.label {
            row = row.child(
                apply_text_step(div(), text_step)
                    .font(theme.typography.ui_font(FontWeight::NORMAL))
                    .text_color(style.label_color)
                    .child(label),
            );
        }

        row
    }
}
