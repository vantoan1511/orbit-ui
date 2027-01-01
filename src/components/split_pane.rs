use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, CursorStyle, Element, ElementId, GlobalElementId, Hitbox,
    HitboxBehavior, InspectorElementId, IntoElement, LayoutId, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Style, Window, div, fill, point, prelude::*, px,
    relative, size,
};

use crate::theme::OrbitTheme;

const DEFAULT_MIN_PANEL_SIZE_PX: f32 = 80.0;
const DEFAULT_HANDLE_HIT_THICKNESS_PX: f32 = 5.0;

/// Orientation of a [`SplitPane`] container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitAxis {
    /// Arranges panels side-by-side (left to right) with vertical drag handles.
    Horizontal,
    /// Stacks panels top-to-bottom with horizontal drag handles.
    Vertical,
}

/// Single resizable child pane inside a [`SplitPane`].
pub struct SplitPanel {
    child: Option<AnyElement>,
    initial_size: Option<Pixels>,
    min_size: Pixels,
    max_size: Option<Pixels>,
}

impl Default for SplitPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl SplitPanel {
    /// Creates an empty split panel with an `80px` minimum size floor.
    pub fn new() -> Self {
        Self {
            child: None,
            initial_size: None,
            min_size: px(DEFAULT_MIN_PANEL_SIZE_PX),
            max_size: None,
        }
    }

    /// Sets the content rendered inside this panel.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.child = Some(child.into_any_element());
        self
    }

    /// Sets an initial preferred size along the split axis.
    pub fn size(mut self, size: Pixels) -> Self {
        self.initial_size = Some(size);
        self
    }

    /// Sets the minimum allowed size along the split axis.
    pub fn min_size(mut self, min_size: Pixels) -> Self {
        self.min_size = min_size;
        self
    }

    /// Sets an optional maximum allowed size along the split axis.
    pub fn max_size(mut self, max_size: Pixels) -> Self {
        self.max_size = Some(max_size);
        self
    }
}

/// Shorthand constructor for [`SplitPanel::new`].
pub fn split_panel() -> SplitPanel {
    SplitPanel::new()
}

/// Normalizes positive panel ratios so they sum to `1.0`.
pub fn normalize_split_ratios(ratios: &[f32], panel_count: usize) -> Vec<f32> {
    if panel_count == 0 {
        return Vec::new();
    }
    if ratios.len() != panel_count {
        return vec![1.0 / panel_count as f32; panel_count];
    }
    let sum: f32 = ratios
        .iter()
        .copied()
        .filter(|r| r.is_finite() && *r > 0.0)
        .sum();
    if !sum.is_finite() || sum <= 0.0 {
        return vec![1.0 / panel_count as f32; panel_count];
    }
    ratios
        .iter()
        .map(|r| {
            if r.is_finite() && *r > 0.0 {
                *r / sum
            } else {
                0.0
            }
        })
        .collect()
}

/// Applies a drag delta (in pixels) across adjacent panels `handle_ix` and `handle_ix + 1`,
/// enforcing min/max bounds while keeping their combined pixel budget constant.
pub fn resize_adjacent_split_ratios(
    ratios: &mut [f32],
    handle_ix: usize,
    delta_px: f32,
    container_px: f32,
    min_sizes: &[f32],
    max_sizes: &[Option<f32>],
) -> bool {
    if handle_ix + 1 >= ratios.len()
        || !delta_px.is_finite()
        || !container_px.is_finite()
        || container_px <= 1.0
    {
        return false;
    }

    let left_ix = handle_ix;
    let right_ix = handle_ix + 1;
    let left_px = ratios[left_ix] * container_px;
    let right_px = ratios[right_ix] * container_px;
    let pair_px = left_px + right_px;
    if pair_px <= 1.0 {
        return false;
    }

    let left_min = min_sizes
        .get(left_ix)
        .copied()
        .unwrap_or(DEFAULT_MIN_PANEL_SIZE_PX)
        .max(0.0);
    let right_min = min_sizes
        .get(right_ix)
        .copied()
        .unwrap_or(DEFAULT_MIN_PANEL_SIZE_PX)
        .max(0.0);
    let left_max = max_sizes
        .get(left_ix)
        .and_then(|v| *v)
        .unwrap_or(pair_px)
        .max(left_min);
    let right_max = max_sizes
        .get(right_ix)
        .and_then(|v| *v)
        .unwrap_or(pair_px)
        .max(right_min);

    let effective_min_left = left_min.min(pair_px * 0.5).max(pair_px - right_max);
    let effective_max_left = left_max.min(pair_px - right_min.min(pair_px * 0.5));
    if effective_max_left < effective_min_left {
        return false;
    }

    let next_left_px = (left_px + delta_px).clamp(effective_min_left, effective_max_left);
    let next_right_px = (pair_px - next_left_px).max(0.0);

    if (next_left_px - left_px).abs() < 0.25 {
        return false;
    }

    ratios[left_ix] = next_left_px / container_px;
    ratios[right_ix] = next_right_px / container_px;
    true
}

