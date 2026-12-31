use std::rc::Rc;

use gpui::{
    AnyElement, App, ClipboardItem, ElementId, IntoElement, RenderOnce, SharedString, Window,
};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::tooltip::Tooltip;

/// Lazy resolver producing the string payload to copy when clicked.
pub type CopyValueResolver = Rc<dyn Fn(&mut Window, &mut App) -> SharedString>;

/// Callback invoked after text is written to the system clipboard.
pub type CopyCallback = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// Resolves the payload to copy from either a lazy resolver or static value.
pub fn resolve_copy_payload(
    value_fn: Option<&CopyValueResolver>,
    static_value: Option<&SharedString>,
    window: &mut Window,
    cx: &mut App,
) -> Option<SharedString> {
    if let Some(resolver) = value_fn {
        return Some(resolver(window, cx));
    }
    static_value.cloned()
}

/// Interactive button that writes static or lazily computed text to the clipboard.
#[derive(IntoElement)]
pub struct CopyButton {
    id: ElementId,
    value: Option<SharedString>,
    value_fn: Option<CopyValueResolver>,
    label: Option<SharedString>,
    icon: Option<AnyElement>,
    tooltip: Option<SharedString>,
    size: ButtonSize,
    variant: ButtonVariant,
    disabled: bool,
    on_copied: Option<CopyCallback>,
}

impl CopyButton {
    /// Creates an extra-small ghost copy button with `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            value_fn: None,
            label: None,
            icon: None,
            tooltip: None,
            size: ButtonSize::Xs,
            variant: ButtonVariant::Ghost,
            disabled: false,
            on_copied: None,
        }
    }

    /// Sets a static string payload written to the clipboard on click.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets a lazy closure evaluated only when the button is clicked.
    pub fn value_fn(
        mut self,
        resolver: impl Fn(&mut Window, &mut App) -> SharedString + 'static,
    ) -> Self {
        self.value_fn = Some(Rc::new(resolver));
        self
    }

    /// Sets an optional visible label next to the copy glyph/icon.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Overrides the default copy glyph with a custom icon element.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Sets a hover tooltip string (defaults to `"Copy"` when omitted).
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets the button density (`Xs`, `Sm`, or `Md`).
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the button hierarchy variant (defaults to `ButtonVariant::Ghost`).
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Disables pointer interaction and clipboard writes.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a callback invoked with the copied string after writing to the clipboard.
    pub fn on_copied(
        mut self,
        handler: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_copied = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CopyButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let tooltip_text = self
            .tooltip
            .unwrap_or_else(|| SharedString::new_static("Copy"));

        let mut btn = match (self.label, self.icon) {
            (Some(label), Some(icon)) => Button::new(self.id, label).leading(icon),
            (Some(label), None) => Button::new(self.id, label),
            (None, Some(icon)) => Button::icon(self.id, icon),
            (None, None) => Button::new(self.id, "Copy"),
        }
        .variant(self.variant)
        .size(self.size)
        .disabled(self.disabled)
        .tooltip(Tooltip::new(tooltip_text));

        let static_value = self.value;
        let value_fn = self.value_fn;
        let on_copied = self.on_copied;

        if !self.disabled {
            btn = btn.on_click(move |_ev, window, cx| {
                let Some(text) =
                    resolve_copy_payload(value_fn.as_ref(), static_value.as_ref(), window, cx)
                else {
                    return;
                };
                cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                if let Some(cb) = &on_copied {
                    cb(text, window, cx);
                }
            });
        }

        btn
    }
}
