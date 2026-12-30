use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, BoxShadow, ElementId, Hsla, IntoElement, MouseButton, Pixels, RenderOnce, Window,
    canvas, div, prelude::*, px,
};

use crate::theme::{OrbitTheme, rgba_hex, rgba_u8};

/// Callback invoked as a [`Slider`] is clicked or dragged, receiving a normalized `0.0..=1.0` value.
pub type SliderChangeHandler = Rc<dyn Fn(&f32, &mut Window, &mut App)>;

/// Visual presentation style for [`Slider`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SliderVariant {
    /// Rounded pill track with a circular accent knob (like Smooth's Tint slider).
    Knob,
    /// Chunky capsule track filled with an accent pill bar (like Smooth's Shadows & Corners sliders).
    #[default]
    Capsule,
}

/// Maps a pointer `x` coordinate within a track `[left, left + width]` into `0.0..=1.0`.
pub fn normalize_slider_position(x: f32, left: f32, width: f32, inset: f32) -> f32 {
    if !x.is_finite() || !left.is_finite() || !width.is_finite() || width <= inset * 2.0 {
        return 0.0;
    }
    let usable = width - inset * 2.0;
    ((x - (left + inset)) / usable).clamp(0.0, 1.0)
}

/// Click-and-drag interactive slider styled via [`OrbitTheme`].
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    variant: SliderVariant,
    width: Pixels,
    on_change: Option<SliderChangeHandler>,
}

impl Slider {
    /// Creates a `Capsule` slider with `id` and normalized `value` (`0.0..=1.0`).
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        let clamped = if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        };
        Self {
            id: id.into(),
            value: clamped,
            variant: SliderVariant::Capsule,
            width: px(160.0),
            on_change: None,
        }
    }

    /// Chooses between [`SliderVariant::Knob`] and [`SliderVariant::Capsule`].
    pub fn variant(mut self, variant: SliderVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the slider track width in logical pixels.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    /// Registers a callback invoked on click or left-button drag with the new `0.0..=1.0` value.
    pub fn on_change(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let track_bg = if theme.is_dark {
            rgba_hex(0xffffff, 0.12)
        } else {
            rgba_hex(0x0f172a, 0.11)
        };
        let track_w_f32: f32 = self.width.into();
        let bounds_cell = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let inset = match self.variant {
            SliderVariant::Knob => 12.0_f32,
            SliderVariant::Capsule => 13.0_f32,
        };

        let bounds_for_canvas = Rc::clone(&bounds_cell);
        let bounds_tracker = canvas(
            move |bounds, _window, _cx| {
                bounds_for_canvas.set(bounds);
            },
            |_bounds, (), _window, _cx| {},
        )
        .absolute()
        .inset_0()
        .size_full();

        let track_visual = match self.variant {
            SliderVariant::Knob => {
                let track_h = 24.0_f32;
                let knob_d = 26.0_f32;
                let travel = (track_w_f32 - knob_d).max(0.0);
                let knob_x = self.value * travel;
                let knob_shadow: Hsla = rgba_u8(0, 0, 0, 0.30).into();
                let specular: Hsla = rgba_hex(0xffffff, 0.32).into();

                div()
                    .relative()
                    .w(self.width)
                    .h(px(knob_d))
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .w_full()
                            .h(px(track_h))
                            .rounded(theme.radius.pill)
                            .bg(track_bg),
                    )
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left(px(knob_x))
                            .w(px(knob_d))
                            .h(px(knob_d))
                            .rounded(theme.radius.pill)
                            .bg(theme.accent.accent)
                            .shadow(vec![
                                BoxShadow::new(px(0.0), px(1.0), specular)
                                    .blur_radius(px(1.0))
                                    .inset(),
                                BoxShadow::new(px(0.0), px(2.0), knob_shadow).blur_radius(px(6.0)),
                            ]),
                    )
            }
            SliderVariant::Capsule => {
                let track_h = 26.0_f32;
                let fill_w = (track_h + (track_w_f32 - track_h).max(0.0) * self.value)
                    .clamp(track_h, track_w_f32.max(track_h));
                let specular: Hsla = rgba_hex(0xffffff, 0.25).into();

                div()
                    .relative()
                    .w(self.width)
                    .h(px(track_h))
                    .rounded(theme.radius.pill)
                    .bg(track_bg)
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(px(fill_w))
                            .rounded(theme.radius.pill)
                            .bg(theme.accent.accent)
                            .shadow(vec![
                                BoxShadow::new(px(0.0), px(1.0), specular)
                                    .blur_radius(px(0.5))
                                    .inset(),
                            ]),
                    )
            }
        };

        let mut root = div()
            .id(self.id)
            .relative()
            .py(px(5.0))
            .cursor_pointer()
            .flex_shrink_0()
            .child(track_visual)
            .child(bounds_tracker);

        if let Some(handler) = self.on_change {
            let bounds_down = Rc::clone(&bounds_cell);
            let handler_down = Rc::clone(&handler);
            root = root.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                let rect = bounds_down.get();
                let left: f32 = rect.left().into();
                let width: f32 = rect.size.width.into();
                let x: f32 = event.position.x.into();
                let next = normalize_slider_position(x, left, width, inset);
                handler_down(&next, window, cx);
            });

            let bounds_move = bounds_cell;
            root = root.on_mouse_move(move |event, window, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    let rect = bounds_move.get();
                    let left: f32 = rect.left().into();
                    let width: f32 = rect.size.width.into();
                    let x: f32 = event.position.x.into();
                    let next = normalize_slider_position(x, left, width, inset);
                    handler(&next, window, cx);
                }
            });
        }

        root
    }
}

#[cfg(test)]
#[path = "../tests/controls.rs"]
mod tests;
