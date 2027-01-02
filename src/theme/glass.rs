use gpui::{
    AnyElement, App, BorderStyle, Bounds, BoxShadow, Corners, Edges, Element, ElementId,
    GlobalElementId, Hsla, InspectorElementId, LayoutId, Pixels, Rgba, Window,
    WindowBackgroundAppearance, linear_color_stop, linear_gradient, point, px, quad, size,
    transparent_black,
};

use crate::motion::lerp;
use crate::theme::{OrbitTheme, rgba_hex, rgba_u8};

/// Visual elevation tier for frosted and liquid-glass surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GlassTier {
    /// Recessed translucent well (e.g. segmented bar track, dock container, secondary tray).
    Subtle,
    /// Primary floating glass panel or card with top specular highlight and ambient shadow.
    #[default]
    Floating,
    /// Prominent raised island, expanded overlay, or hover-lifted focus panel.
    Elevated,
    /// Pill-shaped floating island or dynamic capsule with luminous glass rim.
    Pill,
}

/// Native OS backdrop rendering strategy for glass windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GlassBackgroundMode {
    /// Live acrylic blur behind the window (`WindowBackgroundAppearance::Blurred`).
    #[default]
    Live,
    /// Wallpaper-derived MicaAlt glass (`WindowBackgroundAppearance::MicaAltBackdrop`),
    /// preserving richer desktop wallpaper clarity at lower GPU cost than live blur.
    Wallpaper,
    /// Opaque rich atmospheric gradient canvas (`WindowBackgroundAppearance::Opaque`).
    Solid,
}

impl GlassBackgroundMode {
    /// Maps this mode to GPUI's native [`WindowBackgroundAppearance`].
    pub const fn window_background_appearance(self) -> WindowBackgroundAppearance {
        match self {
            Self::Live => WindowBackgroundAppearance::Blurred,
            Self::Wallpaper => WindowBackgroundAppearance::MicaAltBackdrop,
            Self::Solid => WindowBackgroundAppearance::Opaque,
        }
    }

    /// Applies this backdrop mode to a GPUI [`Window`].
    ///
    /// On Windows 11, GPUI drives `Blurred` through `SetWindowCompositionAttribute` and
    /// `Mica*` through `DwmSetWindowAttribute(DWMWA_SYSTEMBACKDROP_TYPE)` without clearing the
    /// other path. Resetting via [`WindowBackgroundAppearance::Opaque`] first clears active
    /// accent composition state so direct `Live <-> Wallpaper` switches take effect immediately.
    pub fn apply_to_window(self, window: &mut Window) {
        let target = self.window_background_appearance();
        if self != Self::Solid {
            window.set_background_appearance(WindowBackgroundAppearance::Opaque);
        }
        window.set_background_appearance(target);
        window.refresh();
    }
}

/// Outer rim visibility level for frosted glass surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GlassBorderStyle {
    /// Rimless smooth glass surfaces with clean, soft edges (default).
    #[default]
    Off,
    /// Subtle 1px translucent hairline rim.
    Normal,
    /// Higher-contrast luminous glass rim for crisp separation.
    Clearer,
}

/// User-tunable glass optics configuration applied across `GlassSurface` and `OrbitTheme`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassConfig {
    /// How strongly the glass is coloured/frosted (`0.0..=1.0`, default `0.50`).
    pub tint: f32,
    /// Layered drop shadow depth & opacity multiplier (`0.0..=1.0`, default `0.50`).
    pub shadows: f32,
    /// Corner roundness scale (`0.0..=1.0`, default `0.50` = canonical `12px–16px`).
    pub round_corners: f32,
    /// Outer glass rim visibility (`Off`, `Normal`, `Clearer`, default `Off`).
    pub border: GlassBorderStyle,
}

impl Default for GlassConfig {
    fn default() -> Self {
        Self {
            tint: 0.50,
            shadows: 0.50,
            round_corners: 0.50,
            border: GlassBorderStyle::Off,
        }
    }
}

impl GlassConfig {
    /// Crisp opaque-friendly preset (`tint = 1.0`, `shadows = 0.0`, tight corners, `Normal` rim)
    /// for apps pairing `GlassBackgroundMode::Solid` with a traditional flat aesthetic.
    pub const fn flat() -> Self {
        Self {
            tint: 1.0,
            shadows: 0.0,
            round_corners: 0.25,
            border: GlassBorderStyle::Normal,
        }
    }

