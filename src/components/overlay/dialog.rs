use std::rc::Rc;

use gpui::{
    AnyElement, App, FocusHandle, FontWeight, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Pixels, Refineable, RenderOnce, StyleRefinement, Styled, Window, div,
    prelude::*, px,
};

use crate::components::glass::GlassSurface;
use crate::components::overlay::{CancelOverlay, ConfirmOverlay};
use crate::theme::{GlassTier, OrbitTheme, apply_text_step, resolve_overlay_scrim, rgba_hex};

/// Callback invoked when a [`Dialog`] confirm (`on_ok`) or cancel (`on_cancel`) action fires.
/// Returning `true` closes the dialog; returning `false` vetoes dismissal.
pub type DialogDecisionHandler = Rc<dyn Fn(&(), &mut Window, &mut App) -> bool>;

/// Callback invoked after a [`Dialog`] closes via user interaction (Escape, backdrop, or close button).
pub type DialogCloseHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;

/// Builder producing a [`Dialog`] on each frame inside [`super::OverlayRoot`].
pub type DialogBuilder = Rc<dyn Fn(Dialog, &mut Window, &mut App) -> Dialog>;

/// Builder producing an [`AlertDialog`] on each frame inside [`super::OverlayRoot`].
pub type AlertDialogBuilder = Rc<dyn Fn(AlertDialog, &mut Window, &mut App) -> AlertDialog>;

/// Modal dialog rendered inside [`super::OverlayRoot`] with translucent backdrop and Smooth Glass chrome.
pub struct Dialog {
    pub(crate) width: Pixels,
    pub(crate) centered: bool,
    pub(crate) margin_top: Option<Pixels>,
    pub(crate) padding: Option<Pixels>,
    pub(crate) gap: Option<Pixels>,
    pub(crate) overlay: bool,
    pub(crate) overlay_closable: bool,
    pub(crate) close_button: bool,
    pub(crate) keyboard: bool,
    pub(crate) title: Option<AnyElement>,
    pub(crate) header: Option<AnyElement>,
    pub(crate) footer: Option<AnyElement>,
    pub(crate) children: Vec<AnyElement>,
    pub(crate) on_ok: Option<DialogDecisionHandler>,
    pub(crate) on_cancel: Option<DialogDecisionHandler>,
    pub(crate) on_close: Option<DialogCloseHandler>,
}

impl Default for Dialog {
    fn default() -> Self {
        Self::new()
    }
}

impl Dialog {
    /// Creates a standard modal dialog with sensible defaults (`480px` wide, closable backdrop, Escape enabled).
    pub fn new() -> Self {
        Self {
            width: px(480.0),
            centered: false,
            margin_top: Some(px(96.0)),
            padding: None,
            gap: None,
            overlay: true,
            overlay_closable: true,
            close_button: true,
            keyboard: true,
            title: None,
            header: None,
            footer: None,
            children: Vec::new(),
            on_ok: None,
            on_cancel: None,
            on_close: None,
        }
    }

    /// Sets the dialog panel width.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    /// Vertically centers the dialog within the viewport.
    pub fn centered(mut self) -> Self {
        self.centered = true;
        self.margin_top = None;
        self
    }

    /// Positions the dialog at a fixed top offset (disables vertical centering).
    pub fn margin_top(mut self, margin_top: Pixels) -> Self {
        self.centered = false;
        self.margin_top = Some(margin_top);
        self
    }

    /// Sets uniform inner padding on the dialog surface.
    pub fn p(mut self, padding: Pixels) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Removes default inner padding so custom modal layouts own full-bleed headers and footers.
    pub fn p_0(mut self) -> Self {
        self.padding = Some(px(0.0));
        self
    }

    /// Sets vertical gap between dialog sections.
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Removes vertical gap between dialog sections.
    pub fn gap_0(mut self) -> Self {
        self.gap = Some(px(0.0));
        self
    }

    /// Controls whether the dim backdrop scrim is rendered behind the dialog.
    pub fn overlay(mut self, overlay: bool) -> Self {
        self.overlay = overlay;
        self
    }

    /// Controls whether clicking outside the dialog panel dismisses it.
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    /// Controls whether the top-right dismiss button (`×`) is rendered.
    pub fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    /// Controls whether keyboard shortcuts (`Escape` cancel, `Enter` confirm) are handled.
    pub fn keyboard(mut self, enabled: bool) -> Self {
        self.keyboard = enabled;
        self
    }

    /// Sets a title element rendered in the dialog header.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Sets a custom header element rendered above the body.
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Sets a footer element rendered below the body.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Appends a child element to the dialog body.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// Appends multiple children to the dialog body.
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// Registers a confirmation handler invoked on `Enter` / [`ConfirmOverlay`].
    pub fn on_ok(mut self, handler: impl Fn(&(), &mut Window, &mut App) -> bool + 'static) -> Self {
        self.on_ok = Some(Rc::new(handler));
        self
    }

