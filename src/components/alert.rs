use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, IntoElement, RenderOnce, Rgba,
    SharedString, Window, div, prelude::*, px,
};

use crate::components::badge::{StatusDot, StatusTone, resolve_status_shade};
use crate::theme::{OrbitTheme, apply_text_step, rgba_hex};

/// Callback invoked when a closable [`Alert`] is dismissed.
pub type AlertCloseHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Semantic severity variants for [`Alert`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AlertVariant {
    #[default]
    Info,
    Success,
    Warning,
    Danger,
}

impl AlertVariant {
    /// Maps this alert variant to its paired [`StatusTone`].
    pub const fn status_tone(self) -> StatusTone {
        match self {
            Self::Info => StatusTone::Info,
            Self::Success => StatusTone::Success,
            Self::Warning => StatusTone::Warning,
            Self::Danger => StatusTone::Danger,
        }
    }
}

/// Vertical density for [`Alert`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AlertSize {
    Sm,
    #[default]
    Md,
}

/// Resolved token colors for rendering an [`Alert`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AlertStyle {
    pub bg: Rgba,
    pub border: Rgba,
    pub accent: Rgba,
    pub title_color: Rgba,
    pub body_color: Rgba,
}

/// Resolves semantic background, border, accent, and typography colors for an [`Alert`].
pub fn resolve_alert_style(variant: AlertVariant, theme: &OrbitTheme) -> AlertStyle {
    let shade = resolve_status_shade(variant.status_tone(), theme);
    AlertStyle {
        bg: shade.soft,
        border: shade.border,
        accent: shade.solid,
        title_color: shade.solid,
        body_color: theme.text.primary,
    }
}

/// Semantic glass alert card or full-width workspace banner.
#[derive(IntoElement)]
pub struct Alert {
    id: ElementId,
    variant: AlertVariant,
    size: AlertSize,
    banner: bool,
    title: Option<SharedString>,
    message: SharedString,
    leading: Option<AnyElement>,
    action: Option<AnyElement>,
    on_close: Option<AlertCloseHandler>,
}

impl Alert {
    /// Creates an informational alert with `id` and `message`.
    pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            variant: AlertVariant::Info,
            size: AlertSize::Md,
            banner: false,
            title: None,
            message: message.into(),
            leading: None,
            action: None,
            on_close: None,
        }
    }

    /// Creates an informational alert.
    pub fn info(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self::new(id, message).variant(AlertVariant::Info)
    }

    /// Creates a success alert.
    pub fn success(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self::new(id, message).variant(AlertVariant::Success)
    }

    /// Creates a warning alert.
    pub fn warning(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self::new(id, message).variant(AlertVariant::Warning)
    }

    /// Creates a danger/error alert.
    pub fn danger(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self::new(id, message).variant(AlertVariant::Danger)
    }

    /// Sets the semantic severity variant.
    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets an optional bold title above the message body.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the vertical padding and typography size (`Sm` or `Md`).
    pub fn size(mut self, size: AlertSize) -> Self {
        self.size = size;
        self
    }

    /// Renders as a full-width, square-cornered top workspace banner instead of a rounded card.
    pub fn banner(mut self, banner: bool) -> Self {
        self.banner = banner;
        self
    }

    /// Overrides the default leading status dot with a custom icon or element.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    /// Adds a trailing action element (e.g. a retry button) before any close control.
    pub fn action(mut self, element: impl IntoElement) -> Self {
        self.action = Some(element.into_any_element());
        self
    }

    /// Makes the alert dismissible by rendering a close button invoking `handler`.
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Alert {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let style = resolve_alert_style(self.variant, theme);

        let (pad_x, pad_y, body_step) = match self.size {
            AlertSize::Sm => (theme.spacing.sm, theme.spacing.xs, theme.typography.size_xs),
            AlertSize::Md => (theme.spacing.md, theme.spacing.sm, theme.typography.size_sm),
        };

        let leading = self.leading.unwrap_or_else(|| {
            StatusDot::new(self.variant.status_tone())
                .size(px(8.0))
                .pulse_ring(true)
                .into_any_element()
        });

        let mut content = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.0));

        if let Some(title) = self.title {
            content = content.child(
                apply_text_step(div(), body_step)
                    .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                    .text_color(style.title_color)
                    .child(title),
            );
        }

        content = content.child(
            apply_text_step(div(), body_step)
                .font(theme.typography.ui_font(FontWeight::NORMAL))
                .text_color(style.body_color)
                .child(self.message),
        );

        let mut root = div()
            .id(self.id)
            .w_full()
            .px(pad_x)
            .py(pad_y)
            .bg(style.bg)
            .flex()
            .flex_row()
            .items_center()
            .gap(theme.spacing.sm);

        if self.banner {
            root = root.border_b_1().border_color(style.border);
        } else {
            root = root
                .rounded(theme.control_radius())
                .border_1()
                .border_color(style.border);
        }

        root = root
            .child(div().flex_shrink_0().child(leading))
            .child(content);

        if let Some(action) = self.action {
            root = root.child(div().flex_shrink_0().child(action));
        }

        if let Some(on_close) = self.on_close {
            let hover_bg = if theme.is_dark {
                rgba_hex(0xffffff, 0.12)
            } else {
                rgba_hex(0x0f172a, 0.08)
            };
            root = root.child(
                div()
                    .id("alert-close-btn")
                    .w(px(20.0))
                    .h(px(20.0))
                    .rounded(theme.control_radius())
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .cursor_pointer()
                    .text_color(theme.text.secondary)
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(move |ev, window, cx| on_close(ev, window, cx))
                    .child(
                        apply_text_step(div(), theme.typography.size_xs)
                            .font(theme.typography.ui_font(FontWeight::MEDIUM))
                            .child("×"),
                    ),
            );
        }

        root
    }
}
