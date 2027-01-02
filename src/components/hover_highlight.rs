use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    App, Bounds, ElementId, Entity, EntityId, Pixels, Point, Rgba, Window, canvas, fill, point,
    prelude::*, px, size,
};

use crate::components::overlay::current_motion_config;
use crate::motion::{HoverHighlight, HoverHighlightPhase, HoverHighlightRect, MotionClock};
use crate::theme::OrbitTheme;

type LeaveHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type ItemHoverHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

#[derive(Default)]
struct HoverHighlightGeometry {
    container_origin: Option<Point<Pixels>>,
    items: HashMap<u64, HoverHighlightRect>,
}

/// Persistent bounds cache and spring physics state backing a [`HoverHighlightGroup`].
pub struct HoverHighlightGroupState {
    geometry: Rc<RefCell<HoverHighlightGeometry>>,
    highlight: HoverHighlight,
    clock: MotionClock,
    active_key: Option<u64>,
    pending_target: bool,
    last_synced_key: Option<Option<u64>>,
}

impl HoverHighlightGroupState {
    /// Creates an idle highlight state initialized from the active `OrbitTheme.motion` config.
    pub fn new(cx: &App) -> Self {
        Self {
            geometry: Rc::new(RefCell::new(HoverHighlightGeometry::default())),
            highlight: HoverHighlight::new(current_motion_config(cx)),
            clock: MotionClock::new(),
            active_key: None,
            pending_target: false,
            last_synced_key: None,
        }
    }

    /// Returns the underlying [`HoverHighlight`] physics state.
    pub fn highlight(&self) -> &HoverHighlight {
        &self.highlight
    }

    /// Returns the currently targeted item key, if any.
    pub fn active_key(&self) -> Option<u64> {
        self.active_key
    }

    /// Returns the last measured container-relative bounds for `key`, if present.
    pub fn measured_rect(&self, key: u64) -> Option<HoverHighlightRect> {
        self.geometry.borrow().items.get(&key).copied()
    }

    /// Targets `key` (or clears the highlight when `None`), snapping on first entry or
    /// reduced motion and gliding smoothly across already-visible targets.
    pub fn set_active_key(&mut self, key: Option<u64>, cx: &App) {
        if self.active_key == key
            && (key.is_none() || self.highlight.phase() == HoverHighlightPhase::Visible)
        {
            return;
        }

        self.active_key = key;
        let motion = current_motion_config(cx);
        let os_reduce = cx.reduce_motion();

        match key {
            Some(k) => {
                if let Some(rect) = self.geometry.borrow().items.get(&k).copied() {
                    self.highlight.set_target(rect, motion, os_reduce);
                    self.pending_target = false;
                } else {
                    self.pending_target = true;
                }
            }
            None => {
                self.pending_target = false;
                self.highlight.clear(motion, os_reduce);
            }
        }
    }

    /// Fades out the highlight in place (or hides immediately under reduced motion).
    pub fn clear(&mut self, cx: &App) {
        self.active_key = None;
        self.pending_target = false;
        self.highlight
            .clear(current_motion_config(cx), cx.reduce_motion());
    }

    /// Resets highlight physics, target tracking, and cached bounds to a clean hidden state.
    pub fn reset(&mut self) {
        self.active_key = None;
        self.pending_target = false;
        self.last_synced_key = None;
        self.clock = MotionClock::new();
        self.highlight.reset();
        let mut geom = self.geometry.borrow_mut();
        geom.container_origin = None;
        geom.items.clear();
    }
}

/// Ergonomic GPUI helper wiring a single spring-gliding highlight pill behind tracked items
/// inside any flex, grouped, or scrollable container.
#[derive(Clone)]
pub struct HoverHighlightGroup {
    state: Entity<HoverHighlightGroupState>,
    parent_view_id: EntityId,
    color: Option<Rgba>,
    radius: Option<Pixels>,
    clear_on_leave: bool,
}

impl HoverHighlightGroup {
    /// Looks up or initializes keyed highlight state in the current window.
    pub fn use_keyed(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let state_id = (id.into(), "orbit-hover-highlight");
        let state =
            window.use_keyed_state(state_id, cx, |_window, cx| HoverHighlightGroupState::new(cx));
        Self::from_state(state, window)
    }

    /// Wraps an explicit caller-owned [`Entity<HoverHighlightGroupState>`].
    pub fn from_state(state: Entity<HoverHighlightGroupState>, window: &Window) -> Self {
        Self {
            state,
            parent_view_id: window.current_view(),
            color: None,
            radius: None,
            clear_on_leave: true,
        }
    }

    /// Sets the translucent pill fill color (default: `OrbitTheme::get(cx).surface.bg_hover`).
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the pill corner radius (default: `OrbitTheme::get(cx).radius.control`).
    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Controls whether leaving the container fades out the pill (default: `true`).
    pub fn clear_on_leave(mut self, clear_on_leave: bool) -> Self {
        self.clear_on_leave = clear_on_leave;
        self
    }

    /// Synchronizes a keyboard or programmatic active item key idempotently across re-renders.
    pub fn sync_target(&self, key: Option<u64>, cx: &mut App) {
        self.state.update(cx, |s, cx| {
            if s.last_synced_key != Some(key) {
                s.last_synced_key = Some(key);
                s.set_active_key(key, cx);
            }
        });
    }

    /// Attaches the child-0 pill paint canvas (and container leave listener when `clear_on_leave`
    /// is enabled). Call before adding item children so the canvas prepaints before items measure
    /// and paints strictly behind item content.
    pub fn container<E>(&self, el: E) -> E
    where
        E: ParentElement + StatefulInteractiveElement + Styled,
    {
        self.attach_container(el, None)
    }

