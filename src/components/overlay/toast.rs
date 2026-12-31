use std::any::TypeId;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, ElementId, FontWeight, MouseButton, SharedString, Window, div, prelude::*, px,
};

use crate::components::glass::GlassSurface;
use crate::theme::{GlassTier, OrbitTheme, apply_text_step, rgba_hex};

/// Default auto-dismiss duration for transient [`Toast`] notifications.
pub const DEFAULT_TOAST_DURATION: Duration = Duration::from_secs(5);

/// Semantic tone for a [`Toast`] notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ToastVariant {
    #[default]
    Info,
    Success,
    Warning,
    Danger,
}

impl ToastVariant {
    const fn badge_glyph(self) -> &'static str {
        match self {
            Self::Info => "i",
            Self::Success => "✓",
            Self::Warning => "!",
            Self::Danger => "×",
        }
    }
}

/// Read-only snapshot of an active toast exposed via [`super::OverlayWindowExt::toasts`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastSnapshot {
    pub id: ElementId,
    pub variant: ToastVariant,
    pub title: SharedString,
    pub message: Option<SharedString>,
}

/// Transient glass notification rendered in [`super::OverlayRoot`]'s toast stack.
#[derive(Debug, Clone)]
pub struct Toast {
    pub(crate) id: Option<ElementId>,
    pub(crate) namespace: Option<TypeId>,
    pub(crate) variant: ToastVariant,
    pub(crate) title: SharedString,
    pub(crate) message: Option<SharedString>,
    pub(crate) autohide: bool,
    pub(crate) duration: Duration,
}

impl Toast {
    /// Creates an informational toast with `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            namespace: None,
            variant: ToastVariant::Info,
            title: title.into(),
            message: None,
            autohide: true,
            duration: DEFAULT_TOAST_DURATION,
        }
    }

    /// Assigns an explicit [`ElementId`] for deduplication or targeted dismissal.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Tags this toast with marker type `T` so callers can clear an entire group via
    /// [`super::OverlayWindowExt::remove_toasts`].
    pub fn namespace<T: 'static>(mut self) -> Self {
        self.namespace = Some(TypeId::of::<T>());
        self
    }

    /// Sets the semantic severity variant (`Info`, `Success`, `Warning`, or `Danger`).
    pub fn variant(mut self, variant: ToastVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets an optional secondary body message beneath the title.
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        let text: SharedString = message.into();
        if !text.is_empty() {
            self.message = Some(text);
        }
        self
    }

    /// Controls whether the toast automatically dismisses after [`Self::duration`].
    pub fn autohide(mut self, autohide: bool) -> Self {
        self.autohide = autohide;
        self
    }

    /// Overrides the auto-dismiss duration (default `5s`).
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }
}

pub(crate) struct ToastRecord {
    pub(crate) seq: u64,
    pub(crate) id: ElementId,
    pub(crate) namespace: Option<TypeId>,
    pub(crate) variant: ToastVariant,
    pub(crate) title: SharedString,
    pub(crate) message: Option<SharedString>,
}

impl ToastRecord {
    pub(crate) fn snapshot(&self) -> ToastSnapshot {
        ToastSnapshot {
            id: self.id.clone(),
            variant: self.variant,
            title: self.title.clone(),
            message: self.message.clone(),
        }
    }
}

pub(crate) type ToastDismissCallback = Rc<dyn Fn(u64, &mut Window, &mut App)>;

pub(crate) fn render_toast_stack(
    toasts: &[ToastRecord],
    on_dismiss_seq: ToastDismissCallback,
    cx: &mut App,
) -> AnyElement {
    let theme = OrbitTheme::get(cx);
    let close_hover = if theme.is_dark {
        rgba_hex(0xffffff, 0.10)
    } else {
        rgba_hex(0x0f172a, 0.08)
    };

    let mut stack = div()
        .id("orbit-toast-stack")
        .absolute()
        .top(px(48.0))
        .right(px(16.0))
        .w(px(340.0))
        .flex()
        .flex_col()
        .gap(px(8.0));

    for record in toasts.iter().rev().take(6) {
        let shade = match record.variant {
            ToastVariant::Info => theme.semantic.info,
            ToastVariant::Success => theme.semantic.success,
            ToastVariant::Warning => theme.semantic.warning,
            ToastVariant::Danger => theme.semantic.danger,
        };
        let seq = record.seq;
        let dismiss = Rc::clone(&on_dismiss_seq);

        let badge = apply_text_step(
            div()
                .w(px(20.0))
                .h(px(20.0))
                .rounded(theme.radius.pill)
                .bg(shade.soft)
                .border_1()
                .border_color(shade.border)
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0(),
            theme.typography.size_2xs,
        )
        .font(theme.typography.ui_font(FontWeight::BOLD))
        .text_color(shade.solid)
        .child(record.variant.badge_glyph());

        let mut text_col = div().flex_1().min_w(px(0.0)).flex().flex_col().gap(px(2.0)).child(
            apply_text_step(div(), theme.typography.size_sm)
                .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                .text_color(theme.text.primary)
                .child(record.title.clone()),
        );
        if let Some(msg) = &record.message {
            text_col = text_col.child(
                apply_text_step(div(), theme.typography.size_xs)
                    .text_color(theme.text.secondary)
                    .child(msg.clone()),
            );
        }

        let card = GlassSurface::with_tier(GlassTier::Elevated)
            .accent_tint(shade.solid)
            .w_full()
            .bg(theme.surface.bg_overlay)
            .px(px(12.0))
            .py(px(10.0))
            .flex()
            .flex_row()
            .items_start()
            .gap(px(10.0))
            .child(badge)
            .child(text_col)
            .child(
                div()
                    .id(("orbit-toast-dismiss", seq))
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded(theme.control_radius())
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .cursor_pointer()
                    .text_color(theme.text.muted)
                    .hover(move |s| s.bg(close_hover))
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_click(move |_, window, cx| {
                        dismiss(seq, window, cx);
                    })
                    .child("×"),
            );

        stack = stack.child(
            div()
                .id(record.id.clone())
                .w_full()
                .on_mouse_down(MouseButton::Left, |_, _window, cx| {
                    cx.stop_propagation();
                })
                .child(card),
        );
    }

    stack.into_any_element()
}
