use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, App, Bounds, ElementId, IntoElement, PathBuilder, Pixels, Point,
    RenderOnce, Rgba, Window, canvas, div, point, prelude::*, px,
};

use crate::theme::{OrbitTheme, rgba_hex};

const SPINNER_ROTATION_MS: u64 = 850;
const SPINNER_SWEEP_RADIANS: f32 = TAU * 0.68;

/// Diameter presets for [`Spinner`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SpinnerSize {
    Xs,
    #[default]
    Sm,
    Md,
    Lg,
}

impl SpinnerSize {
    /// Returns the diameter in pixels and corresponding stroke thickness.
    pub const fn metrics(self) -> (Pixels, Pixels) {
        match self {
            Self::Xs => (px(12.0), px(1.75)),
            Self::Sm => (px(16.0), px(2.0)),
            Self::Md => (px(20.0), px(2.25)),
            Self::Lg => (px(28.0), px(2.75)),
        }
    }
}

/// Shared pure-GPU circular arc painter used by [`Spinner`] and [`crate::ProgressRing`].
#[derive(IntoElement)]
pub(crate) struct ArcRing {
    diameter: Pixels,
    stroke_width: Pixels,
    start_angle: f32,
    sweep_angle: f32,
    track_color: Rgba,
    arc_color: Rgba,
}

impl ArcRing {
    pub(crate) fn new(
        diameter: Pixels,
        stroke_width: Pixels,
        start_angle: f32,
        sweep_angle: f32,
        track_color: Rgba,
        arc_color: Rgba,
    ) -> Self {
        Self {
            diameter,
            stroke_width,
            start_angle,
            sweep_angle,
            track_color,
            arc_color,
        }
    }

    pub(crate) fn with_start_angle(mut self, start_angle: f32) -> Self {
        self.start_angle = start_angle;
        self
    }
}

pub(crate) fn build_arc_path(
    center: Point<Pixels>,
    radius: f32,
    stroke_width: Pixels,
    start_angle: f32,
    sweep_angle: f32,
    segments: usize,
) -> Option<gpui::Path> {
    if radius <= 0.5 || !sweep_angle.is_finite() || sweep_angle.abs() < 0.001 {
        return None;
    }

    let steps = segments.max(8);
    let clamped_sweep = sweep_angle.clamp(-TAU, TAU);
    let mut builder = PathBuilder::stroke(stroke_width);
    let cx = f32::from(center.x);
    let cy = f32::from(center.y);

    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let angle = start_angle + clamped_sweep * t;
        let pt = point(px(cx + radius * angle.cos()), px(cy + radius * angle.sin()));
        if i == 0 {
            builder.move_to(pt);
        } else {
            builder.line_to(pt);
        }
    }

    builder.build().ok()
}

impl RenderOnce for ArcRing {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let stroke_width = self.stroke_width;
        let start_angle = self.start_angle;
        let sweep_angle = self.sweep_angle;
        let track_color = self.track_color;
        let arc_color = self.arc_color;

        div()
            .w(self.diameter)
            .h(self.diameter)
            .flex_shrink_0()
            .child(
                canvas(
                    |_bounds, _window, _cx| {},
                    move |bounds: Bounds<Pixels>, _, window, _cx| {
                        let diameter = f32::from(bounds.size.width).min(f32::from(bounds.size.height));
                        let stroke = f32::from(stroke_width).clamp(1.0, diameter * 0.45);
                        let radius = (diameter - stroke) * 0.5;
                        let center = bounds.center();

                        if track_color.a > 0.001
                            && let Some(track) =
                                build_arc_path(center, radius, px(stroke), 0.0, TAU, 48)
                        {
                            window.paint_path(track, track_color);
                        }

                        if arc_color.a > 0.001
                            && let Some(arc) = build_arc_path(
                                center,
                                radius,
                                px(stroke),
                                start_angle,
                                sweep_angle,
                                48,
                            )
                        {
                            window.paint_path(arc, arc_color);
                        }
                    },
                )
                .size_full(),
            )
    }
}

/// Pure-GPUI rotating vector spinner styled via [`OrbitTheme`].
#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    size: SpinnerSize,
    color: Option<Rgba>,
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    /// Creates a small (`16px`) accent-tinted spinner.
    pub fn new() -> Self {
        Self {
            id: ElementId::Name("orbit-spinner".into()),
            size: SpinnerSize::Sm,
            color: None,
        }
    }

    /// Overrides the animation element ID when multiple independent spinners are rendered.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the spinner diameter (`Xs`, `Sm`, `Md`, or `Lg`).
    pub fn size(mut self, size: SpinnerSize) -> Self {
        self.size = size;
        self
    }

    /// Overrides the foreground arc color (defaults to `OrbitTheme::accent.accent`).
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let (diameter, stroke_width) = self.size.metrics();
        let arc_color = self.color.unwrap_or(theme.accent.accent);
        let track_color = if theme.is_dark {
            rgba_hex(0xffffff, 0.14)
        } else {
            rgba_hex(0x0f172a, 0.12)
        };

        let ring = ArcRing::new(
            diameter,
            stroke_width,
            -FRAC_PI_2,
            SPINNER_SWEEP_RADIANS,
            track_color,
            arc_color,
        );

        ring.with_animation(
            self.id,
            Animation::new(Duration::from_millis(SPINNER_ROTATION_MS)).repeat_synced(),
            |ring, delta| ring.with_start_angle(-FRAC_PI_2 + delta * TAU),
        )
    }
}
