use std::rc::Rc;

use gpui::{
    App, BoxShadow, ElementId, FontWeight, Hsla, IntoElement, Pixels, RenderOnce, SharedString,
    Window, div, prelude::*, px,
};

use crate::motion::lerp;
use crate::theme::glass::OuterShadowFrame;
use crate::theme::{
    GlassBorderStyle, GlassOuterShadow, OrbitTheme, apply_text_step, rgba_hex, rgba_u8,
};

/// Callback invoked when a [`SegmentedControl`] option is selected, receiving its option `id`.
pub type SegmentSelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A single selectable segment inside [`SegmentedControl`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentOption {
    pub id: SharedString,
    pub label: SharedString,
}

impl SegmentOption {
    /// Creates a segment option with stable `id` and visible `label`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// Reusable pill segmented control supporting both compact auto-sized segments and
/// fixed-width spring-gliding active indicators.
///
/// Automatically adapts between [`crate::SurfaceMaterial::Noir`] and [`crate::SurfaceMaterial::Glass`],
/// honoring `OrbitTheme::glass_config` (`round_corners`, `border`, `shadows`, `tint`).
#[derive(IntoElement)]
pub struct SegmentedControl {
    id: SharedString,
    options: Vec<SegmentOption>,
    selected_id: SharedString,
    item_width: Option<Pixels>,
    indicator_progress: Option<f32>,
    accent_active: bool,
    on_select: Option<SegmentSelectHandler>,
}

impl SegmentedControl {
    /// Creates a segmented control with `id`, initial `selected_id`, and `options`.
    pub fn new(
        id: impl Into<SharedString>,
        selected_id: impl Into<SharedString>,
        options: impl IntoIterator<Item = SegmentOption>,
    ) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().collect(),
            selected_id: selected_id.into(),
            item_width: None,
            indicator_progress: None,
            accent_active: false,
            on_select: None,
        }
    }

    /// Sets a fixed per-segment width so a continuous sliding pill indicator can glide smoothly
    /// across options when paired with [`Self::indicator_progress`].
    pub fn item_width(mut self, width: Pixels) -> Self {
        self.item_width = Some(width);
        self
    }

    /// Supplies a spring-driven index position (`0.0..(options.len() - 1)`) for the active pill.
    pub fn indicator_progress(mut self, progress: f32) -> Self {
        if progress.is_finite() {
            self.indicator_progress = Some(progress);
        }
        self
    }

    /// Tints the active pill subtly with `OrbitTheme::accent` (useful for primary top navigation).
    pub fn accent_active(mut self, accent_active: bool) -> Self {
        self.accent_active = accent_active;
        self
    }

    /// Registers a selection handler invoked with the clicked option's `id`.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SegmentedControl {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        const TRACK_PAD: f32 = 3.0;
        const ITEM_GAP: f32 = 2.0;
        const ITEM_H: f32 = 28.0;

        let theme = OrbitTheme::get(cx);
        let radius = theme.pill_radius();

        let track_bg = if theme.is_dark {
            rgba_hex(0xffffff, 0.08)
        } else {
            rgba_hex(0x0f172a, 0.07)
        };

        let active_bg = if self.accent_active {
            gpui::Rgba {
                a: if theme.is_dark { 0.34 } else { 0.24 },
                ..theme.accent.accent
            }
        } else if theme.is_dark {
            rgba_hex(0xffffff, 0.18)
        } else {
            rgba_hex(0xffffff, 0.90)
        };

        let track_border = theme.control_border();
        let active_border = match theme.glass_config.border {
            GlassBorderStyle::Off => rgba_u8(0, 0, 0, 0.0),
            GlassBorderStyle::Normal => theme.glass.border_rim,
            GlassBorderStyle::Clearer => theme.glass.border_rim_strong,
        };

        let mut active_inset_shadows = Vec::new();
        if theme.glass_config.border != GlassBorderStyle::Off {
            let specular: Hsla =
                rgba_hex(0xffffff, if theme.is_dark { 0.24 } else { 0.90 }).into();
            active_inset_shadows.push(
                BoxShadow::new(px(0.0), px(1.0), specular)
                    .blur_radius(px(0.5))
                    .inset(),
            );
        }
        let active_outer_shadow = if theme.glass_config.sanitized().shadows > 0.01 {
            let s = theme.glass_config.sanitized().shadows;
            let peak_alpha = if theme.is_dark {
                lerp(0.06, 0.24, s)
            } else {
                lerp(0.03, 0.10, s)
            };
            Some(GlassOuterShadow {
                color: gpui::Rgba {
                    a: peak_alpha,
                    ..theme.glass.shadow_ambient
                },
                blur: px(lerp(4.0, 12.0, s)),
            })
        } else {
            None
        };

        let sliding_width = self
            .item_width
            .filter(|_| self.indicator_progress.is_some() && !self.options.is_empty());

        let mut track = div()
            .id(ElementId::Name(self.id.clone()))
            .relative()
            .p(px(TRACK_PAD))
            .rounded(radius)
            .bg(track_bg)
            .border_1()
            .border_color(track_border)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(ITEM_GAP))
            .flex_shrink_0();

        if let (Some(item_w), Some(progress)) = (sliding_width, self.indicator_progress) {
            let item_w_f32: f32 = item_w.into();
            let indicator_x = TRACK_PAD + progress * (item_w_f32 + ITEM_GAP);
            let indicator = div()
                .absolute()
                .top(px(TRACK_PAD))
                .left(px(indicator_x))
                .w(item_w)
                .h(px(ITEM_H))
                .rounded(radius)
                .bg(active_bg)
                .border_1()
                .border_color(active_border)
                .shadow(active_inset_shadows.clone())
                .into_any_element();
            let indicator = match active_outer_shadow {
                Some(shadow) => OuterShadowFrame::new(indicator, radius, shadow).into_any_element(),
                None => indicator,
            };
            track = track.child(indicator);
        }

        let group_id = self.id;
        let handler = self.on_select;
        let primary_text = theme.text.primary;
        let secondary_text = theme.text.secondary;

        for opt in self.options {
            let is_active = opt.id == self.selected_id;
            let debug_key = format!("{group_id}-{}", opt.id);
            let mut item = apply_text_step(div(), theme.typography.size_xs)
                .id(SharedString::from(debug_key.clone()))
                .debug_selector(move || debug_key.clone())
                .h(px(ITEM_H))
                .rounded(radius)
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .font(theme.typography.ui_font(if is_active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                }))
                .text_color(if is_active {
                    primary_text
                } else {
                    secondary_text
                });

            if let Some(fixed_w) = self.item_width {
                item = item.w(fixed_w);
            } else {
                item = item.px(px(16.0));
            }

            let paint_static_active = is_active && sliding_width.is_none();
            if paint_static_active {
                item = item
                    .bg(active_bg)
                    .border_1()
                    .border_color(active_border)
                    .shadow(active_inset_shadows.clone());
            } else if !is_active {
                item = item.hover(move |s| s.text_color(primary_text));
            }

            if let Some(cb) = &handler {
                let cb = Rc::clone(cb);
                let opt_id = opt.id;
                item = item.on_click(move |_ev, window, cx| {
                    cb(&opt_id, window, cx);
                });
            }

            let item_el = item.child(opt.label).into_any_element();
            let item_el = match (paint_static_active, active_outer_shadow) {
                (true, Some(shadow)) => {
                    OuterShadowFrame::new(item_el, radius, shadow).into_any_element()
                }
                _ => item_el,
            };
            track = track.child(item_el);
        }

        track
    }
}