    /// Clamps every scalar slider value to `0.0..=1.0`, replacing non-finite inputs with defaults.
    pub fn sanitized(self) -> Self {
        let def = Self::default();
        let sanitize = |v: f32, fallback: f32| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                fallback
            }
        };
        Self {
            tint: sanitize(self.tint, def.tint),
            shadows: sanitize(self.shadows, def.shadows),
            round_corners: sanitize(self.round_corners, def.round_corners),
            border: self.border,
        }
    }
}

/// Polarity-aware translucent glass, specular edge, and elevation shadow tokens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassTokens {
    /// Translucent wash over native OS blurred/Mica window backdrop.
    pub window_tint: Rgba,
    /// Recessed glass fill (top-to-bottom subtle sheen).
    pub subtle_top: Rgba,
    pub subtle_bottom: Rgba,
    /// Primary floating glass fill (top-to-bottom sky-lit sheen).
    pub floating_top: Rgba,
    pub floating_bottom: Rgba,
    /// Elevated / expanded island glass fill.
    pub elevated_top: Rgba,
    pub elevated_bottom: Rgba,
    /// Outer 1px translucent glass rim.
    pub border_rim: Rgba,
    /// Brighter rim used for elevated, focused, or hover-lifted surfaces.
    pub border_rim_strong: Rgba,
    /// Inset 1px top-edge specular refraction line.
    pub specular_top: Rgba,
    /// Soft inner edge sheen for depth.
    pub specular_inner: Rgba,
    /// Tight contact shadow directly beneath floating surfaces.
    pub shadow_contact: Rgba,
    /// Soft wide ambient drop shadow for floating depth.
    pub shadow_ambient: Rgba,
    /// Subtle top-left atmospheric glow for opaque fallback or canvas depth.
    pub ambient_glow_primary: Rgba,
    /// Subtle bottom-right atmospheric glow for opaque fallback or canvas depth.
    pub ambient_glow_secondary: Rgba,
}

/// Outer-only elevation shadow painted strictly outside a translucent glass surface.
///
/// GPUI's native drop `BoxShadow` rasterizes a blurred filled silhouette behind the element, which
/// bleeds through semi-transparent glass fills and darkens their interior. Painting concentric
/// transparent-interior border rings strictly outside `bounds` produces a soft outer halo with
/// zero interior darkening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassOuterShadow {
    /// Peak shadow colour immediately outside the glass edge (`a` in `0.0..=1.0`).
    pub color: Rgba,
    /// Maximum outward halo reach in logical pixels (`>= 0.0`).
    pub blur: Pixels,
}

/// One concentric outer halo ring returned by [`compute_outer_shadow_rings`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OuterShadowRing {
    /// Distance in logical pixels the ring expands outward from the element boundary.
    pub spread_px: f32,
    /// Per-ring alpha solved via Porter-Duff `over` inversion so stacked rings reproduce a smooth
    /// `erfc`-like outer shadow falloff without seams or interior bleed.
    pub alpha: f32,
}

/// Solves concentric outer shadow ring spreads and per-ring alphas for a given `blur_px` and
/// `peak_alpha`, returning an empty vector when the shadow is invisible or non-finite.
pub fn compute_outer_shadow_rings(blur_px: f32, peak_alpha: f32) -> Vec<OuterShadowRing> {
    if !blur_px.is_finite() || !peak_alpha.is_finite() || blur_px <= 0.5 || peak_alpha <= 0.001 {
        return Vec::new();
    }

    let peak = peak_alpha.clamp(0.0, 0.95);
    let count = (blur_px.round() as usize).clamp(6, 16);
    let mut rings = Vec::with_capacity(count);

    for k in 1..=count {
        let u_prev = if k == 1 {
            0.0
        } else {
            ((k - 1) as f32 / count as f32).powf(1.45)
        };
        let u_curr = (k as f32 / count as f32).powf(1.45);
        let spread_px = (blur_px * u_curr).max(1.0);

        let target_curr = peak * (1.0 - u_prev).powf(2.4);
        let target_next = if k == count {
            0.0
        } else {
            peak * (1.0 - u_curr).powf(2.4)
        };

        let denom = (1.0 - target_next).max(1e-4);
        let alpha = ((target_curr - target_next) / denom).clamp(0.0, 1.0);
        if alpha > 0.0005 {
            rings.push(OuterShadowRing { spread_px, alpha });
        }
    }

    rings
}

