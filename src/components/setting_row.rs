use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::components::glass::GlassSurface;
use crate::theme::{GlassTier, OrbitTheme, apply_text_step};

/// Reusable two-column preferences row pairing a title and optional muted subtitle with a
/// right-aligned interactive control (`SegmentedControl`, `Slider`, `Switch`, `Button`, etc.).
///
/// Renders as a [`GlassTier::Subtle`] frosted surface in [`crate::SurfaceMaterial::Glass`] or a
/// canonical Noir card row in [`crate::SurfaceMaterial::Noir`].
#[derive(IntoElement)]
pub struct SettingRow {
    title: SharedString,
    subtitle: Option<SharedString>,
    control: Option<AnyElement>,
}

impl SettingRow {
    /// Creates a setting row with display `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            control: None,
        }
    }

    /// Adds a secondary muted description line beneath the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets the right-aligned interactive control for this row.
    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }
}

impl RenderOnce for SettingRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);

        let mut left = div().flex_1().min_w_0().flex().flex_col().gap(px(2.0)).child(
            apply_text_step(div(), theme.typography.size_sm)
                .font(theme.typography.ui_font(FontWeight::MEDIUM))
                .text_color(theme.text.primary)
                .child(self.title),
        );
        if let Some(sub) = self.subtitle {
            left = left.child(
                apply_text_step(div(), theme.typography.size_xs)
                    .text_color(theme.text.muted)
                    .child(sub),
            );
        }

        let mut row = div()
            .w_full()
            .min_h(px(54.0))
            .px(px(18.0))
            .py(px(10.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .child(left);

        if let Some(control) = self.control {
            row = row.child(control);
        }

        GlassSurface::with_tier(GlassTier::Subtle)
            .w_full()
            .child(row)
    }
}