#[derive(Debug, Clone)]
struct SplitDragState {
    handle_ix: usize,
    start_pointer_px: f32,
    start_ratios: Vec<f32>,
}

#[derive(Debug, Default)]
struct SplitPaneState {
    ratios: Vec<f32>,
    hovered_handle: Option<usize>,
    dragging: Option<SplitDragState>,
}

/// Resizable multi-panel container supporting horizontal and vertical drag handles.
pub struct SplitPane {
    id: ElementId,
    axis: SplitAxis,
    panels: Vec<SplitPanel>,
    handle_thickness: Pixels,
}

impl SplitPane {
    /// Creates an empty split pane along `axis`.
    pub fn new(id: impl Into<ElementId>, axis: SplitAxis) -> Self {
        Self {
            id: id.into(),
            axis,
            panels: Vec::new(),
            handle_thickness: px(DEFAULT_HANDLE_HIT_THICKNESS_PX),
        }
    }

    /// Appends a [`SplitPanel`] child.
    pub fn child(mut self, panel: SplitPanel) -> Self {
        self.panels.push(panel);
        self
    }

    /// Appends multiple [`SplitPanel`] children.
    pub fn children(mut self, panels: impl IntoIterator<Item = SplitPanel>) -> Self {
        self.panels.extend(panels);
        self
    }

    /// Overrides the drag handle hit-target thickness (default `5px`).
    pub fn handle_thickness(mut self, thickness: Pixels) -> Self {
        self.handle_thickness = thickness;
        self
    }

    fn initial_ratios(&self) -> Vec<f32> {
        let count = self.panels.len();
        if count == 0 {
            return Vec::new();
        }
        if self.panels.iter().any(|p| p.initial_size.is_some()) {
            let weights: Vec<f32> = self
                .panels
                .iter()
                .map(|p| {
                    p.initial_size
                        .map(f32::from)
                        .unwrap_or_else(|| f32::from(p.min_size).max(DEFAULT_MIN_PANEL_SIZE_PX))
                })
                .collect();
            normalize_split_ratios(&weights, count)
        } else {
            vec![1.0 / count as f32; count]
        }
    }
}

/// Creates a horizontal [`SplitPane`] (panels laid out left-to-right).
pub fn h_split(id: impl Into<ElementId>) -> SplitPane {
    SplitPane::new(id, SplitAxis::Horizontal)
}

/// Creates a vertical [`SplitPane`] (panels stacked top-to-bottom).
pub fn v_split(id: impl Into<ElementId>) -> SplitPane {
    SplitPane::new(id, SplitAxis::Vertical)
}

#[doc(hidden)]
pub struct SplitPaneLayoutState {
    root: AnyElement,
    state: Rc<RefCell<SplitPaneState>>,
    min_sizes: Vec<f32>,
    max_sizes: Vec<Option<f32>>,
}

#[doc(hidden)]
pub struct SplitPanePrepaintState {
    handle_hitboxes: Vec<(usize, Bounds<Pixels>, Hitbox)>,
}

