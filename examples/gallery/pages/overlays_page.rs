use std::rc::Rc;

use gpui::{AnyElement, FontWeight, SharedString, div, prelude::*, px};
use orbit_ui::{
    Badge, BadgeSize, Button, ButtonSize, ButtonVariant, DropdownMenu, GlassSurface, GlassTier,
    MenuItem, Popover, Select, StatusDot, StatusTone, apply_text_step,
};

use crate::pages::PageContext;
use crate::snippets::render_usage_section;

pub fn render_overlays(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let on_open_dialog = Rc::clone(&pctx.callbacks.on_open_dialog);
    let on_open_alert = Rc::clone(&pctx.callbacks.on_open_alert_dialog);
    let on_open_settings = Rc::clone(&pctx.callbacks.on_open_settings_modal);

    let hero = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.md)
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(theme.spacing.sm)
                .child(
                    Button::new("gallery-open-dialog", "Open Dialog")
                        .variant(ButtonVariant::Primary)
                        .on_click(move |_, window, cx| on_open_dialog(window, cx)),
                )
                .child(
                    Button::new("gallery-open-alert-dialog", "Open AlertDialog")
                        .variant(ButtonVariant::Secondary)
                        .on_click(move |_, window, cx| on_open_alert(window, cx)),
                )
                .child(
                    div()
                        .debug_selector(|| "gallery-open-settings-modal".to_string())
                        .child(
                            Button::new("gallery-open-settings-modal", "Open Settings Modal")
                                .variant(ButtonVariant::Secondary)
                                .on_click(move |_, window, cx| on_open_settings(window, cx)),
                        ),
                ),
        )
        .child(render_dense_backdrop_preview(theme))
        .into_any_element();

    let floating_preview = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.md)
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(theme.spacing.sm)
                .child(
                    Popover::new("gallery-overlays-popover")
                        .trigger(
                            Button::new("gallery-overlays-popover-trigger", "Popover ▾")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm),
                        )
                        .content(|_state, _window, cx| {
                            let t = orbit_ui::OrbitTheme::get(cx);
                            div()
                                .w(px(240.0))
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    apply_text_step(div(), t.typography.size_sm)
                                        .font(t.typography.ui_font(FontWeight::SEMIBOLD))
                                        .text_color(t.text.primary)
                                        .child("Elevated Frosted Popover"),
                                )
                                .child(
                                    apply_text_step(div(), t.typography.size_xs)
                                        .text_color(t.text.secondary)
                                        .child("High-density frosted glass with subtle optical rim stays crisp over dense content at 0%–100% tint."),
                                )
                                .into_any_element()
                        }),
                )
                .child(
                    div()
                        .w(px(200.0))
                        .child(Select::new(&pctx.demos.overlay_select)),
                )
                .child(DropdownMenu::new(
                    "gallery-overlays-menu",
                    Button::new("gallery-overlays-menu-trigger", "Actions Menu ▾")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm),
                    |menu, _window, _cx| {
                        menu.item(MenuItem::new("Restart Deployment"))
                            .item(MenuItem::new("Scale Replicas…"))
                            .separator()
                            .item(MenuItem::new("Delete Resource").danger(true))
                    },
                )),
        )
        .child(render_dense_backdrop_preview(theme))
        .into_any_element();

    let on_open_settings_2 = Rc::clone(&pctx.callbacks.on_open_settings_modal);
    let settings_modal_preview = div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(theme.spacing.md)
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    apply_text_step(div(), theme.typography.size_sm)
                        .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                        .text_color(theme.text.primary)
                        .child("Closable Modal Settings Header Alignment"),
                )
                .child(
                    apply_text_step(div(), theme.typography.size_xs)
                        .text_color(theme.text.secondary)
                        .child("SettingsLayout::in_closable_dialog(true) reserves 52px on the right so Reset and Dialog's × button share the exact 30px vertical centerline."),
                ),
        )
        .child(
            Button::new("gallery-open-settings-modal-2", "Launch Settings Modal")
                .variant(ButtonVariant::Primary)
                .size(ButtonSize::Sm)
                .on_click(move |_, window, cx| on_open_settings_2(window, cx)),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "overlays-hero",
            "window.open_dialog(cx, |dialog, _window, _cx| {\n    dialog\n        .centered()\n        .width(px(820.0))\n        .p_0()\n        .child(SettingsLayout::new(\"settings\").in_closable_dialog(true).pages(pages))\n});",
            hero,
        ),
        render_usage_section(
            "overlays-import",
            "use orbit_ui::{\n    Dialog, OverlayRoot, OverlayWindowExt, Popover, Select, SettingsLayout,\n    resolve_overlay_scrim,\n};",
            "overlays-basic",
            "window.open_dialog(cx, |dialog, _window, _cx| {\n    dialog.centered().width(px(820.0)).p_0().child(\n        SettingsLayout::new(\"settings\").in_closable_dialog(true).pages(pages),\n    )\n});",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Floating Overlays",
            Some("Popover, Select, and DropdownMenu rendered over dense sibling content to verify frosted legibility across Dark/Light and 0%–100% tint."),
            "overlays-floating",
            "Popover::new(\"info\").trigger(trigger).content(|_w, _cx| content)\nSelect::new(\"env\", &select_state)\nDropdownMenu::new(\"actions\").trigger(btn).menu(|m, _w, _cx| m.item(MenuItem::new(\"Restart\")))",
            floating_preview,
        ),
        pctx.example_section(
            "SettingsLayout Inside Closable Dialog",
            Some("Pre-modified toggle displays the Reset button aligned cleanly to the left of Dialog's × close button with zero overlap."),
            "overlays-settings-modal",
            "SettingsLayout::new(\"modal-settings\")\n    .in_closable_dialog(true)\n    .pages([general_page])",
            settings_modal_preview,
        ),
    ]
}

fn render_dense_backdrop_preview(theme: &orbit_ui::OrbitTheme) -> AnyElement {
    let rows = [
        ("pod-api-7f9b4c8d", "Running", StatusTone::Success, "12m", "42m / 128Mi"),
        ("pod-worker-2a1e9", "Pending", StatusTone::Warning, "3m", "18m / 64Mi"),
        ("pod-db-primary-0", "Running", StatusTone::Success, "4d", "210m / 1.2Gi"),
    ];

    let mut list = GlassSurface::with_tier(GlassTier::Subtle)
        .w_full()
        .p(px(12.0))
        .flex()
        .flex_col()
        .gap(px(8.0));

    for (name, status, tone, age, usage) in rows {
        list = list.child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(StatusDot::new(tone))
                        .child(
                            apply_text_step(div(), theme.typography.size_xs)
                                .font(theme.typography.mono_font(FontWeight::MEDIUM))
                                .text_color(theme.text.primary)
                                .child(SharedString::from(name)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(Badge::new(status).size(BadgeSize::Sm))
                        .child(
                            apply_text_step(div(), theme.typography.size_xs)
                                .text_color(theme.text.muted)
                                .child(SharedString::from(age)),
                        )
                        .child(
                            apply_text_step(div(), theme.typography.size_xs)
                                .font(theme.typography.mono_font(FontWeight::NORMAL))
                                .text_color(theme.text.secondary)
                                .child(SharedString::from(usage)),
                        ),
                ),
        );
    }

    list.into_any_element()
}
