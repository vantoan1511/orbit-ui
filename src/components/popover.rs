use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Bounds, Context, DismissEvent, ElementId, Entity, EventEmitter,
    FocusHandle, Focusable, IntoElement, MouseButton, Pixels, Point, RenderOnce, Subscription,
    Window, anchored, canvas, deferred, div, point, prelude::*, px,
};

use crate::components::glass::GlassSurface;
use crate::components::menu::PopupMenu;
use crate::components::overlay::{current_motion_config, restore_overlay_focus};
use crate::motion::{MotionClock, OverlayPhase, OverlayTransition};
use crate::theme::GlassTier;

/// Callback invoked when a [`Popover`]'s open state changes.
pub type PopoverOpenChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Builder producing the floating content of a [`Popover`].
pub type PopoverContentBuilder = Rc<dyn Fn(&Entity<PopoverState>, &mut Window, &mut App) -> AnyElement>;

/// Builder configuring a [`PopupMenu`] opened by a [`DropdownMenu`].
pub type DropdownMenuBuilder = Rc<dyn Fn(PopupMenu, &mut Window, &mut App) -> PopupMenu>;

type PopoverUnmountHandler = Rc<dyn Fn(&mut Window, &mut App)>;

const POPOVER_OVERLAY_PRIORITY: usize = 10;
const POPOVER_GAP_PX: f32 = 4.0;
const POPOVER_VIEWPORT_MARGIN_PX: f32 = 8.0;
const POPOVER_MOTION_GLIDE_PX: f32 = 6.0;

/// Persistent state backing an uncontrolled or controlled [`Popover`].
pub struct PopoverState {
    transition: OverlayTransition,
    clock: MotionClock,
    anchor_bounds: Option<Bounds<Pixels>>,
    focus_handle: FocusHandle,
    restore_focus: Option<FocusHandle>,
    on_open_change: Option<PopoverOpenChangeHandler>,
    on_unmount: Option<PopoverUnmountHandler>,
}

impl PopoverState {
    /// Creates a closed popover state entity.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let motion = current_motion_config(cx);
        Self {
            transition: OverlayTransition::closed(motion.resolve_spring()),
            clock: MotionClock::new(),
            anchor_bounds: None,
            focus_handle: cx.focus_handle(),
            restore_focus: None,
            on_open_change: None,
            on_unmount: None,
        }
    }

    /// Returns whether the popover is logically open (`Entering` or `Open`).
    pub fn is_open(&self) -> bool {
        self.transition.is_logical_open()
    }

    /// Returns the current lifecycle phase of the popover transition.
    pub fn phase(&self) -> OverlayPhase {
        self.transition.phase()
    }

    /// Returns `true` while the popover is mounted (`Entering`, `Open`, or `Exiting`).
    pub fn is_mounted(&self) -> bool {
        self.transition.is_mounted()
    }

    /// Closes the popover (animating out unless reduced motion is active) and notifies any
    /// `on_open_change` listener. Duplicate calls while already `Exiting` or `Closed` are ignored.
    pub fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let motion = current_motion_config(cx);
        let os_reduce = cx.reduce_motion();
        if !self.transition.close(motion, os_reduce) {
            return;
        }

        let handler = self.on_open_change.clone();
        if let Some(cb) = handler {
            cb(&false, window, cx);
        }
        cx.emit(DismissEvent);

        if !self.transition.is_mounted() {
            let overlay_focus = self.focus_handle.clone();
            let restore = self.restore_focus.take();
            let on_unmount = self.on_unmount.clone();
            restore_overlay_focus(&overlay_focus, restore, window, cx);
            if let Some(cb) = on_unmount {
                cb(window, cx);
            }
        }
        window.refresh();
        cx.notify();
    }

    /// Sets the open state explicitly and notifies any `on_open_change` listener.
    pub fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !open {
            self.dismiss(window, cx);
            return;
        }
        if self.transition.is_logical_open() {
            return;
        }

        let motion = current_motion_config(cx);
        let os_reduce = cx.reduce_motion();
        if self.transition.phase() == OverlayPhase::Closed {
            self.restore_focus = window.focused(cx);
        }
        self.transition.open(motion, os_reduce);

        let handler = self.on_open_change.clone();
        if let Some(cb) = handler {
            cb(&true, window, cx);
        }
        window.refresh();
        cx.notify();
    }

    /// Toggles the logical open state and notifies any `on_open_change` listener.
    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = !self.is_open();
        self.set_open(next, window, cx);
    }

    fn sync_controlled_open(
        &mut self,
        open: bool,
        window: &mut Window,
        cx: &App,
    ) -> Option<(FocusHandle, Option<FocusHandle>, Option<PopoverUnmountHandler>)> {
        let motion = current_motion_config(cx);
        let os_reduce = cx.reduce_motion();
        if open && !self.transition.is_logical_open() {
            if self.transition.phase() == OverlayPhase::Closed {
                self.restore_focus = window.focused(cx);
            }
            self.transition.open(motion, os_reduce);
            None
        } else if !open && self.transition.is_logical_open() {
            self.transition.close(motion, os_reduce);
            if !self.transition.is_mounted() {
                Some((
                    self.focus_handle.clone(),
                    self.restore_focus.take(),
                    self.on_unmount.clone(),
                ))
            } else {
                None
            }
        } else {
            None
        }
    }
}