impl Element for SplitPane {
    type RequestLayoutState = SplitPaneLayoutState;
    type PrepaintState = SplitPanePrepaintState;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let panel_count = self.panels.len();
        let initial_ratios = self.initial_ratios();
        let state = if let Some(global_id) = id {
            window.with_element_state::<Rc<RefCell<SplitPaneState>>, _>(
                global_id,
                |existing, _window| {
                    let s = existing.unwrap_or_else(|| {
                        Rc::new(RefCell::new(SplitPaneState {
                            ratios: initial_ratios.clone(),
                            hovered_handle: None,
                            dragging: None,
                        }))
                    });
                    {
                        let mut guard = s.borrow_mut();
                        if guard.ratios.len() != panel_count {
                            guard.ratios = initial_ratios.clone();
                            guard.dragging = None;
                            guard.hovered_handle = None;
                        }
                    }
                    (Rc::clone(&s), s)
                },
            )
        } else {
            Rc::new(RefCell::new(SplitPaneState {
                ratios: initial_ratios,
                hovered_handle: None,
                dragging: None,
            }))
        };

        let ratios = normalize_split_ratios(&state.borrow().ratios, panel_count);
        let min_sizes: Vec<f32> = self.panels.iter().map(|p| f32::from(p.min_size)).collect();
        let max_sizes: Vec<Option<f32>> = self
            .panels
            .iter()
            .map(|p| p.max_size.map(f32::from))
            .collect();

        let mut container = div().size_full().min_w(px(0.0)).min_h(px(0.0)).flex();
        container = match self.axis {
            SplitAxis::Horizontal => container.flex_row(),
            SplitAxis::Vertical => container.flex_col(),
        };

        let panels = std::mem::take(&mut self.panels);
        for (ix, panel) in panels.into_iter().enumerate() {
            let ratio = ratios.get(ix).copied().unwrap_or(1.0);
            let mut slot = div()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .overflow_hidden()
                .flex()
                .flex_col();

            slot = match self.axis {
                SplitAxis::Horizontal => slot.h_full().w(relative(ratio)),
                SplitAxis::Vertical => slot.w_full().h(relative(ratio)),
            };
            if let Some(child) = panel.child {
                slot = slot.child(child);
            }
            container = container.child(slot);
        }

        let mut root = container.into_any_element();
        let layout_id = root.request_layout(window, cx);
        let style = Style::default();
        let wrapper_id = window.request_layout(
            Style {
                size: gpui::Size::new(relative(1.0).into(), relative(1.0).into()),
                ..style
            },
            [layout_id],
            cx,
        );

        (
            wrapper_id,
            SplitPaneLayoutState {
                root,
                state,
                min_sizes,
                max_sizes,
            },
        )
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        request_layout.root.prepaint(window, cx);

        let ratios = request_layout.state.borrow().ratios.clone();
        let handle_count = ratios.len().saturating_sub(1);
        let mut handle_hitboxes = Vec::with_capacity(handle_count);
        let hit_thickness = f32::from(self.handle_thickness).max(3.0);
        let half = hit_thickness * 0.5;
        let container_len = match self.axis {
            SplitAxis::Horizontal => f32::from(bounds.size.width),
            SplitAxis::Vertical => f32::from(bounds.size.height),
        };

        let mut accum = 0.0_f32;
        for (handle_ix, &ratio) in ratios.iter().take(handle_count).enumerate() {
            accum += ratio * container_len;
            let handle_bounds = match self.axis {
                SplitAxis::Horizontal => Bounds::new(
                    point(bounds.origin.x + px(accum - half), bounds.origin.y),
                    size(px(hit_thickness), bounds.size.height),
                ),
                SplitAxis::Vertical => Bounds::new(
                    point(bounds.origin.x, bounds.origin.y + px(accum - half)),
                    size(bounds.size.width, px(hit_thickness)),
                ),
            };
            let hitbox = window.insert_hitbox(handle_bounds, HitboxBehavior::Normal);
            handle_hitboxes.push((handle_ix, handle_bounds, hitbox));
        }

        SplitPanePrepaintState { handle_hitboxes }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        request_layout.root.paint(window, cx);

        let theme = OrbitTheme::get(cx);
        let axis = self.axis;
        let cursor = match axis {
            SplitAxis::Horizontal => CursorStyle::ResizeLeftRight,
            SplitAxis::Vertical => CursorStyle::ResizeUpDown,
        };
        let (hovered_handle, dragging_handle) = {
            let st = request_layout.state.borrow();
            (st.hovered_handle, st.dragging.as_ref().map(|d| d.handle_ix))
        };

