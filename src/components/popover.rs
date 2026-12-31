use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Bounds, Context, DismissEvent, ElementId, Entity, EventEmitter,
    FocusHandle, Focusable, IntoElement, MouseButton, Pixels, Point, RenderOnce, Subscription,
    Window, anchored, canvas, deferred, div, point, prelude::*, px,
};

use crate::components::glass::GlassSurface;
use crate::components::menu::PopupMenu;
use crate::theme::GlassTier;

/// Callback invoked when a [`Popover`]'s open state changes.
pub type PopoverOpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Builder producing the floating content of a [`Popover`].
pub type PopoverContentBuilder = Rc<dyn Fn(&Entity<PopoverState>, &mut Window, &mut App) -> AnyElement>;

/// Builder configuring a [`PopupMenu`] opened by a [`DropdownMenu`].
pub type DropdownMenuBuilder = Rc<dyn Fn(PopupMenu, &mut Window, &mut App) -> PopupMenu>;

const POPOVER_OVERLAY_PRIORITY: usize = 10;
const POPOVER_GAP_PX: f32 = 4.0;
const POPOVER_VIEWPORT_MARGIN_PX: f32 = 8.0;

/// Persistent state backing an uncontrolled or controlled [`Popover`].
pub struct PopoverState {
    open: bool,
    anchor_bounds: Option<Bounds<Pixels>>,
    focus_handle: FocusHandle,
    on_open_change: Option<PopoverOpenChangeHandler>,
}

impl PopoverState {
    /// Creates a closed popover state entity.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            anchor_bounds: None,
            focus_handle: cx.focus_handle(),
            on_open_change: None,
        }
    }

    /// Returns whether the popover is currently open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Closes the popover and notifies any `on_open_change` listener.
    pub fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }
        self.open = false;
        let handler = self.on_open_change.clone();
        if let Some(cb) = handler {
            cb(&false, window, cx);
        }
        cx.emit(DismissEvent);
        cx.notify();
    }

    /// Sets the open state explicitly and notifies any `on_open_change` listener.
    pub fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.open == open {
            return;
        }
        self.open = open;
        let handler = self.on_open_change.clone();
        if let Some(cb) = handler {
            cb(&open, window, cx);
        }
        if !open {
            cx.emit(DismissEvent);
        }
        cx.notify();
    }

    /// Toggles the open state and notifies any `on_open_change` listener.
    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = !self.open;
        self.set_open(next, window, cx);
    }
}

impl Focusable for PopoverState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EventEmitter<DismissEvent> for PopoverState {}

/// Computes the screen-space anchor point for a popover relative to its trigger bounds.
pub fn resolve_popover_anchor_position(bounds: Bounds<Pixels>, anchor: Anchor) -> Point<Pixels> {
    let gap = px(POPOVER_GAP_PX);
    let mid_x = bounds.left() + bounds.size.width * 0.5;
    let mid_y = bounds.top() + bounds.size.height * 0.5;
    match anchor {
        Anchor::TopLeft => point(bounds.left(), bounds.bottom() + gap),
        Anchor::TopCenter => point(mid_x, bounds.bottom() + gap),
        Anchor::TopRight => point(bounds.right(), bounds.bottom() + gap),
        Anchor::BottomLeft => point(bounds.left(), bounds.top() - gap),
        Anchor::BottomCenter => point(mid_x, bounds.top() - gap),
        Anchor::BottomRight => point(bounds.right(), bounds.top() - gap),
        Anchor::LeftCenter => point(bounds.right() + gap, mid_y),
        Anchor::RightCenter => point(bounds.left() - gap, mid_y),
    }
}

/// Anchored translucent glass popover supporting both controlled and uncontrolled open state.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    anchor: Anchor,
    controlled_open: Option<bool>,
    overlay_closable: bool,
    padding: Pixels,
    glass_chrome: bool,
    tracked_focus: Option<FocusHandle>,
    trigger: Option<AnyElement>,
    content: Option<PopoverContentBuilder>,
    on_open_change: Option<PopoverOpenChangeHandler>,
}

