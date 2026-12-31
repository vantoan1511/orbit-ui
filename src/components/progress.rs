use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

use gpui::{
    Animation, AnimationExt as _, App, ElementId, IntoElement, Pixels, RenderOnce, Rgba, Window,
    div, prelude::*, px, relative,
};

use crate::components::spinner::ArcRing;
use crate::theme::{OrbitTheme, rgba_hex};

const INDETERMINATE_PERIOD_MS: u64 = 1100;

/// Track thickness presets for [`ProgressBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ProgressSize {
    Xs,
    #[default]
    Sm,
    Md,
}

impl ProgressSize {
    /// Returns the track height in pixels.
    pub const fn height(self) -> Pixels {
        match self {
            Self::Xs => px(4.0),
            Self::Sm => px(6.0),
            Self::Md => px(8.0),
        }
    }
}

/// Clamps a progress percentage to `0.0..=100.0`, mapping non-finite values to `0.0`.
pub fn clamp_progress_percent(value: f32) -> f32 {
    if !value.is_finite() {
        return 0.0;
    }
    value.clamp(0.0, 100.0)
}

/// Horizontal determinate or indeterminate progress bar styled via [`OrbitTheme`].
#[derive(IntoElement)]
pub struct ProgressBar {
    id: ElementId,
    value: f32,
    size: ProgressSize,
    color: Option<Rgba>,
    loading: bool,
}

impl ProgressBar {
    /// Creates a `0%` small horizontal progress bar with `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0.0,
            size: ProgressSize::Sm,
            color: None,
            loading: false,
        }
    }

    /// Sets the progress percentage (`0.0..=100.0`).
    pub fn value(mut self, value: f32) -> Self {
        self.value = clamp_progress_percent(value);
        self
    }

    /// Sets the track thickness (`Xs`, `Sm`, or `Md`).
    pub fn size(mut self, size: ProgressSize) -> Self {
        self.size = size;
        self
    }

    /// Overrides the fill color (defaults to `OrbitTheme::accent.accent`).
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Switches the bar into an indeterminate pulsing/loading state.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let height = self.size.height();
        let track_bg = if theme.is_dark {
            rgba_hex(0xffffff, 0.12)
        } else {
            rgba_hex(0x0f172a, 0.10)
        };
        let fill_color = self.color.unwrap_or(theme.accent.accent);
        let fraction = clamp_progress_percent(self.value) / 100.0;

        let track = div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .h(height)
            .rounded(theme.radius.pill)
            .bg(track_bg)
            .overflow_hidden();

        if self.loading {
            let segment = div()
                .absolute()
                .top_0()
                .bottom_0()
                .w(relative(0.32))
                .rounded(theme.radius.pill)
                .bg(fill_color)
                .with_animation(
                    self.id,
                    Animation::new(Duration::from_millis(INDETERMINATE_PERIOD_MS)).repeat_synced(),
                    |el, delta| el.left(relative(-0.32 + delta * 1.32)),
                );

            track.child(segment)
        } else {
            track.child(
                div()
                    .h_full()
                    .w(relative(fraction))
                    .rounded(theme.radius.pill)
                    .bg(fill_color),
            )
        }
    }
}

/// Circular determinate or indeterminate progress ring rendered via GPUI vector paths.
#[derive(IntoElement)]
pub struct ProgressRing {
    id: ElementId,
    value: f32,
    diameter: Pixels,
    stroke_width: Pixels,
    color: Option<Rgba>,
    loading: bool,
}

impl ProgressRing {
    /// Creates a `48px` circular progress ring at `0%`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0.0,
            diameter: px(48.0),
            stroke_width: px(5.0),
            color: None,
            loading: false,
        }
    }

    /// Sets the progress percentage (`0.0..=100.0`).
    pub fn value(mut self, value: f32) -> Self {
        self.value = clamp_progress_percent(value);
        self
    }

    /// Sets the outer ring diameter in pixels.
    pub fn diameter(mut self, diameter: Pixels) -> Self {
        self.diameter = diameter;
        self
    }

    /// Sets the stroke thickness of the ring track and progress arc.
    pub fn stroke_width(mut self, stroke_width: Pixels) -> Self {
        self.stroke_width = stroke_width;
        self
    }

    /// Overrides the active arc color (defaults to `OrbitTheme::accent.accent`).
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Switches the ring into an indeterminate rotating state.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
}

impl RenderOnce for ProgressRing {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let track_color = if theme.is_dark {
            rgba_hex(0xffffff, 0.12)
        } else {
            rgba_hex(0x0f172a, 0.10)
        };
        let arc_color = self.color.unwrap_or(theme.accent.accent);

        if self.loading {
            ArcRing::new(
                self.diameter,
                self.stroke_width,
                -FRAC_PI_2,
                TAU * 0.30,
                track_color,
                arc_color,
            )
            .with_animation(
                self.id,
                Animation::new(Duration::from_millis(INDETERMINATE_PERIOD_MS)).repeat_synced(),
                |ring, delta| ring.with_start_angle(-FRAC_PI_2 + delta * TAU),
            )
            .into_any_element()
        } else {
            let sweep = (clamp_progress_percent(self.value) / 100.0) * TAU;
            ArcRing::new(
                self.diameter,
                self.stroke_width,
                -FRAC_PI_2,
                sweep,
                track_color,
                arc_color,
            )
            .into_any_element()
        }
    }
}