    /// Registers a cancel handler invoked on `Escape`, backdrop click, or close button click.
    /// Returning `false` prevents the dialog from closing.
    pub fn on_cancel(
        mut self,
        handler: impl Fn(&(), &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked after the dialog closes via user dismissal.
    pub fn on_close(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

/// Non-backdrop-dismissible confirmation dialog sharing [`Dialog`]'s layout and keyboard lifecycle.
pub struct AlertDialog {
    inner: Dialog,
}

impl Default for AlertDialog {
    fn default() -> Self {
        Self::new()
    }
}

impl AlertDialog {
    /// Creates a centered alert dialog with backdrop click and close button disabled by default.
    pub fn new() -> Self {
        Self {
            inner: Dialog::new()
                .width(px(420.0))
                .centered()
                .overlay(true)
                .overlay_closable(false)
                .close_button(false)
                .keyboard(true),
        }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.inner = self.inner.width(width);
        self
    }

    pub fn centered(mut self) -> Self {
        self.inner = self.inner.centered();
        self
    }

    pub fn margin_top(mut self, margin_top: Pixels) -> Self {
        self.inner = self.inner.margin_top(margin_top);
        self
    }

    pub fn p(mut self, padding: Pixels) -> Self {
        self.inner = self.inner.p(padding);
        self
    }

    pub fn p_0(mut self) -> Self {
        self.inner = self.inner.p_0();
        self
    }

    pub fn gap(mut self, gap: Pixels) -> Self {
        self.inner = self.inner.gap(gap);
        self
    }

    pub fn gap_0(mut self) -> Self {
        self.inner = self.inner.gap_0();
        self
    }

    pub fn overlay(mut self, overlay: bool) -> Self {
        self.inner = self.inner.overlay(overlay);
        self
    }

    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.inner = self.inner.overlay_closable(closable);
        self
    }

    pub fn close_button(mut self, show: bool) -> Self {
        self.inner = self.inner.close_button(show);
        self
    }

    pub fn keyboard(mut self, enabled: bool) -> Self {
        self.inner = self.inner.keyboard(enabled);
        self
    }

    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.inner = self.inner.title(title);
        self
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.inner = self.inner.header(header);
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.inner = self.inner.footer(footer);
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.inner = self.inner.child(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.inner = self.inner.children(children);
        self
    }

    pub fn on_ok(mut self, handler: impl Fn(&(), &mut Window, &mut App) -> bool + 'static) -> Self {
        self.inner = self.inner.on_ok(handler);
        self
    }

    pub fn on_cancel(
        mut self,
        handler: impl Fn(&(), &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.inner = self.inner.on_cancel(handler);
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.inner = self.inner.on_close(handler);
        self
    }

    pub(crate) fn into_dialog(self) -> Dialog {
        self.inner
    }
}

/// Horizontal header container for structured [`Dialog`] layouts.
#[derive(IntoElement)]
pub struct DialogHeader {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Default for DialogHeader {
    fn default() -> Self {
        Self::new()
    }
}

impl DialogHeader {
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl Styled for DialogHeader {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for DialogHeader {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DialogHeader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut el = div().w_full().flex().flex_col().gap(px(4.0));
        el.style().refine(&self.style);
        el.children(self.children)
    }
}

/// Title heading element for structured [`DialogHeader`] layouts.
#[derive(IntoElement)]
pub struct DialogTitle {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Default for DialogTitle {
    fn default() -> Self {
        Self::new()
    }
}

impl DialogTitle {
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl Styled for DialogTitle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for DialogTitle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DialogTitle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let mut el = apply_text_step(div(), theme.typography.size_base)
            .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
            .text_color(theme.text.primary);
        el.style().refine(&self.style);
        el.children(self.children)
    }
}

/// Right-aligned action footer container for structured [`Dialog`] layouts.
#[derive(IntoElement)]
pub struct DialogFooter {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Default for DialogFooter {
    fn default() -> Self {
        Self::new()
    }
}

impl DialogFooter {
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl Styled for DialogFooter {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for DialogFooter {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DialogFooter {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut el = div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_end()
            .gap(px(8.0));
        el.style().refine(&self.style);
        el.children(self.children)
    }
}

pub(crate) const DIALOG_CLOSE_TOP_PX: f32 = 16.0;
pub(crate) const DIALOG_CLOSE_RIGHT_PX: f32 = 14.0;
pub(crate) const DIALOG_CLOSE_SIZE_PX: f32 = 28.0;

pub(crate) type DialogActionCallback = Rc<dyn Fn(&mut Window, &mut App)>;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_dialog_layer(
    dialog: Dialog,
    dialog_id: u64,
    enter_progress: f32,
    is_active: bool,
    focus_handle: &FocusHandle,
    on_dismiss: DialogActionCallback,
    on_confirm: DialogActionCallback,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = OrbitTheme::get(cx);
    let viewport = window.viewport_size();
    let max_width = (f32::from(viewport.width) - 32.0).max(240.0);
    let width = px(f32::from(dialog.width).min(max_width));
    let padding = dialog.padding.unwrap_or(px(20.0));
    let gap = dialog.gap.unwrap_or(px(12.0));
    let opacity = enter_progress.clamp(0.0, 1.0);
    let offset_y = px((1.0 - enter_progress) * 14.0);

    let scrim_bg = if dialog.overlay {
        let mut c = resolve_overlay_scrim(theme);
        c.a *= opacity;
        c
    } else {
        rgba_hex(0x000000, 0.0)
    };

    let close_hover = if theme.is_dark {
        rgba_hex(0xffffff, 0.10)
    } else {
        rgba_hex(0x0f172a, 0.08)
    };

    let mut panel_inner = div()
        .relative()
        .w_full()
        .flex()
        .flex_col()
        .p(padding)
        .gap(gap);

    if let Some(header) = dialog.header {
        panel_inner = panel_inner.child(header);
    } else if let Some(title) = dialog.title {
        panel_inner = panel_inner.child(DialogHeader::new().child(DialogTitle::new().child(title)));
    }

    panel_inner = panel_inner.children(dialog.children);

    if let Some(footer) = dialog.footer {
        panel_inner = panel_inner.child(footer);
    }

    if dialog.close_button {
        let dismiss_btn = Rc::clone(&on_dismiss);
        panel_inner = panel_inner.child(
            div()
                .id(("orbit-dialog-close", dialog_id))
                .debug_selector(move || format!("orbit-dialog-close-{dialog_id}"))
                .absolute()
                .top(px(DIALOG_CLOSE_TOP_PX))
                .right(px(DIALOG_CLOSE_RIGHT_PX))
                .w(px(DIALOG_CLOSE_SIZE_PX))
                .h(px(DIALOG_CLOSE_SIZE_PX))
                .rounded(theme.control_radius())
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme.text.secondary)
                .when(is_active, |el| {
                    el.cursor_pointer()
                        .hover(move |s| s.bg(close_hover))
                        .on_mouse_down(MouseButton::Left, |_, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                        })
                        .on_click(move |_, window, cx| {
                            dismiss_btn(window, cx);
                        })
                })
                .child("×"),
        );
    }

    let panel = GlassSurface::with_tier(GlassTier::Elevated)
        .lift(opacity)
        .w(width)
        .overflow_hidden()
        .child(panel_inner);

    let mut panel_shell = div()
        .id(("orbit-dialog-panel", dialog_id))
        .debug_selector(move || format!("orbit-dialog-panel-{dialog_id}"))
        .track_focus(focus_handle)
        .relative()
        .mt(offset_y)
        .opacity(opacity.max(0.01))
        .when(is_active, |el| {
            el.on_mouse_down(MouseButton::Left, |_, _window, cx| {
                cx.stop_propagation();
            })
        })
        .child(panel);

    if is_active && dialog.keyboard {
        let dismiss_action = Rc::clone(&on_dismiss);
        let confirm_action = Rc::clone(&on_confirm);
        let dismiss_key = Rc::clone(&on_dismiss);
        let confirm_key = Rc::clone(&on_confirm);
        let has_ok = dialog.on_ok.is_some();

        panel_shell = panel_shell
            .key_context("OrbitOverlay")
            .on_action(move |_: &CancelOverlay, window, cx| {
                dismiss_action(window, cx);
            })
            .on_action(move |_: &ConfirmOverlay, window, cx| {
                if has_ok {
                    confirm_action(window, cx);
                }
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let has_mods = event.keystroke.modifiers.control
                    || event.keystroke.modifiers.alt
                    || event.keystroke.modifiers.platform;
                if has_mods {
                    return;
                }
                match event.keystroke.key.to_ascii_lowercase().as_str() {
                    "escape" => {
                        window.prevent_default();
                        cx.stop_propagation();
                        dismiss_key(window, cx);
                    }
                    "enter" if has_ok => {
                        window.prevent_default();
                        cx.stop_propagation();
                        confirm_key(window, cx);
                    }
                    _ => {}
                }
            });
    }

    let mut backdrop = div()
        .id(("orbit-dialog-backdrop", dialog_id))
        .debug_selector(move || format!("orbit-dialog-backdrop-{dialog_id}"))
        .absolute()
        .inset_0()
        .size_full()
        .bg(scrim_bg)
        .flex()
        .flex_col()
        .items_center()
        .when(dialog.centered, |el| el.justify_center())
        .when(!dialog.centered, |el| {
            el.justify_start()
                .pt(dialog.margin_top.unwrap_or(px(96.0)))
        })
        .when(is_active, |el| {
            el.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                if dialog.overlay_closable {
                    on_dismiss(window, cx);
                }
            })
        });

    backdrop = backdrop.child(panel_shell);
    backdrop.into_any_element()
}
