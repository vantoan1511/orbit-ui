use std::rc::Rc;

use gpui::{AnyElement, FontWeight, Pixels, Rgba, div, prelude::*, px};
use orbit_ui::{OrbitTheme, SemanticShade, TypographyScaleStep, apply_text_step};

use crate::pages::PageContext;
use crate::snippets::render_usage_section;

pub fn render_colors(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;

    let hero = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(theme.spacing.sm)
        .child(swatch("bg_app", theme.surface.bg_app, theme))
        .child(swatch("bg_panel", theme.surface.bg_panel, theme))
        .child(swatch("bg_card", theme.surface.bg_card, theme))
        .child(swatch("accent", theme.accent.accent, theme))
        .child(swatch("success", theme.semantic.success.solid, theme))
        .child(swatch("warning", theme.semantic.warning.solid, theme))
        .child(swatch("danger", theme.semantic.danger.solid, theme))
        .into_any_element();

    let surfaces = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(theme.spacing.sm)
        .child(swatch("bg_app", theme.surface.bg_app, theme))
        .child(swatch("bg_panel", theme.surface.bg_panel, theme))
        .child(swatch("bg_sidebar", theme.surface.bg_sidebar, theme))
        .child(swatch("bg_card", theme.surface.bg_card, theme))
        .child(swatch("bg_elevated", theme.surface.bg_elevated, theme))
        .child(swatch("bg_hover", theme.surface.bg_hover, theme))
        .child(swatch("bg_active", theme.surface.bg_active, theme))
        .child(swatch("bg_input", theme.surface.bg_input, theme))
        .child(swatch("bg_overlay", theme.surface.bg_overlay, theme))
        .into_any_element();

    let accents = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(theme.spacing.sm)
        .child(swatch("accent", theme.accent.accent, theme))
        .child(swatch("accent.hover", theme.accent.hover, theme))
        .child(swatch("accent.active", theme.accent.active, theme))
        .child(swatch("accent.soft", theme.accent.soft, theme))
        .child(swatch("accent.selection", theme.accent.selection, theme))
        .into_any_element();

    let semantics = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(theme.spacing.sm)
        .child(semantic_pill("Neutral", theme.semantic.neutral, theme))
        .child(semantic_pill("Success", theme.semantic.success, theme))
        .child(semantic_pill("Warning", theme.semantic.warning, theme))
        .child(semantic_pill("Danger", theme.semantic.danger, theme))
        .child(semantic_pill("Info", theme.semantic.info, theme))
        .into_any_element();

    vec![
        pctx.showcase_card(
            "colors-hero",
            "let theme = OrbitTheme::get(cx);\ndiv().bg(theme.surface.bg_card).border_color(theme.border.card)",
            hero,
        ),
        render_usage_section(
            "colors-import",
            "use orbit_ui::{OrbitTheme, ThemeMode};",
            "colors-basic",
            "let theme = OrbitTheme::get(cx);\nlet next = theme.toggle_polarity();\norbit_ui::set_theme(next, cx);",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Neutral Surfaces",
            Some("60-30-10 layered surfaces ensure crisp depth without heavy drop shadows."),
            "colors-surfaces",
            "theme.style_card(div())\n    .bg(theme.surface.bg_card)\n    .border_color(theme.border.card)",
            surfaces,
        ),
        pctx.example_section(
            "Accent Tokens",
            Some("Reserved for primary actions, active navigation, and focused inputs."),
            "colors-accents",
            "div()\n    .bg(theme.accent.soft)\n    .border_l_2()\n    .border_color(theme.accent.accent)",
            accents,
        ),
        pctx.example_section(
            "Semantic Palette",
            Some("Each semantic role ships solid, soft-fill, and hairline-border shades."),
            "colors-semantics",
            "let shade = theme.semantic.success;\ndiv().bg(shade.soft).border_1().border_color(shade.border)",
            semantics,
        ),
    ]
}

