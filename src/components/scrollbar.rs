use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Corners, Element, ElementId, GlobalElementId, Hitbox, HitboxBehavior,
    InspectorElementId, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Position, ScrollHandle, Style, UniformListScrollHandle,
    Window, fill, point, px, size,
};

use crate::theme::{OrbitTheme, rgba_hex};

const SCROLLBAR_TRACK_THICKNESS: f32 = 12.0;
const SCROLLBAR_THUMB_THICKNESS: f32 = 6.0;
const SCROLLBAR_THUMB_ACTIVE_THICKNESS: f32 = 8.0;
const SCROLLBAR_INSET: f32 = 2.0;
const SCROLLBAR_MIN_THUMB_LEN: f32 = 28.0;

/// Trait unifying GPUI scroll handles accepted by [`Scrollbar`].
pub trait ScrollableHandle {
    /// Returns the underlying [`ScrollHandle`] tracking viewport bounds and scroll offset.
    fn base_scroll_handle(&self) -> ScrollHandle;
}

impl ScrollableHandle for ScrollHandle {
    fn base_scroll_handle(&self) -> ScrollHandle {
        self.clone()
    }
}

impl ScrollableHandle for &ScrollHandle {
    fn base_scroll_handle(&self) -> ScrollHandle {
        (*self).clone()
    }
}

impl ScrollableHandle for UniformListScrollHandle {
    fn base_scroll_handle(&self) -> ScrollHandle {
        self.0.borrow().base_handle.clone()
    }
}

impl ScrollableHandle for &UniformListScrollHandle {
    fn base_scroll_handle(&self) -> ScrollHandle {
        self.0.borrow().base_handle.clone()
    }
}

/// Which scrollbar track(s) a [`Scrollbar`] renders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollbarAxis {
    Vertical,
    Horizontal,
    Both,
}

impl ScrollbarAxis {
    const fn has_vertical(self) -> bool {
        matches!(self, Self::Vertical | Self::Both)
    }