/// Computes asymmetric outer shadow edge extents `(top, side, bottom)` so elevation casts
/// softly downward (layered lift) while leaving the interior bounds completely hollow.
pub fn directional_shadow_extents(spread_px: f32) -> (f32, f32, f32) {
    let top = (spread_px * 0.18).max(0.5);
    let side = (spread_px * 0.52).max(0.75);
    let bottom = (spread_px * 1.15).max(1.0);
    (top, side, bottom)
}

/// Paints a smooth directional outer-only elevation shadow strictly outside `bounds` using GPUI's
/// hollow-border quad fast-path so zero shadow pixels bleed through translucent glass fills.
pub fn paint_outer_glass_shadow(
    window: &mut Window,
    bounds: Bounds<Pixels>,
    radius: Pixels,
    shadow: GlassOuterShadow,
) {
    let w: f32 = bounds.size.width.into();
    let h: f32 = bounds.size.height.into();
    if w <= 0.0 || h <= 0.0 {
        return;
    }

    let rings = compute_outer_shadow_rings(shadow.blur.into(), shadow.color.a);
    if rings.is_empty() {
        return;
    }

    let base_radius = f32::from(radius).clamp(0.0, w.min(h) * 0.5);
    for ring in rings.into_iter().rev() {
        let (top_px, side_px, bottom_px) = directional_shadow_extents(ring.spread_px);
        let ring_color = Rgba {
            a: ring.alpha,
            ..shadow.color
        };
        let outer_bounds = Bounds {
            origin: point(
                bounds.origin.x - px(side_px),
                bounds.origin.y - px(top_px),
            ),
            size: size(
                bounds.size.width + px(side_px * 2.0),
                bounds.size.height + px(top_px + bottom_px),
            ),
        };
        let top_r = px(base_radius + top_px.max(side_px));
        let bottom_r = px(base_radius + bottom_px.max(side_px));
        window.paint_quad(quad(
            outer_bounds,
            Corners {
                top_left: top_r,
                top_right: top_r,
                bottom_right: bottom_r,
                bottom_left: bottom_r,
            },
            transparent_black(),
            Edges {
                top: px(top_px),
                right: px(side_px),
                bottom: px(bottom_px),
                left: px(side_px),
            },
            ring_color,
            BorderStyle::Solid,
        ));
    }
}

/// Wraps any element so a translucent-safe [`GlassOuterShadow`] is painted strictly *behind* and
/// *outside* the element's bounds (never clipped by the child's own `overflow_hidden` mask).
pub(crate) struct OuterShadowFrame {
    child: AnyElement,
    radius: Pixels,
    shadow: GlassOuterShadow,
}

impl OuterShadowFrame {
    pub(crate) fn new(child: AnyElement, radius: Pixels, shadow: GlassOuterShadow) -> Self {
        Self {
            child,
            radius,
            shadow,
        }
    }
}

impl Element for OuterShadowFrame {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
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
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        paint_outer_glass_shadow(window, bounds, self.radius, self.shadow);
        self.child.paint(window, cx);
    }
}

/// Resolved optical parameters for painting a glass surface at a specific tier and spring lift.
#[derive(Debug, Clone, PartialEq)]
pub struct GlassSurfaceStyle {
    pub fill_top: Rgba,
    pub fill_bottom: Rgba,
    pub border: Rgba,
    pub radius: Pixels,
    /// Inset specular edge highlights (always `inset == true`; never darken interior fills).
    pub inset_shadows: Vec<BoxShadow>,
    /// Outer-only elevation halo painted strictly outside the element's border box.
    pub outer_shadow: Option<GlassOuterShadow>,
}

impl GlassSurfaceStyle {
    /// Builds a top-to-bottom vertical GPUI linear gradient fill from `fill_top` to `fill_bottom`.
    pub fn background(&self) -> gpui::Background {
        linear_gradient(
            180.0,
            linear_color_stop(self.fill_top, 0.0),
            linear_color_stop(self.fill_bottom, 1.0),
        )
    }
}