    /// Like [`Self::container`], also invoking `on_leave` when the pointer leaves the container.
    pub fn container_with_leave<E>(
        &self,
        el: E,
        on_leave: impl Fn(&mut Window, &mut App) + 'static,
    ) -> E
    where
        E: ParentElement + StatefulInteractiveElement + Styled,
    {
        self.attach_container(el, Some(Rc::new(on_leave)))
    }

    fn attach_container<E>(&self, el: E, on_leave: Option<LeaveHandler>) -> E
    where
        E: ParentElement + StatefulInteractiveElement + Styled,
    {
        let prepaint_state = self.state.clone();
        let paint_state = self.state.clone();
        let parent_view_id = self.parent_view_id;
        let color_override = self.color;
        let radius_override = self.radius;

        let pill_canvas = canvas(
            move |bounds, _window, cx| {
                let mut geom = prepaint_state.read(cx).geometry.borrow_mut();
                geom.container_origin = Some(bounds.origin);
                geom.items.clear();
                bounds
            },
            move |container_bounds, _prepaint_bounds, window, cx| {
                let theme = OrbitTheme::get(cx).clone();
                let motion = current_motion_config(cx);
                let os_reduce = cx.reduce_motion();
                let fill_color = color_override.unwrap_or(theme.surface.bg_hover);
                let corner_radius = radius_override.unwrap_or(theme.radius.control);

                let paint_spec = paint_state.update(cx, |s, cx| {
                    if let Some(active) = s.active_key {
                        let measured = s.geometry.borrow().items.get(&active).copied();
                        match measured {
                            Some(rect) => {
                                if s.pending_target {
                                    s.highlight.set_target(rect, motion, os_reduce);
                                    s.pending_target = false;
                                } else if s.highlight.phase() == HoverHighlightPhase::Visible
                                    && s.highlight.target_rect() != Some(rect)
                                {
                                    if s.highlight.is_geometry_settled() {
                                        s.highlight.snap_rect(rect);
                                    } else {
                                        s.highlight.set_target(rect, motion, os_reduce);
                                    }
                                }
                            }
                            None => {
                                s.pending_target = false;
                                s.highlight.clear(motion, os_reduce);
                            }
                        }
                    }

                    s.highlight
                        .tick_for_view(&mut s.clock, motion, parent_view_id, window, cx);

                    s.highlight
                        .is_visible()
                        .then(|| (s.highlight.rect(), s.highlight.opacity()))
                });

                if let Some((rect, opacity)) = paint_spec {
                    let mut color = fill_color;
                    color.a = (color.a * opacity).clamp(0.0, 1.0);
                    if color.a > 0.001 && rect.width > 0.0 && rect.height > 0.0 {
                        let pill_bounds = Bounds::new(
                            point(
                                container_bounds.origin.x + px(rect.x),
                                container_bounds.origin.y + px(rect.y),
                            ),
                            size(px(rect.width), px(rect.height)),
                        );
                        window.paint_quad(fill(pill_bounds, color).corner_radii(corner_radius));
                    }
                }
            },
        )
        .absolute()
        .inset_0();

        let mut container = el.relative().child(pill_canvas);

        if self.clear_on_leave || on_leave.is_some() {
            let leave_state = self.state.clone();
            let clear_on_leave = self.clear_on_leave;
            let parent_view_id = self.parent_view_id;
            container = container.on_hover(move |hovered, window, cx| {
                if !*hovered {
                    if clear_on_leave {
                        leave_state.update(cx, |s, cx| s.clear(cx));
                        cx.notify(parent_view_id);
                    }
                    if let Some(cb) = &on_leave {
                        cb(window, cx);
                    }
                }
            });
        }

        container
    }

    /// Measures `el`'s bounds relative to the container and targets `key` on pointer hover enter.
    pub fn track_item<E>(&self, key: u64, el: E) -> E
    where
        E: ParentElement + StatefulInteractiveElement + Styled,
    {
        self.attach_item(key, el, None)
    }

    /// Like [`Self::track_item`], combining highlight hover targeting with a caller `on_hover`
    /// callback in a single GPUI hover listener (avoiding duplicate `.on_hover(...)` panics).
    pub fn track_item_with_hover<E>(
        &self,
        key: u64,
        el: E,
        on_hover: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> E
    where
        E: ParentElement + StatefulInteractiveElement + Styled,
    {
        self.attach_item(key, el, Some(Rc::new(on_hover)))
    }

    fn attach_item<E>(&self, key: u64, el: E, on_hover: Option<ItemHoverHandler>) -> E
    where
        E: ParentElement + StatefulInteractiveElement + Styled,
    {
        let measure_state = self.state.clone();
        let measure_canvas = canvas(
            move |bounds, _window, cx| {
                let mut geom = measure_state.read(cx).geometry.borrow_mut();
                if let Some(origin) = geom.container_origin {
                    let rel = HoverHighlightRect::new(
                        f32::from(bounds.origin.x - origin.x),
                        f32::from(bounds.origin.y - origin.y),
                        f32::from(bounds.size.width),
                        f32::from(bounds.size.height),
                    );
                    if rel.is_valid() {
                        geom.items.insert(key, rel);
                    }
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        let hover_state = self.state.clone();
        let parent_view_id = self.parent_view_id;

        el.relative()
            .child(measure_canvas)
            .on_hover(move |hovered, window, cx| {
                if *hovered {
                    hover_state.update(cx, |s, cx| s.set_active_key(Some(key), cx));
                    cx.notify(parent_view_id);
                }
                if let Some(cb) = &on_hover {
                    cb(hovered, window, cx);
                }
            })
    }
}
