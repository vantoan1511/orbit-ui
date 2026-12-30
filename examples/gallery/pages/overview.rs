use std::rc::Rc;

use gpui::{AnyElement, FontWeight, div, prelude::*, px};
use orbit_ui::{Badge, BadgeVariant, GlassSurface, GlassTier, StatusDot, StatusTone, apply_text_step, rgba_hex};

use crate::catalog::{CATALOG, CatalogEntry, CatalogGroup, PageId};
use crate::pages::PageContext;
use crate::snippets::render_section_heading;

pub fn render(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let foundations: Vec<&'static CatalogEntry> = CATALOG
        .iter()
        .filter(|entry| entry.group == CatalogGroup::Foundations)
        .collect();
    let components: Vec<&'static CatalogEntry> = CATALOG
        .iter()
        .filter(|entry| entry.group == CatalogGroup::Components)
        .collect();

    vec![
        render_group_section(
            format!("Foundations ({})", foundations.len()),
            &foundations,
            pctx,
        ),
        render_group_section(
            format!("Components ({})", components.len()),
            &components,
            pctx,
        ),
    ]
}

fn render_group_section(
    heading: String,
    entries: &[&'static CatalogEntry],
    pctx: &PageContext<'_>,
) -> AnyElement {
    let theme = pctx.theme;
    let mut grid = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(theme.spacing.md);

    for entry in entries {
        let page_id = entry.id;
        let slug = page_id.slug();
        let debug_id = format!("gallery-overview-card-{slug}");
        let on_select = Rc::clone(&pctx.callbacks.on_select_page);
        let hover_bg = if theme.is_dark {
            rgba_hex(0xffffff, 0.07)
        } else {
            rgba_hex(0x0f172a, 0.05)
        };

        grid = grid.child(
            GlassSurface::with_tier(GlassTier::Floating)
                .w(px(236.0))
                .overflow_hidden()
                .child(
                    div()
                        .id(format!("overview-card-{slug}"))
                        .debug_selector(move || debug_id.clone())
                        .w_full()
                        .p(theme.spacing.lg)
                        .cursor_pointer()
                        .flex()
                        .flex_col()
                        .gap(theme.spacing.sm)
                        .hover(move |s| s.bg(hover_bg))
                        .on_click(move |_event, window, cx| {
                            on_select(page_id, window, cx);
                        })
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    apply_text_step(
                                        div()
                                            .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                                            .text_color(theme.text.primary),
                                        theme.typography.size_base,
                                    )
                                    .child(entry.title),
                                )
                                .child(render_mini_accent(page_id, theme)),
                        )
                        .child(
                            apply_text_step(
                                div()
                                    .font(theme.typography.ui_font(FontWeight::NORMAL))
                                    .text_color(theme.text.secondary),
                                theme.typography.size_xs,
                            )
                            .child(entry.description),
                        )
                        .child(
                            div().pt(theme.spacing.xs).child(
                                Badge::new(entry.category_label)
                                    .tone(StatusTone::Neutral)
                                    .variant(BadgeVariant::Inline),
                            ),
                        ),
                ),
        );
    }

    div()
        .w_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(theme.spacing.md)
        .child(render_section_heading(heading, theme))
        .child(grid)
        .into_any_element()
}

fn render_mini_accent(page: PageId, theme: &orbit_ui::OrbitTheme) -> AnyElement {
    match page {
        PageId::Colors => div()
            .flex()
            .flex_row()
            .gap(px(3.0))
            .child(
                div()
                    .w(px(8.0))
                    .h(px(8.0))
                    .rounded(px(2.0))
                    .bg(theme.accent.accent),
            )
            .child(
                div()
                    .w(px(8.0))
                    .h(px(8.0))
                    .rounded(px(2.0))
                    .bg(theme.semantic.success.solid),
            )
            .child(
                div()
                    .w(px(8.0))
                    .h(px(8.0))
                    .rounded(px(2.0))
                    .bg(theme.semantic.warning.solid),
            )
            .into_any_element(),
        PageId::StatusDot => StatusDot::new(StatusTone::Success)
            .size(px(8.0))
            .pulse_ring(true)
            .into_any_element(),
        PageId::Badge => Badge::new("NEW")
            .tone(StatusTone::Info)
            .variant(BadgeVariant::Soft)
            .into_any_element(),
        _ => StatusDot::new(StatusTone::Info)
            .size(px(6.0))
            .into_any_element(),
    }
}