pub fn render_spacing(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;

    let hero = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.xs)
        .child(spacing_ruler("xs  4px", theme.spacing.xs, theme))
        .child(spacing_ruler("sm  8px", theme.spacing.sm, theme))
        .child(spacing_ruler("md 12px", theme.spacing.md, theme))
        .child(spacing_ruler("lg 16px", theme.spacing.lg, theme))
        .into_any_element();

    let scale = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.sm)
        .child(spacing_ruler("xs  4px", theme.spacing.xs, theme))
        .child(spacing_ruler("sm  8px", theme.spacing.sm, theme))
        .child(spacing_ruler("md 12px", theme.spacing.md, theme))
        .child(spacing_ruler("lg 16px", theme.spacing.lg, theme))
        .child(spacing_ruler("xl 24px", theme.spacing.xl, theme))
        .child(spacing_ruler("xxl 32px", theme.spacing.xxl, theme))
        .into_any_element();

    let radii = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(theme.spacing.md)
        .child(radius_box("none (0px)", theme.radius.none, theme))
        .child(radius_box("control (6px)", theme.radius.control, theme))
        .child(radius_box("card (8px)", theme.radius.card, theme))
        .child(radius_box("pill (9999px)", theme.radius.pill, theme))
        .into_any_element();

    let borders = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(theme.spacing.md)
        .child(border_box(
            "hairline (1px)",
            theme.border_width.hairline,
            theme.border.default,
            theme,
        ))
        .child(border_box(
            "focus (2px)",
            theme.border_width.focus,
            theme.accent.accent,
            theme,
        ))
        .into_any_element();

    vec![
        pctx.showcase_card(
            "spacing-hero",
            "div().p(theme.spacing.lg).gap(theme.spacing.md).rounded(theme.radius.card)",
            hero,
        ),
        render_usage_section(
            "spacing-import",
            "use orbit_ui::{SpacingTokens, RadiusTokens, BorderWidthTokens};",
            "spacing-basic",
            "theme.style_card(div())\n    .p(theme.spacing.lg)\n    .gap(theme.spacing.sm)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "4pt / 8pt Spacing Scale",
            Some("Consistent rhythmic spacing across chrome, cards, and dense tables."),
            "spacing-scale",
            "div().gap(theme.spacing.sm).px(theme.spacing.md).py(theme.spacing.xs)",
            scale,
        ),
        pctx.example_section(
            "Corner Radii",
            Some("Controls use 6px, cards and overlays use 8px, and dots use full pill radii."),
            "spacing-radii",
            "div().rounded(theme.radius.control)",
            radii,
        ),
        pctx.example_section(
            "Border Widths",
            Some("1px structural hairlines keep layouts sharp; 2px focus rings highlight active states."),
            "spacing-borders",
            "div().border(theme.border_width.focus).border_color(theme.accent.accent)",
            borders,
        ),
    ]
}

pub fn render_typography(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;

    let hero = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.sm)
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.ui_font(FontWeight::BOLD))
                    .text_color(theme.text.primary),
                theme.typography.size_xl,
            )
            .child("Orbit Kubernetes Cluster Telemetry"),
        )
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.tabular_ui_font(FontWeight::MEDIUM))
                    .text_color(theme.text.secondary),
                theme.typography.size_sm,
            )
            .child("1,248 pods  •  99.94% ready  •  00:42:18 uptime"),
        )
        .into_any_element();

    let scale = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.xs)
        .child(type_step_row("xl", theme.typography.size_xl, theme))
        .child(type_step_row("lg", theme.typography.size_lg, theme))
        .child(type_step_row("base", theme.typography.size_base, theme))
        .child(type_step_row("sm", theme.typography.size_sm, theme))
        .child(type_step_row("xs", theme.typography.size_xs, theme))
        .child(type_step_row("2xs", theme.typography.size_2xs, theme))
        .child(type_step_row("3xs", theme.typography.size_3xs, theme))
        .into_any_element();

    let families = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.sm)
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.ui_font(FontWeight::MEDIUM))
                    .text_color(theme.text.primary),
                theme.typography.size_sm,
            )
            .child(format!("UI Family: {}", theme.typography.ui_family)),
        )
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(theme.text.secondary),
                theme.typography.size_xs,
            )
            .child(format!("Mono Family: {}", theme.typography.mono_family)),
        )
        .into_any_element();

    let tnum = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.xs)
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.tabular_ui_font(FontWeight::MEDIUM))
                    .text_color(theme.text.primary),
                theme.typography.size_sm,
            )
            .child("Tabular UI:   1,248 pods | 99.94% ready | 00:42:18"),
        )
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(theme.text.secondary),
                theme.typography.size_xs,
            )
            .child("Tabular Mono: 1,248 pods | 99.94% ready | 00:42:18"),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "typo-hero",
            "apply_text_step(div().font(theme.typography.ui_font(FontWeight::BOLD)), theme.typography.size_xl)",
            hero,
        ),
        render_usage_section(
            "typo-import",
            "use orbit_ui::{TypographyScaleStep, apply_text_step, tabular_features};",
            "typo-basic",
            "apply_text_step(\n    div().font(theme.typography.tabular_ui_font(FontWeight::MEDIUM)),\n    theme.typography.size_sm,\n)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Type Scale",
            Some("Paired font-size and line-height steps prevent vertical clipping and jitter."),
            "typo-scale",
            "apply_text_step(div(), theme.typography.size_base).child(\"Heading\")",
            scale,
        ),
        pctx.example_section(
            "Font Families & Weights",
            Some("Bundled Inter Variable for UI labels paired with Geist Mono for code and metrics."),
            "typo-families",
            "div().font(theme.typography.mono_font(FontWeight::NORMAL))",
            families,
        ),
        pctx.example_section(
            "Tabular Numerals (tnum)",
            Some("Fixed-width digits keep KPI counters, timers, and table columns aligned."),
            "typo-tnum",
            "div().font(theme.typography.tabular_ui_font(FontWeight::MEDIUM))",
            tnum,
        ),
    ]
}

