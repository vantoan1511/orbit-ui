use std::rc::Rc;

use gpui::{
    AnyElement, App, FocusHandle, KeyDownEvent, MouseButton, Pixels, Window, div, prelude::*, px,
};

use crate::components::glass::GlassSurface;
use crate::components::overlay::CancelOverlay;
use crate::theme::{GlassTier, OrbitTheme, resolve_overlay_scrim, rgba_hex};

/// Callback invoked when a [`Sheet`] closes via user dismissal (Escape, backdrop, or close button).
pub type SheetCloseHandler = Rc<dyn Fn(&(), &mut Window, &mut App)>;

/// Builder producing a [`Sheet`] on each frame inside [`super::OverlayRoot`].
pub type SheetBuilder = Rc<dyn Fn(Sheet, &mut Window, &mut App) -> Sheet>;

/// Screen edge from which a [`Sheet`] slides in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SheetSide {
    #[default]
    Right,
    Left,
}

/// Slide-over glass drawer panel rendered inside [`super::OverlayRoot`].
pub struct Sheet {
    pub(crate) side: SheetSide,
    pub(crate) size: Pixels,
    pub(crate) padding: Option<Pixels>,
    pub(crate) overlay: bool,
    pub(crate) overlay_closable: bool,
    pub(crate) close_button: bool,
    pub(crate) title: Option<AnyElement>,
    pub(crate) children: Vec<AnyElement>,
    pub(crate) on_close: Option<SheetCloseHandler>,
}

impl Default for Sheet {
    fn default() -> Self {
        Self::new()
    }
}

impl Sheet {
    /// Creates a right-edge slide-over sheet (`440px` wide, closable backdrop).
    pub fn new() -> Self {
        Self {
            side: SheetSide::Right,
            size: px(440.0),
            padding: None,
            overlay: true,
            overlay_closable: true,
            close_button: true,
            title: None,
            children: Vec::new(),
            on_close: None,
        }
    }

    /// Selects the viewport edge (`Right` or `Left`) the sheet attaches to.
    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    /// Sets the drawer width.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// Sets inner content padding.
    pub fn p(mut self, padding: Pixels) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Removes default inner content padding.
    pub fn p_0(mut self) -> Self {
        self.padding = Some(px(0.0));
        self
    }

    /// Controls whether the dim backdrop scrim renders behind the sheet.
    pub fn overlay(mut self, overlay: bool) -> Self {
        self.overlay = overlay;
        self
    }

    /// Controls whether clicking outside the sheet dismisses it.
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    /// Controls whether the header close button (`×`) is displayed when a title is present.
    pub fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    /// Sets an optional title element rendered in the sheet header bar.
    pub fn title(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// Appends a child element to the sheet body.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// Registers a callback invoked when the sheet closes via user dismissal.
    pub fn on_close(mut self, handler: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

pub(crate) type SheetActionCallback = Rc<dyn Fn(&mut Window, &mut App)>;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_sheet_layer(
    sheet: Sheet,
    sheet_id: u64,
    enter_progress: f32,
    is_active: bool,
    focus_handle: &FocusHandle,
    on_dismiss: SheetActionCallback,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = OrbitTheme::get(cx);
    let viewport_width = f32::from(window.viewport_size().width);
    let clamped_width = f32::from(sheet.size).clamp(240.0, (viewport_width - 24.0).max(240.0));
    let opacity = enter_progress.clamp(0.0, 1.0);
    let slide_offset = px((1.0 - opacity) * clamped_width.min(180.0));
    let padding = sheet.padding.unwrap_or(px(16.0));

    let scrim_bg = if sheet.overlay {
        let mut c = resolve_overlay_scrim(theme);
        c.a *= opacity * 0.75;
        c
    } else {
        rgba_hex(0x000000, 0.0)
    };

    let close_hover = if theme.is_dark {
        rgba_hex(0xffffff, 0.10)
    } else {
        rgba_hex(0x0f172a, 0.08)
    };

    let mut body = div()
        .size_full()
        .flex()
        .flex_col()
        .min_h(px(0.0))
        .min_w(px(0.0))
        .overflow_hidden();

    if let Some(title) = sheet.title {
        let dismiss_btn = Rc::clone(&on_dismiss);
        body = body.child(
            div()
                .w_full()
                .px(px(16.0))
                .py(px(12.0))
                .border_b_1()
                .border_color(theme.border.default)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(div().flex_1().min_w(px(0.0)).child(title))
                .when(sheet.close_button, |el| {
                    el.child(
                        div()
                            .id(("orbit-sheet-close", sheet_id))
                            .debug_selector(move || format!("orbit-sheet-close-{sheet_id}"))
                            .w(px(26.0))
                            .h(px(26.0))
                            .rounded(theme.control_radius())
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(theme.text.secondary)
                            .when(is_active, |btn| {
                                btn.cursor_pointer()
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
                    )
                }),
        );
    }

    body = body.child(
        div()
            .flex_1()
            .min_h(px(0.0))
            .min_w(px(0.0))
            .w_full()
            .p(padding)
            .flex()
            .flex_col()
            .overflow_hidden()
            .children(sheet.children),
    );

    let panel = GlassSurface::with_tier(GlassTier::Elevated)
        .radius(px(0.0))
        .lift(opacity)
        .w(px(clamped_width))
        .h_full()
        .overflow_hidden()
        .child(body);

    let dismiss_action = Rc::clone(&on_dismiss);
    let dismiss_key = Rc::clone(&on_dismiss);
    let panel_shell = div()
        .id(("orbit-sheet-panel", sheet_id))
        .debug_selector(move || format!("orbit-sheet-panel-{sheet_id}"))
        .track_focus(focus_handle)
        .h_full()
        .opacity(opacity.max(0.01))
        .when(sheet.side == SheetSide::Right, |el| el.mr(-slide_offset))
        .when(sheet.side == SheetSide::Left, |el| el.ml(-slide_offset))
        .when(is_active, |el| {
            el.key_context("OrbitOverlay")
                .on_mouse_down(MouseButton::Left, |_, _window, cx| {
                    cx.stop_propagation();
                })
                .on_action(move |_: &CancelOverlay, window, cx| {
                    dismiss_action(window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let has_mods = event.keystroke.modifiers.control
                        || event.keystroke.modifiers.alt
                        || event.keystroke.modifiers.platform;
                    if !has_mods && event.keystroke.key.eq_ignore_ascii_case("escape") {
                        window.prevent_default();
                        cx.stop_propagation();
                        dismiss_key(window, cx);
                    }
                })
        })
        .child(panel);

    div()
        .id(("orbit-sheet-backdrop", sheet_id))
        .debug_selector(move || format!("orbit-sheet-backdrop-{sheet_id}"))
        .absolute()
        .inset_0()
        .size_full()
        .bg(scrim_bg)
        .flex()
        .flex_row()
        .when(sheet.side == SheetSide::Right, |el| el.justify_end())
        .when(sheet.side == SheetSide::Left, |el| el.justify_start())
        .when(is_active, |el| {
            el.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                cx.stop_propagation();
                if sheet.overlay_closable {
                    on_dismiss(window, cx);
                }
            })
        })
        .child(panel_shell)
        .into_any_element()
}