impl Focusable for PopoverState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EventEmitter<DismissEvent> for PopoverState {}

/// Computes the subtle directional glide offset (`±6px → 0px`) for an anchored [`Popover`]
/// at spring `progress`.
pub fn resolve_popover_motion_offset(anchor: Anchor, progress: f32) -> Point<Pixels> {
    let travel = (1.0 - progress) * POPOVER_MOTION_GLIDE_PX;
    match anchor {
        Anchor::TopLeft | Anchor::TopCenter | Anchor::TopRight => point(px(0.0), px(-travel)),
        Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => {
            point(px(0.0), px(travel))
        }
        Anchor::LeftCenter => point(px(-travel), px(0.0)),
        Anchor::RightCenter => point(px(travel), px(0.0)),
    }
}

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
    on_unmount: Option<PopoverUnmountHandler>,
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
            on_unmount: None,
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

    pub(crate) fn on_unmount(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_unmount = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state_id = (self.id.clone(), "popover-state");
        let state = window.use_keyed_state(state_id, cx, |_window, cx| PopoverState::new(cx));

        let controlled_open = self.controlled_open;
        let on_open_change = self.on_open_change.clone();
        let on_unmount = self.on_unmount.clone();
        let motion = current_motion_config(cx);

        let (is_logical_open, is_mounted, progress, anchor_bounds, focus_handle, unmount_completion) =
            state.update(cx, |s, cx| {
                s.on_open_change = on_open_change.clone();
                s.on_unmount = on_unmount.clone();

                let mut completion = None;
                if let Some(open) = controlled_open {
                    completion = s.sync_controlled_open(open, window, cx);
                }

                s.transition.sync_config(motion);
                let mut springs = [s.transition.spring_mut()];
                s.clock
                    .tick_with_preference(&mut springs, motion.animations, window, cx);
                if s.transition.sync_phase_after_tick() && completion.is_none() {
                    completion = Some((
                        s.focus_handle.clone(),
                        s.restore_focus.take(),
                        s.on_unmount.clone(),
                    ));
                }

                (
                    s.transition.is_logical_open(),
                    s.transition.is_mounted(),
                    s.transition.progress(),
                    s.anchor_bounds,
                    s.focus_handle.clone(),
                    completion,
                )
            });

        if let Some((overlay_focus, restore, unmount_cb)) = unmount_completion {
            restore_overlay_focus(&overlay_focus, restore, window, cx);
            if let Some(cb) = unmount_cb {
                cb(window, cx);
            }
        }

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

        let parent_view_id = window.current_view();
        let toggle_state = state.clone();
        let open_at_render = is_logical_open;
        let trigger_wrapper = div()
            .id((self.id.clone(), "trigger"))
            .relative()
            .on_mouse_down(MouseButton::Left, move |_event, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
                if toggle_state.read(cx).is_open() != open_at_render {
                    cx.notify(parent_view_id);
                    return;
                }
                if controlled_open.is_some() {
                    let next = !toggle_state.read(cx).is_open();
                    let cb = toggle_state.read(cx).on_open_change.clone();
                    if let Some(handler) = cb {
                        handler(&next, window, cx);
                    }
                } else {
                    toggle_state.update(cx, |s, cx| s.toggle(window, cx));
                }
                cx.notify(parent_view_id);
            })
            .child(bounds_tracker)
            .when_some(self.trigger, |el, trigger| el.child(trigger));

        let overlay = if is_mounted {
            if let Some(content_builder) = self.content {
                let inner_content = content_builder(&state, window, cx);
                let base_pos = anchor_bounds
                    .map(|b| resolve_popover_anchor_position(b, self.anchor))
                    .unwrap_or_else(|| point(px(16.0), px(48.0)));
                let motion_offset = resolve_popover_motion_offset(self.anchor, progress);
                let pos = point(base_pos.x + motion_offset.x, base_pos.y + motion_offset.y);
                let opacity = progress.clamp(0.0, 1.0);

                let dismiss_on_esc = state.clone();
                let dismiss_on_out = state.clone();
                let mut panel_inner = div()
                    .id((self.id.clone(), "panel"))
                    .track_focus(&focus_handle)
                    .when(is_logical_open, |el| {
                        el.occlude()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_key_down(move |event, window, cx| {
                                if event.keystroke.key == "escape" {
                                    cx.stop_propagation();
                                    dismiss_on_esc.update(cx, |s, cx| s.dismiss(window, cx));
                                    cx.notify(parent_view_id);
                                }
                            })
                    })
                    .child(inner_content);

                if is_logical_open && self.overlay_closable {
                    panel_inner = panel_inner.on_mouse_down_out(move |_event, window, cx| {
                        dismiss_on_out.update(cx, |s, cx| s.dismiss(window, cx));
                        cx.notify(parent_view_id);
                    });
                }

                let panel: AnyElement = if self.glass_chrome {
                    GlassSurface::with_tier(GlassTier::Elevated)
                        .lift(opacity)
                        .p(self.padding)
                        .opacity(opacity.max(0.01))
                        .child(panel_inner)
                        .into_any_element()
                } else {
                    panel_inner.opacity(opacity.max(0.01)).into_any_element()
                };

                let anchored_panel = anchored()
                    .position(pos)
                    .anchor(self.anchor)
                    .snap_to_window_with_margin(px(POPOVER_VIEWPORT_MARGIN_PX))
                    .child(panel);

                Some(deferred(anchored_panel).with_priority(POPOVER_OVERLAY_PRIORITY))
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
        let holder_for_reopen = holder.clone();
        let holder_for_toggle = holder.clone();
        let holder_for_content = holder.clone();
        let builder = self.builder.clone();

        Popover::new(self.id)
            .anchor(self.anchor)
            .frameless()
            .p_0()
            .trigger(self.trigger)
            .on_open_change(move |open, window, cx| {
                if *open
                    && let Some(menu) = holder_for_reopen.read(cx).menu.clone()
                {
                    let menu_focus = menu.focus_handle(cx);
                    if !menu_focus.is_focused(window) && !menu_focus.contains_focused(window, cx) {
                        menu_focus.focus(window, cx);
                    }
                }
            })
            .on_unmount(move |_window, cx| {
                holder_for_toggle.update(cx, |h, _cx| {
                    h.menu = None;
                    h._dismiss_sub = None;
                });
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