fn swatch(label: &'static str, color: Rgba, theme: &OrbitTheme) -> AnyElement {
    theme
        .style_control(div())
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.spacing.sm)
        .px(theme.spacing.md)
        .py(theme.spacing.sm)
        .child(
            div()
                .w(px(20.0))
                .h(px(20.0))
                .rounded(theme.radius.control)
                .bg(color)
                .border_1()
                .border_color(theme.border.strong),
        )
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.mono_font(FontWeight::MEDIUM))
                    .text_color(theme.text.primary),
                theme.typography.size_xs,
            )
            .child(label),
        )
        .into_any_element()
}

fn semantic_pill(label: &'static str, shade: SemanticShade, theme: &OrbitTheme) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.spacing.sm)
        .px(theme.spacing.md)
        .py(theme.spacing.xs)
        .rounded(theme.radius.pill)
        .bg(shade.soft)
        .border_1()
        .border_color(shade.border)
        .child(
            div()
                .w(px(8.0))
                .h(px(8.0))
                .rounded(theme.radius.pill)
                .bg(shade.solid),
        )
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                    .text_color(theme.text.primary),
                theme.typography.size_xs,
            )
            .child(label),
        )
        .into_any_element()
}

fn spacing_ruler(label: &'static str, width: Pixels, theme: &OrbitTheme) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.spacing.md)
        .child(
            apply_text_step(
                div()
                    .w(px(72.0))
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(theme.text.muted),
                theme.typography.size_xs,
            )
            .child(label),
        )
        .child(
            div()
                .w(width)
                .h(px(10.0))
                .rounded(theme.radius.control)
                .bg(theme.accent.accent),
        )
        .into_any_element()
}

fn radius_box(label: &'static str, radius: Pixels, theme: &OrbitTheme) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.spacing.sm)
        .child(
            div()
                .w(px(36.0))
                .h(px(36.0))
                .bg(theme.accent.soft)
                .border_1()
                .border_color(theme.accent.accent)
                .rounded(radius),
        )
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(theme.text.secondary),
                theme.typography.size_xs,
            )
            .child(label),
        )
        .into_any_element()
}

fn border_box(label: &'static str, width: Pixels, color: Rgba, theme: &OrbitTheme) -> AnyElement {
    div()
        .px(theme.spacing.md)
        .py(theme.spacing.sm)
        .bg(theme.surface.bg_elevated)
        .border(width)
        .border_color(color)
        .rounded(theme.radius.control)
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(theme.text.primary),
                theme.typography.size_xs,
            )
            .child(label),
        )
        .into_any_element()
}

fn type_step_row(label: &'static str, step: TypographyScaleStep, theme: &OrbitTheme) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_baseline()
        .gap(theme.spacing.md)
        .child(
            apply_text_step(
                div()
                    .w(px(48.0))
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(theme.text.muted),
                theme.typography.size_xs,
            )
            .child(label),
        )
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.ui_font(FontWeight::MEDIUM))
                    .text_color(theme.text.primary),
                step,
            )
            .child("Orbit Kubernetes Cluster Telemetry"),
        )
        .into_any_element()
}
