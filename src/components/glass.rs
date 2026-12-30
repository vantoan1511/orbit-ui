use gpui::{
    AnyElement, App, IntoElement, ParentElement, Pixels, Refineable, RenderOnce, Rgba,
    StyleRefinement, Styled, Window, div,
};

use crate::theme::glass::OuterShadowFrame;
use crate::theme::{GlassTier, OrbitTheme, resolve_glass_surface_style};

/// Reusable translucent glass container with top specular sheen, hairline rim, and elevation shadow.
///
/// Implements [`Styled`] and [`ParentElement`] so callers can compose layout styles and children
/// identically to [`gpui::div`] while inheriting polarity-aware glass optics from [`OrbitTheme`].
#[derive(IntoElement)]
pub struct GlassSurface {
    tier: GlassTier,
    radius: Option<Pixels>,
    lift: f32,
    accent_tint: Option<Rgba>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Default for GlassSurface {
    fn default() -> Self {
        Self::new()
    }
}

impl GlassSurface {
    /// Creates a [`GlassTier::Floating`] glass container.
    pub fn new() -> Self {
        Self::with_tier(GlassTier::Floating)
    }

    /// Creates a glass container configured at `tier`.
    pub fn with_tier(tier: GlassTier) -> Self {
        Self {
            tier,
            radius: None,
            lift: 0.0,
            accent_tint: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets the visual elevation tier (`Subtle`, `Floating`, `Elevated`, or `Pill`).
    pub fn tier(mut self, tier: GlassTier) -> Self {
        self.tier = tier;
        self
    }

    /// Overrides the tier's default corner radius.
    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Sets a spring-driven elevation factor (`0.0..=1.0`) that brightens specular edges
    /// and deepens ambient shadow on hover or focus.
    pub fn lift(mut self, lift: f32) -> Self {
        self.lift = lift;
        self
    }

    /// Blends an optional semantic or accent tint into the glass surface and rim.
    pub fn accent_tint(mut self, tint: Rgba) -> Self {
        self.accent_tint = Some(tint);
        self
    }
}

impl Styled for GlassSurface {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for GlassSurface {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for GlassSurface {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let glass = resolve_glass_surface_style(self.tier, self.lift, self.accent_tint, theme);
        let radius = self.radius.unwrap_or(glass.radius);

        let mut el = div()
            .bg(glass.background())
            .border_1()
            .border_color(glass.border)
            .rounded(radius)
            .shadow(glass.inset_shadows);

        el.style().refine(&self.style);
        let content = el.children(self.children).into_any_element();

        match glass.outer_shadow {
            Some(outer_shadow) => {
                OuterShadowFrame::new(content, radius, outer_shadow).into_any_element()
            }
            None => content,
        }
    }
}