    const fn has_horizontal(self) -> bool {
        matches!(self, Self::Horizontal | Self::Both)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragAxis {
    Vertical,
    Horizontal,
}

#[derive(Debug, Default)]
struct ScrollbarInteractionState {
    hovered_axis: Option<DragAxis>,
    dragging: Option<(DragAxis, f32)>,
}

/// Computes `(thumb_offset_px, thumb_len_px)` along one axis, or `None` when content fits without scrolling.
pub fn compute_scrollbar_thumb(
    viewport_len: f32,
    max_offset: f32,
    offset: f32,
    track_len: f32,
    min_thumb_len: f32,
) -> Option<(f32, f32)> {
    if !viewport_len.is_finite()
        || !max_offset.is_finite()
        || !offset.is_finite()
        || !track_len.is_finite()
        || viewport_len <= 0.0
        || max_offset <= 0.5
        || track_len <= 1.0
    {
        return None;
    }

    let content_len = viewport_len + max_offset;
    let floor = 8.0_f32.min(track_len);
    let min_thumb = min_thumb_len.clamp(floor, track_len);
    let thumb_len = ((viewport_len / content_len) * track_len).clamp(min_thumb, track_len);
    let travel = (track_len - thumb_len).max(0.0);
    let progress = (-offset / max_offset).clamp(0.0, 1.0);
    Some((progress * travel, thumb_len))
}

/// Converts a pointer position along a scrollbar track into a GPUI scroll offset (`-max_offset..=0.0`).
pub fn scroll_offset_from_thumb_origin(
    thumb_origin_in_track: f32,
    track_len: f32,
    thumb_len: f32,
    max_offset: f32,
) -> f32 {
    if !max_offset.is_finite() || max_offset <= 0.5 {
        return 0.0;
    }
    let travel = (track_len - thumb_len).max(0.0);
    if travel <= 0.5 {
        return 0.0;
    }
    let progress = (thumb_origin_in_track / travel).clamp(0.0, 1.0);
    -(progress * max_offset)
}

/// Overlay glass scrollbar bound to a GPUI [`ScrollHandle`] or [`UniformListScrollHandle`].
///
/// Place as a sibling after the scrollable container inside a `.relative()` parent.
pub struct Scrollbar {
    id: ElementId,
    handle: ScrollHandle,
    axis: ScrollbarAxis,
}

impl Scrollbar {
    /// Creates a scrollbar showing both vertical and horizontal tracks when content overflows.
    pub fn new(handle: impl ScrollableHandle) -> Self {
        Self {
            id: ElementId::Name("orbit-scrollbar".into()),
            handle: handle.base_scroll_handle(),
            axis: ScrollbarAxis::Both,
        }
    }

    /// Creates a vertical-only overlay scrollbar.
    pub fn vertical(handle: impl ScrollableHandle) -> Self {
        Self {
            id: ElementId::Name("orbit-scrollbar-v".into()),
            handle: handle.base_scroll_handle(),
            axis: ScrollbarAxis::Vertical,
        }
    }

    /// Creates a horizontal-only overlay scrollbar.
    pub fn horizontal(handle: impl ScrollableHandle) -> Self {
        Self {
            id: ElementId::Name("orbit-scrollbar-h".into()),
            handle: handle.base_scroll_handle(),
            axis: ScrollbarAxis::Horizontal,
        }
    }

    /// Overrides the element ID (recommended when multiple scrollbars share a parent).
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    fn compute_tracks(
        &self,
        bounds: Bounds<Pixels>,
    ) -> (Option<TrackGeometry>, Option<TrackGeometry>) {
        let viewport = self.handle.bounds().size;
        let max_offset = self.handle.max_offset();
        let offset = self.handle.offset();

        let viewport_w = f32::from(viewport.width).max(f32::from(bounds.size.width));
        let viewport_h = f32::from(viewport.height).max(f32::from(bounds.size.height));
        let max_x = f32::from(max_offset.x);
        let max_y = f32::from(max_offset.y);

        let show_v = self.axis.has_vertical() && max_y > 0.5;
        let show_h = self.axis.has_horizontal() && max_x > 0.5;
        let corner_reserve = if show_v && show_h {
            SCROLLBAR_TRACK_THICKNESS
        } else {
            0.0
        };

        let v_track = if show_v {
            let track_origin_y = f32::from(bounds.origin.y) + SCROLLBAR_INSET;
            let track_len =
                (f32::from(bounds.size.height) - SCROLLBAR_INSET * 2.0 - corner_reserve).max(0.0);
            compute_scrollbar_thumb(
                viewport_h,
                max_y,
                f32::from(offset.y),
                track_len,
                SCROLLBAR_MIN_THUMB_LEN,
            )
            .map(|(thumb_offset, thumb_len)| {
                let track_bounds = Bounds::new(
                    point(
                        bounds.right() - px(SCROLLBAR_TRACK_THICKNESS),
                        px(track_origin_y),
                    ),
                    size(px(SCROLLBAR_TRACK_THICKNESS), px(track_len)),
                );
                TrackGeometry {
                    track_bounds,
                    thumb_offset,
                    thumb_len,
                    track_len,
                    max_offset: max_y,
                }
            })
        } else {
            None
        };

        let h_track = if show_h {
            let track_origin_x = f32::from(bounds.origin.x) + SCROLLBAR_INSET;
            let track_len =
                (f32::from(bounds.size.width) - SCROLLBAR_INSET * 2.0 - corner_reserve).max(0.0);
            compute_scrollbar_thumb(
                viewport_w,
                max_x,
                f32::from(offset.x),
                track_len,
                SCROLLBAR_MIN_THUMB_LEN,
            )
            .map(|(thumb_offset, thumb_len)| {
                let track_bounds = Bounds::new(
                    point(
                        px(track_origin_x),
                        bounds.bottom() - px(SCROLLBAR_TRACK_THICKNESS),
                    ),
                    size(px(track_len), px(SCROLLBAR_TRACK_THICKNESS)),
                );
                TrackGeometry {
                    track_bounds,
                    thumb_offset,
                    thumb_len,
                    track_len,
                    max_offset: max_x,
                }
            })
        } else {
            None
        };

        (v_track, h_track)
    }
}

#[derive(Debug, Clone, Copy)]
struct TrackGeometry {
    track_bounds: Bounds<Pixels>,
    thumb_offset: f32,
    thumb_len: f32,
    track_len: f32,
    max_offset: f32,
}

impl TrackGeometry {
    fn thumb_bounds(&self, axis: DragAxis, active: bool) -> Bounds<Pixels> {
        let thickness = if active {
            SCROLLBAR_THUMB_ACTIVE_THICKNESS
        } else {
            SCROLLBAR_THUMB_THICKNESS
        };
        let pad = (SCROLLBAR_TRACK_THICKNESS - thickness) * 0.5;
        match axis {
            DragAxis::Vertical => Bounds::new(
                point(
                    self.track_bounds.origin.x + px(pad),
                    self.track_bounds.origin.y + px(self.thumb_offset),
                ),
                size(px(thickness), px(self.thumb_len)),
            ),
            DragAxis::Horizontal => Bounds::new(
                point(
                    self.track_bounds.origin.x + px(self.thumb_offset),
                    self.track_bounds.origin.y + px(pad),
                ),
                size(px(self.thumb_len), px(thickness)),
            ),
        }
    }
}

#[doc(hidden)]
pub struct ScrollbarPrepaintState {
    v_hitbox: Option<Hitbox>,
    h_hitbox: Option<Hitbox>,
    state: Rc<RefCell<ScrollbarInteractionState>>,
}

impl Element for Scrollbar {
    type RequestLayoutState = ();
    type PrepaintState = ScrollbarPrepaintState;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        style.inset.top = gpui::Length::Definite(px(0.0).into());
        style.inset.right = gpui::Length::Definite(px(0.0).into());
        style.inset.bottom = gpui::Length::Definite(px(0.0).into());
        style.inset.left = gpui::Length::Definite(px(0.0).into());
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
        let (v_track, h_track) = self.compute_tracks(bounds);
        let v_hitbox = v_track
            .map(|track| window.insert_hitbox(track.track_bounds, HitboxBehavior::BlockMouse));
        let h_hitbox = h_track
            .map(|track| window.insert_hitbox(track.track_bounds, HitboxBehavior::BlockMouse));

        let state = if let Some(global_id) = id {
            window.with_element_state::<Rc<RefCell<ScrollbarInteractionState>>, _>(
                global_id,
                |existing, _window| {
                    let s = existing
                        .unwrap_or_else(|| Rc::new(RefCell::new(ScrollbarInteractionState::default())));
                    (Rc::clone(&s), s)
                },
            )
        } else {
            Rc::new(RefCell::new(ScrollbarInteractionState::default()))
        };

        ScrollbarPrepaintState {
            v_hitbox,
            h_hitbox,
            state,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (v_track, h_track) = self.compute_tracks(bounds);
        if v_track.is_none() && h_track.is_none() {
            return;
        }

        let theme = OrbitTheme::get(cx);
        let (hovered_axis, dragging_axis) = {
            let s = prepaint.state.borrow();
            (s.hovered_axis, s.dragging.map(|(axis, _)| axis))
        };

        let paint_thumb = |track: TrackGeometry, axis: DragAxis, window: &mut Window| {
            let is_dragging = dragging_axis == Some(axis);
            let is_hovered = hovered_axis == Some(axis);
            let active = is_dragging || is_hovered;
            let thumb_bounds = track.thumb_bounds(axis, active);
            let thumb_color = if is_dragging {
                theme.accent.accent.opacity(0.85)
            } else if is_hovered {
                if theme.is_dark {
                    rgba_hex(0xffffff, 0.36)
                } else {
                    rgba_hex(0x0f172a, 0.36)
                }
            } else if theme.is_dark {
                rgba_hex(0xffffff, 0.20)
            } else {
                rgba_hex(0x0f172a, 0.20)
            };
            let radius = px(if active {
                SCROLLBAR_THUMB_ACTIVE_THICKNESS * 0.5
            } else {
                SCROLLBAR_THUMB_THICKNESS * 0.5
            });
            window.paint_quad(fill(thumb_bounds, thumb_color).corner_radii(Corners::all(radius)));
        };

        if let Some(track) = v_track {
            paint_thumb(track, DragAxis::Vertical, window);
        }
        if let Some(track) = h_track {
            paint_thumb(track, DragAxis::Horizontal, window);
        }

        let handle_down = self.handle.clone();
        let state_down = Rc::clone(&prepaint.state);
        let v_hitbox_down = prepaint.v_hitbox.clone();
        let h_hitbox_down = prepaint.h_hitbox.clone();

        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _cx| {
            if phase != gpui::DispatchPhase::Bubble || event.button != MouseButton::Left {
                return;
            }
            if let (Some(track), Some(hitbox)) = (v_track, v_hitbox_down.as_ref())
                && hitbox.is_hovered(window)
            {
                let thumb = track.thumb_bounds(DragAxis::Vertical, true);
                let pointer_y = f32::from(event.position.y);
                let grab_offset = if thumb.contains(&event.position) {
                    pointer_y - f32::from(thumb.origin.y)
                } else {
                    let centered = pointer_y - f32::from(track.track_bounds.origin.y) - track.thumb_len * 0.5;
                    let next_y = scroll_offset_from_thumb_origin(
                        centered,
                        track.track_len,
                        track.thumb_len,
                        track.max_offset,
                    );
                    let cur = handle_down.offset();
                    handle_down.set_offset(Point::new(cur.x, px(next_y)));
                    track.thumb_len * 0.5
                };
                state_down.borrow_mut().dragging = Some((DragAxis::Vertical, grab_offset));
                window.refresh();
                return;
            }

            if let (Some(track), Some(hitbox)) = (h_track, h_hitbox_down.as_ref())
                && hitbox.is_hovered(window)
            {
                let thumb = track.thumb_bounds(DragAxis::Horizontal, true);
                let pointer_x = f32::from(event.position.x);
                let grab_offset = if thumb.contains(&event.position) {
                    pointer_x - f32::from(thumb.origin.x)
                } else {
                    let centered = pointer_x - f32::from(track.track_bounds.origin.x) - track.thumb_len * 0.5;
                    let next_x = scroll_offset_from_thumb_origin(
                        centered,
                        track.track_len,
                        track.thumb_len,
                        track.max_offset,
                    );
                    let cur = handle_down.offset();
                    handle_down.set_offset(Point::new(px(next_x), cur.y));
                    track.thumb_len * 0.5
                };
                state_down.borrow_mut().dragging = Some((DragAxis::Horizontal, grab_offset));
                window.refresh();
            }
        });

        let handle_move = self.handle.clone();
        let state_move = Rc::clone(&prepaint.state);
        let v_hitbox_move = prepaint.v_hitbox.clone();
        let h_hitbox_move = prepaint.h_hitbox.clone();

        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _cx| {
            if phase != gpui::DispatchPhase::Bubble {
                return;
            }
            let drag = state_move.borrow().dragging;
            if let Some((axis, grab_offset)) = drag {
                if event.pressed_button != Some(MouseButton::Left) {
                    state_move.borrow_mut().dragging = None;
                    window.refresh();
                    return;
                }
                match axis {
                    DragAxis::Vertical => {
                        if let Some(track) = v_track {
                            let thumb_origin = f32::from(event.position.y)
                                - f32::from(track.track_bounds.origin.y)
                                - grab_offset;
                            let next_y = scroll_offset_from_thumb_origin(
                                thumb_origin,
                                track.track_len,
                                track.thumb_len,
                                track.max_offset,
                            );
                            let cur = handle_move.offset();
                            handle_move.set_offset(Point::new(cur.x, px(next_y)));
                            window.refresh();
                        }
                    }
                    DragAxis::Horizontal => {
                        if let Some(track) = h_track {
                            let thumb_origin = f32::from(event.position.x)
                                - f32::from(track.track_bounds.origin.x)
                                - grab_offset;
                            let next_x = scroll_offset_from_thumb_origin(
                                thumb_origin,
                                track.track_len,
                                track.thumb_len,
                                track.max_offset,
                            );
                            let cur = handle_move.offset();
                            handle_move.set_offset(Point::new(px(next_x), cur.y));
                            window.refresh();
                        }
                    }
                }
                return;
            }

            let next_hovered = if v_hitbox_move.as_ref().is_some_and(|hb| hb.is_hovered(window)) {
                Some(DragAxis::Vertical)
            } else if h_hitbox_move.as_ref().is_some_and(|hb| hb.is_hovered(window)) {
                Some(DragAxis::Horizontal)
            } else {
                None
            };
            let mut st = state_move.borrow_mut();
            if st.hovered_axis != next_hovered {
                st.hovered_axis = next_hovered;
                window.refresh();
            }
        });

        let state_up = Rc::clone(&prepaint.state);
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, _cx| {
            if phase != gpui::DispatchPhase::Bubble || event.button != MouseButton::Left {
                return;
            }
            if state_up.borrow_mut().dragging.take().is_some() {
                window.refresh();
            }
        });
    }
}
