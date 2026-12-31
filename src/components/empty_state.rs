use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::components::glass::GlassSurface;
use crate::theme::{GlassTier, OrbitTheme, apply_text_step, rgba_hex};

/// Centered frosted-glass empty state placeholder with optional icon, description, and action.
#[derive(IntoElement)]
pub struct EmptyState {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<AnyElement>,
    action: Option<AnyElement>,
    compact: bool,
}

impl EmptyState {
    /// Creates an empty state card with `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            icon: None,
            action: None,
            compact: false,
        }
    }

    /// Sets muted explanatory text rendered below the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets a leading icon or media element displayed inside a frosted badge container.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Sets an optional trailing action control (e.g. Retry or Clear Filters button).
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    /// Reduces vertical padding for inline drawer or table empty states.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let icon_bg = if theme.is_dark {
            rgba_hex(0xffffff, 0.08)
        } else {
            rgba_hex(0x0f172a, 0.06)
        };

        let (pad_y, pad_x, title_step) = if self.compact {
            (theme.spacing.xl, theme.spacing.lg, theme.typography.size_sm)
        } else {
            (px(32.0), theme.spacing.xl, theme.typography.size_base)
        };

        let mut container = GlassSurface::with_tier(GlassTier::Subtle)
            .w_full()
            .px(pad_x)
            .py(pad_y)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(theme.spacing.sm);

        if let Some(icon) = self.icon {
            container = container.child(
                div()
                    .w(px(40.0))
                    .h(px(40.0))
                    .rounded(theme.control_radius())
                    .bg(icon_bg)
                    .border_1()
                    .border_color(theme.control_border())
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon),
            );
        }

        container = container.child(
            apply_text_step(div(), title_step)
                .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                .text_color(theme.text.primary)
                .text_center()
                .child(self.title),
        );

        if let Some(description) = self.description {
            container = container.child(
                apply_text_step(div(), theme.typography.size_xs)
                    .max_w(px(440.0))
                    .font(theme.typography.ui_font(FontWeight::NORMAL))
                    .text_color(theme.text.muted)
                    .text_center()
                    .child(description),
            );
        }

        if let Some(action) = self.action {
            container = container.child(div().pt(theme.spacing.xs).child(action));
        }

        container
    }
}