impl Popover {
    /// Creates a popover identified by `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            anchor: Anchor::TopLeft,
            controlled_open: None,
            overlay_closable: true,
            padding: px(4.0),
            glass_chrome: true,
            tracked_focus: None,
            trigger: None,
            content: None,
            on_open_change: None,
        }
    }

    /// Sets which corner of the popover aligns with the trigger element.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Drives the popover in controlled mode using `open`.
    pub fn open(mut self, open: bool) -> Self {
        self.controlled_open = Some(open);
        self
    }

    /// Controls whether an invisible full-window backdrop intercepts clicks outside the popover.
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    /// Sets the inner padding of the popover's glass panel.
    pub fn padding(mut self, padding: Pixels) -> Self {
        self.padding = padding;
        self
    }

    /// Removes inner padding around popover content.
    pub fn p_0(mut self) -> Self {
        self.padding = px(0.0);
        self
    }

    /// Sets compact `4px` inner padding.
    pub fn p_1(mut self) -> Self {
        self.padding = px(4.0);
        self
    }

    /// Sets comfortable `8px` inner padding.
    pub fn p_2(mut self) -> Self {
        self.padding = px(8.0);
        self
    }

    /// Disables the outer [`GlassSurface`] wrapper when content already supplies its own surface.
    pub fn frameless(mut self) -> Self {
        self.glass_chrome = false;
        self
    }

    /// Tracks an additional [`FocusHandle`] on the popover root.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.tracked_focus = Some(focus.clone());
        self
    }

    /// Sets the clickable trigger element that anchors and toggles the popover.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Registers a callback fired whenever the popover opens or closes.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Sets the lazy content builder rendered while the popover is open.
    pub fn content(
        mut self,
        builder: impl Fn(&Entity<PopoverState>, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.content = Some(Rc::new(builder));
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state_id = (self.id.clone(), "popover-state");
        let state = window.use_keyed_state(state_id, cx, |_window, cx| PopoverState::new(cx));

        let controlled_open = self.controlled_open;
        let on_open_change = self.on_open_change.clone();
        state.update(cx, |s, _cx| {
            s.on_open_change = on_open_change.clone();
            if let Some(open) = controlled_open {
                s.open = open;
            }
        });

        let (is_open, anchor_bounds, focus_handle) = {
            let s = state.read(cx);
            (s.open, s.anchor_bounds, s.focus_handle.clone())
        };

        let bounds_state = state.clone();
        let bounds_tracker = canvas(
            move |bounds, _window, cx| {
                bounds_state.update(cx, |s, _cx| {
                    s.anchor_bounds = Some(bounds);
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        let toggle_state = state.clone();
        let trigger_wrapper = div()
            .id((self.id.clone(), "trigger"))
            .relative()
            .on_click(move |_event, window, cx| {
                cx.stop_propagation();
                if controlled_open.is_some() {
                    let next = !toggle_state.read(cx).open;
                    let cb = toggle_state.read(cx).on_open_change.clone();
                    if let Some(handler) = cb {
                        handler(&next, window, cx);
                    }
                } else {
                    toggle_state.update(cx, |s, cx| s.toggle(window, cx));
                }
            })
            .child(bounds_tracker)
            .when_some(self.trigger, |el, trigger| el.child(trigger));

        let overlay = if is_open {
            if let Some(content_builder) = self.content {
                let inner_content = content_builder(&state, window, cx);
                let viewport = window.viewport_size();
                let pos = anchor_bounds
                    .map(|b| resolve_popover_anchor_position(b, self.anchor))
                    .unwrap_or_else(|| point(px(16.0), px(48.0)));

                let dismiss_on_esc = state.clone();
                let dismiss_on_out = state.clone();
                let mut panel_inner = div()
                    .id((self.id.clone(), "panel"))
                    .track_focus(&focus_handle)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_key_down(move |event, window, cx| {
                        if event.keystroke.key == "escape" {
                            cx.stop_propagation();
                            dismiss_on_esc.update(cx, |s, cx| s.dismiss(window, cx));
                        }
                    })
                    .child(inner_content);

                if !self.overlay_closable {
                    panel_inner = panel_inner.on_mouse_down_out(move |_event, window, cx| {
                        dismiss_on_out.update(cx, |s, cx| s.dismiss(window, cx));
                    });
                }

                let panel: AnyElement = if self.glass_chrome {
                    GlassSurface::with_tier(GlassTier::Elevated)
                        .p(self.padding)
                        .child(panel_inner)
                        .into_any_element()
                } else {
                    panel_inner.into_any_element()
                };

                let anchored_panel = anchored()
                    .position(pos)
                    .anchor(self.anchor)
                    .snap_to_window_with_margin(px(POPOVER_VIEWPORT_MARGIN_PX))
                    .child(panel);

                let layer = if self.overlay_closable {
                    let dismiss_left = state.clone();
                    let dismiss_right = state.clone();
                    div()
                        .id((self.id.clone(), "overlay"))
                        .absolute()
                        .inset_0()
                        .w(viewport.width)
                        .h(viewport.height)
                        .child(
                            div()
                                .id((self.id.clone(), "backdrop"))
                                .absolute()
                                .inset_0()
                                .occlude()
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    dismiss_left.update(cx, |s, cx| s.dismiss(window, cx));
                                })
                                .on_mouse_down(MouseButton::Right, move |_, window, cx| {
                                    cx.stop_propagation();
                                    dismiss_right.update(cx, |s, cx| s.dismiss(window, cx));
                                }),
                        )
                        .child(anchored_panel)
                        .into_any_element()
                } else {
                    anchored_panel.into_any_element()
                };

                Some(deferred(layer).with_priority(POPOVER_OVERLAY_PRIORITY))
            } else {
                None
            }
        } else {
            None
        };

        let mut root = div().id(self.id).relative().child(trigger_wrapper);
        if let Some(tracked) = self.tracked_focus {
            root = root.track_focus(&tracked);
        }
        root.when_some(overlay, |el, ov| el.child(ov))
    }
}

struct DropdownMenuState {
    menu: Option<Entity<PopupMenu>>,
    _dismiss_sub: Option<Subscription>,
}

/// Anchored glass dropdown menu pairing any trigger element with a lazily built [`PopupMenu`].
#[derive(IntoElement)]
pub struct DropdownMenu {
    id: ElementId,
    anchor: Anchor,
    trigger: AnyElement,
    builder: DropdownMenuBuilder,
}

impl DropdownMenu {
    /// Creates a dropdown menu anchored to `trigger` and populated lazily by `builder`.
    pub fn new(
        id: impl Into<ElementId>,
        trigger: impl IntoElement,
        builder: impl Fn(PopupMenu, &mut Window, &mut App) -> PopupMenu + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            anchor: Anchor::TopLeft,
            trigger: trigger.into_any_element(),
            builder: Rc::new(builder),
        }
    }

    /// Sets the alignment corner of the dropdown menu relative to `trigger`.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let holder = window.use_keyed_state(
            (self.id.clone(), "dropdown-menu-holder"),
            cx,
            |_window, _cx| DropdownMenuState {
                menu: None,
                _dismiss_sub: None,
            },
        );
        let holder_for_toggle = holder.clone();
        let holder_for_content = holder.clone();
        let builder = self.builder.clone();

        Popover::new(self.id)
            .anchor(self.anchor)
            .frameless()
            .p_0()
            .trigger(self.trigger)
            .on_open_change(move |open, _window, cx| {
                if !*open {
                    holder_for_toggle.update(cx, |h, _cx| {
                        h.menu = None;
                        h._dismiss_sub = None;
                    });
                }
            })
            .content(move |popover_state, window, cx| {
                let existing = holder_for_content.read(cx).menu.clone();
                let menu = match existing {
                    Some(menu) => menu,
                    None => {
                        let prev_focus = window.focused(cx);
                        let built = PopupMenu::build(window, cx, |mut menu, window, cx| {
                            if let Some(prev) = prev_focus {
                                menu = menu.action_context(prev);
                            }
                            builder(menu, window, cx)
                        });
                        let menu_focus = built.focus_handle(cx);
                        menu_focus.focus(window, cx);
                        let popover_for_dismiss = popover_state.clone();
                        let window_handle = window.window_handle();
                        let sub = cx.subscribe(&built, move |_, _: &DismissEvent, cx| {
                            let popover = popover_for_dismiss.clone();
                            let _ = window_handle.update(cx, |_, window, cx| {
                                popover.update(cx, |s, cx| s.dismiss(window, cx));
                            });
                        });
                        holder_for_content.update(cx, |h, _cx| {
                            h.menu = Some(built.clone());
                            h._dismiss_sub = Some(sub);
                        });
                        built
                    }
                };
                menu.into_any_element()
            })
    }
}