/// Resolves dark obsidian glass or light frosted ice tokens for the given polarity.
pub const fn resolve_glass_tokens(is_dark: bool) -> GlassTokens {
    if is_dark {
        GlassTokens {
            window_tint: rgba_hex(0x131724, 0.58),
            subtle_top: rgba_hex(0xffffff, 0.085),
            subtle_bottom: rgba_hex(0xe8f0ff, 0.06),
            floating_top: rgba_hex(0xffffff, 0.105),
            floating_bottom: rgba_hex(0xe2ecff, 0.075),
            elevated_top: rgba_hex(0xffffff, 0.135),
            elevated_bottom: rgba_hex(0xdce8ff, 0.095),
            border_rim: rgba_hex(0xffffff, 0.09),
            border_rim_strong: rgba_hex(0xffffff, 0.16),
            specular_top: rgba_hex(0xffffff, 0.12),
            specular_inner: rgba_hex(0xffffff, 0.025),
            shadow_contact: rgba_u8(0, 0, 0, 0.16),
            shadow_ambient: rgba_u8(0, 0, 0, 0.22),
            ambient_glow_primary: rgba_hex(0x4c8dff, 0.16),
            ambient_glow_secondary: rgba_hex(0x9b6bff, 0.12),
        }
    } else {
        GlassTokens {
            window_tint: rgba_hex(0xf2f6fc, 0.64),
            subtle_top: rgba_hex(0xffffff, 0.54),
            subtle_bottom: rgba_hex(0xf0f5fc, 0.42),
            floating_top: rgba_hex(0xffffff, 0.70),
            floating_bottom: rgba_hex(0xf4f8ff, 0.56),
            elevated_top: rgba_hex(0xffffff, 0.84),
            elevated_bottom: rgba_hex(0xf0f5ff, 0.70),
            border_rim: rgba_hex(0x0f172a, 0.08),
            border_rim_strong: rgba_hex(0x0f172a, 0.15),
            specular_top: rgba_hex(0xffffff, 0.65),
            specular_inner: rgba_hex(0xffffff, 0.24),
            shadow_contact: rgba_hex(0x0f172a, 0.05),
            shadow_ambient: rgba_hex(0x0f172a, 0.09),
            ambient_glow_primary: rgba_hex(0x4f8cff, 0.12),
            ambient_glow_secondary: rgba_hex(0x38bdf8, 0.10),
        }
    }
}

fn scale_alpha(color: Rgba, factor: f32) -> Rgba {
    Rgba {
        a: (color.a * factor).clamp(0.0, 1.0),
        ..color
    }
}

fn boost_alpha(color: Rgba, delta: f32) -> Rgba {
    Rgba {
        a: (color.a + delta).clamp(0.0, 1.0),
        ..color
    }
}

fn blend_tint(base: Rgba, tint: Rgba, weight: f32) -> Rgba {
    let w = weight.clamp(0.0, 1.0);
    Rgba {
        r: lerp(base.r, tint.r, w).clamp(0.0, 1.0),
        g: lerp(base.g, tint.g, w).clamp(0.0, 1.0),
        b: lerp(base.b, tint.b, w).clamp(0.0, 1.0),
        a: (base.a + tint.a * w * 0.45).clamp(0.0, 1.0),
    }
}

/// Computes the window-level backdrop tint adjusted by `theme.glass_config.tint` and `mode`.
///
/// At `tint == 0.0`, both translucent modes resolve to `alpha == 0.0` so the native OS
/// backdrop (Live Acrylic or Wallpaper MicaAlt) shines through completely unobstructed.
/// `Wallpaper` keeps a lighter ceiling than `Live` because Windows MicaAlt already composites
/// a frosted desktop wallpaper layer beneath the window.
pub fn resolve_glass_window_tint(theme: &OrbitTheme, mode: GlassBackgroundMode) -> Rgba {
    let cfg = theme.glass_config.sanitized();
    let base = theme.glass.window_tint;

    let alpha = match mode {
        GlassBackgroundMode::Solid => 1.0,
        GlassBackgroundMode::Wallpaper => {
            let max_alpha = if theme.is_dark { 0.68 } else { 0.72 };
            lerp(0.0, max_alpha, cfg.tint)
        }
        GlassBackgroundMode::Live => {
            let max_alpha = if theme.is_dark { 0.78 } else { 0.82 };
            lerp(0.0, max_alpha, cfg.tint)
        }
    };

    // Gently infuse the active accent colour as tint rises so the Tint slider visibly colours glass.
    let accent_mix = if theme.is_dark { 0.18 } else { 0.12 } * cfg.tint;
    Rgba {
        r: lerp(base.r, theme.accent.accent.r, accent_mix).clamp(0.0, 1.0),
        g: lerp(base.g, theme.accent.accent.g, accent_mix).clamp(0.0, 1.0),
        b: lerp(base.b, theme.accent.accent.b, accent_mix).clamp(0.0, 1.0),
        a: alpha,
    }
}