        for (handle_ix, handle_bounds, hitbox) in &prepaint.handle_hitboxes {
            window.set_cursor_style(cursor, hitbox);
            let is_active = dragging_handle == Some(*handle_ix);
            let is_hovered = hovered_handle == Some(*handle_ix);
            let line_thickness = if is_active || is_hovered { 2.0 } else { 1.0 };
            let line_color = if is_active {
                theme.accent.accent
            } else if is_hovered {
                theme.accent.accent.opacity(0.65)
            } else {
                theme.border.subtle
            };

            let line_bounds = match axis {
                SplitAxis::Horizontal => {
                    let cx_pos = f32::from(handle_bounds.center().x) - line_thickness * 0.5;
                    Bounds::new(
                        point(px(cx_pos), handle_bounds.origin.y),
                        size(px(line_thickness), handle_bounds.size.height),
                    )
                }
                SplitAxis::Vertical => {
                    let cy_pos = f32::from(handle_bounds.center().y) - line_thickness * 0.5;
                    Bounds::new(
                        point(handle_bounds.origin.x, px(cy_pos)),
                        size(handle_bounds.size.width, px(line_thickness)),
                    )
                }
            };
            window.paint_quad(fill(line_bounds, line_color));
        }

        let state_down = Rc::clone(&request_layout.state);
        let hitboxes_down: Vec<(usize, Hitbox)> = prepaint
            .handle_hitboxes
            .iter()
            .map(|(ix, _, hb)| (*ix, hb.clone()))
            .collect();

        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _cx| {
            if phase != gpui::DispatchPhase::Bubble || event.button != MouseButton::Left {
                return;
            }
            for (handle_ix, hitbox) in &hitboxes_down {
                if hitbox.is_hovered(window) {
                    let mut st = state_down.borrow_mut();
                    if event.click_count >= 2 && handle_ix + 1 < st.ratios.len() {
                        let pair = st.ratios[*handle_ix] + st.ratios[*handle_ix + 1];
                        st.ratios[*handle_ix] = pair * 0.5;
                        st.ratios[*handle_ix + 1] = pair * 0.5;
                        st.dragging = None;
                        window.refresh();
                        return;
                    }
                    let pointer_px = match axis {
                        SplitAxis::Horizontal => f32::from(event.position.x),
                        SplitAxis::Vertical => f32::from(event.position.y),
                    };
                    let start_ratios = st.ratios.clone();
                    st.dragging = Some(SplitDragState {
                        handle_ix: *handle_ix,
                        start_pointer_px: pointer_px,
                        start_ratios,
                    });
                    window.refresh();
                    return;
                }
            }
        });

        let state_move = Rc::clone(&request_layout.state);
        let hitboxes_move: Vec<(usize, Hitbox)> = prepaint
            .handle_hitboxes
            .iter()
            .map(|(ix, _, hb)| (*ix, hb.clone()))
            .collect();
        let min_sizes = request_layout.min_sizes.clone();
        let max_sizes = request_layout.max_sizes.clone();
        let container_px = match axis {
            SplitAxis::Horizontal => f32::from(bounds.size.width),
            SplitAxis::Vertical => f32::from(bounds.size.height),
        };

        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _cx| {
            if phase != gpui::DispatchPhase::Bubble {
                return;
            }
            let drag_snapshot = state_move.borrow().dragging.clone();
            if let Some(drag) = drag_snapshot {
                if event.pressed_button != Some(MouseButton::Left) {
                    state_move.borrow_mut().dragging = None;
                    window.refresh();
                    return;
                }
                let pointer_px = match axis {
                    SplitAxis::Horizontal => f32::from(event.position.x),
                    SplitAxis::Vertical => f32::from(event.position.y),
                };
                let delta_px = pointer_px - drag.start_pointer_px;
                let mut next_ratios = drag.start_ratios;
                if resize_adjacent_split_ratios(
                    &mut next_ratios,
                    drag.handle_ix,
                    delta_px,
                    container_px,
                    &min_sizes,
                    &max_sizes,
                ) {
                    state_move.borrow_mut().ratios = next_ratios;
                    window.refresh();
                }
                return;
            }

            let next_hovered = hitboxes_move
                .iter()
                .find_map(|(ix, hb)| hb.is_hovered(window).then_some(*ix));
            let mut st = state_move.borrow_mut();
            if st.hovered_handle != next_hovered {
                st.hovered_handle = next_hovered;
                window.refresh();
            }
        });

        let state_up = Rc::clone(&request_layout.state);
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