/// Resolves a tint- and polarity-aware modal backdrop scrim color for `Dialog`, `AlertDialog`,
/// and `Sheet` overlays so modal foreground surfaces stay legible even at 0% glass tint over
/// vivid wallpapers or dense bright content.
pub fn resolve_overlay_scrim(theme: &OrbitTheme) -> Rgba {
    let cfg = theme.glass_config.sanitized();
    let base = theme.surface.bg_mask;
    let (boost, min_a, max_a) = if theme.is_dark {
        (0.08, 0.35, 0.72)
    } else {
        (0.06, 0.25, 0.52)
    };
    Rgba {
        a: (base.a + boost * (1.0 - cfg.tint)).clamp(min_a, max_a),
        ..base
    }
}

/// Resolves gradient stops, rim border, corner radius, and multi-layer shadows for a glass surface,
/// honoring [`OrbitTheme::glass_config`] (`tint`, `shadows`, `round_corners`, `border`).
pub fn resolve_glass_surface_style(
    tier: GlassTier,
    lift: f32,
    accent_tint: Option<Rgba>,
    theme: &OrbitTheme,
) -> GlassSurfaceStyle {
    let g = &theme.glass;
    let cfg = theme.glass_config.sanitized();
    let lift = if lift.is_finite() {
        lift.clamp(0.0, 1.5)
    } else {
        0.0
    };
    let lift_clamped = lift.clamp(0.0, 1.0);

    // Map tint (0..=1) to a gentle surface density scale so cards remain uniform and legible at all tint levels.
    let tint_scale = lerp(0.72, 1.65, cfg.tint);
    // Map round_corners (0..=1, default 0.50) to a radius scale (0x .. 1.85x).
    let radius_scale = lerp(0.0, 1.85, cfg.round_corners);

    let (
        mut fill_top,
        mut fill_bottom,
        mut border,
        base_radius,
        base_blur,
        tier_shadow_scale,
    ) = match tier {
        GlassTier::Subtle => (
            scale_alpha(g.subtle_top, tint_scale),
            scale_alpha(g.subtle_bottom, tint_scale),
            g.border_rim,
            px(13.0 * radius_scale),
            10.0_f32,
            0.55_f32,
        ),
        GlassTier::Floating => (
            scale_alpha(g.floating_top, tint_scale),
            scale_alpha(g.floating_bottom, tint_scale),
            g.border_rim,
            px(15.0 * radius_scale),
            18.0_f32,
            0.90_f32,
        ),
        GlassTier::Elevated => {
            let base = theme.surface.bg_overlay;
            // GPUI composites within one OS window without per-element CSS backdrop-filter blur.
            // Floating overlays (menus, popovers, selects, dialogs, sheets) therefore use high-
            // density smoked frosted glass so sharp sibling text underneath never clashes, while a
            // gentle vertical cool sheen preserves translucent glass depth rather than flat solid.
            let min_alpha = if theme.is_dark { 0.93 } else { 0.95 };
            let base_alpha = if base.a < 1.0 {
                base.a.clamp(min_alpha, 0.985)
            } else {
                lerp(min_alpha + 0.015, 1.0, cfg.tint)
            };
            let glass_spread = 0.015 * (1.0 - cfg.tint);
            let (fill_top, fill_bottom) = if theme.is_dark {
                let sheen_target = rgba_hex(0xdce8ff, 1.0);
                let sheen_weight = 0.11 * (1.0 - 0.5 * cfg.tint);
                let top = Rgba {
                    r: lerp(base.r, sheen_target.r, sheen_weight).clamp(0.0, 1.0),
                    g: lerp(base.g, sheen_target.g, sheen_weight).clamp(0.0, 1.0),
                    b: lerp(base.b, sheen_target.b, sheen_weight).clamp(0.0, 1.0),
                    a: (base_alpha - glass_spread).clamp(min_alpha, 1.0),
                };
                let bottom = Rgba {
                    r: base.r,
                    g: base.g,
                    b: base.b,
                    a: (base_alpha + glass_spread).min(1.0),
                };
                (top, bottom)
            } else {
                let top_target = rgba_hex(0xffffff, 1.0);
                let bottom_target = rgba_hex(0xe8f0ff, 1.0);
                let cool_weight = 0.12 * (1.0 - cfg.tint);
                let top = Rgba {
                    r: lerp(base.r, top_target.r, 0.40).clamp(0.0, 1.0),
                    g: lerp(base.g, top_target.g, 0.40).clamp(0.0, 1.0),
                    b: lerp(base.b, top_target.b, 0.40).clamp(0.0, 1.0),
                    a: (base_alpha + glass_spread).min(1.0),
                };
                let bottom = Rgba {
                    r: lerp(base.r, bottom_target.r, cool_weight).clamp(0.0, 1.0),
                    g: lerp(base.g, bottom_target.g, cool_weight).clamp(0.0, 1.0),
                    b: lerp(base.b, bottom_target.b, cool_weight).clamp(0.0, 1.0),
                    a: (base_alpha - glass_spread).clamp(min_alpha, 1.0),
                };
                (top, bottom)
            };
            (
                fill_top,
                fill_bottom,
                g.border_rim_strong,
                px(18.0 * radius_scale),
                20.0_f32,
                1.05_f32,
            )
        }
        GlassTier::Pill => (
            scale_alpha(g.elevated_top, tint_scale),
            scale_alpha(g.floating_bottom, tint_scale),
            g.border_rim_strong,
            if cfg.round_corners < 0.08 {
                px(4.0)
            } else {
                theme.radius.pill
            },
            20.0_f32,
            0.95_f32,
        ),
    };

    if lift_clamped > 0.0 {
        let alpha_boost = if theme.is_dark { 0.055 } else { 0.09 };
        fill_top = boost_alpha(fill_top, alpha_boost * lift_clamped);
        fill_bottom = boost_alpha(fill_bottom, alpha_boost * 0.5 * lift_clamped);
        border = boost_alpha(border, 0.12 * lift_clamped);
    }

    if let Some(tint) = accent_tint {
        let tint_weight = if theme.is_dark { 0.28 } else { 0.16 };
        fill_top = blend_tint(fill_top, tint, tint_weight);
        fill_bottom = blend_tint(fill_bottom, tint, tint_weight * 0.7);
        border = blend_tint(border, tint, 0.45);
    }

    border = match cfg.border {
        GlassBorderStyle::Off if tier == GlassTier::Elevated => {
            scale_alpha(border, if theme.is_dark { 0.65 } else { 0.55 })
        }
        GlassBorderStyle::Off => Rgba { a: 0.0, ..border },
        GlassBorderStyle::Normal => border,
        GlassBorderStyle::Clearer => scale_alpha(border, 2.15),
    };

    let specular_scale = match cfg.border {
        GlassBorderStyle::Off if tier == GlassTier::Elevated => 0.45,
        GlassBorderStyle::Off => 0.0,
        GlassBorderStyle::Normal => 1.0,
        GlassBorderStyle::Clearer => 1.45,
    };

    let mut inset_shadows = Vec::with_capacity(1);
    if specular_scale > 0.0 {
        let elevated_bevel = if tier == GlassTier::Elevated {
            1.0 - 0.6 * cfg.tint
        } else {
            0.0
        };
        let specular_top: Hsla = scale_alpha(
            boost_alpha(
                g.specular_top,
                0.06 * lift_clamped + 0.06 * elevated_bevel,
            ),
            specular_scale,
        )
        .into();
        inset_shadows.push(
            BoxShadow::new(px(0.0), px(1.0), specular_top)
                .blur_radius(px(0.5))
                .inset(),
        );
    }

    // Layered directional outer shadow (0.0 -> None; 0.50 -> airy floating lift; 1.0 -> deep lift).
    let outer_shadow = if cfg.shadows <= 0.001 {
        None
    } else {
        let intensity = lerp(0.16, 1.35, cfg.shadows);
        let lift_alpha = if theme.is_dark { 0.05 } else { 0.03 } * lift_clamped;
        let peak_alpha =
            (g.shadow_ambient.a * tier_shadow_scale * intensity + lift_alpha).clamp(0.0, 0.42);
        let blur = px((base_blur + 5.0 * lift) * lerp(0.45, 1.45, cfg.shadows));
        Some(GlassOuterShadow {
            color: Rgba {
                a: peak_alpha,
                ..g.shadow_ambient
            },
            blur,
        })
    };

    GlassSurfaceStyle {
        fill_top,
        fill_bottom,
        border,
        radius: base_radius,
        inset_shadows,
        outer_shadow,
    }
}

#[cfg(test)]
#[path = "../tests/glass.rs"]
mod tests;
