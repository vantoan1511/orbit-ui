use std::rc::Rc;

use gpui::{AnyElement, FontWeight, SharedString, div, prelude::*, px};
use orbit_ui::{
    Alert, AlertSize, AlertVariant, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant,
    Checkbox, CheckboxSize, CopyButton, DescriptionItem, DescriptionList, EmptyState, ProgressBar,
    ProgressRing, ProgressSize, Spinner, SpinnerSize, StatusTone, Tooltip, apply_text_step,
};

use crate::pages::PageContext;
use crate::snippets::render_usage_section;

pub fn render_checkbox(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let checked = pctx.demos.checkbox_checked;
    let on_toggle = Rc::clone(&pctx.callbacks.on_checkbox_toggle);

    let hero = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.lg)
        .child(
            Checkbox::new("gallery-cb-hero")
                .checked(checked)
                .label("Ignore DaemonSets during drain")
                .tooltip(Tooltip::new("Skip DaemonSet-managed pods"))
                .on_change(move |next, w, cx| on_toggle(*next, w, cx)),
        )
        .child(
            Badge::new(if checked { "Checked" } else { "Unchecked" })
                .tone(if checked {
                    StatusTone::Success
                } else {
                    StatusTone::Neutral
                }),
        )
        .into_any_element();

    let states = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.lg)
        .child(Checkbox::new("cb-s-off").size(CheckboxSize::Sm).label("Small"))
        .child(Checkbox::new("cb-s-on").checked(true).label("Checked"))
        .child(
            Checkbox::new("cb-s-ind")
                .indeterminate(true)
                .label("Indeterminate"),
        )
        .child(
            Checkbox::new("cb-s-dis")
                .checked(true)
                .disabled(true)
                .label("Disabled"),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "checkbox-hero",
            "Checkbox::new(\"drain\")\n    .checked(checked)\n    .label(\"Ignore DaemonSets\")\n    .on_change(|next, _w, _cx| { /* ... */ })",
            hero,
        ),
        render_usage_section(
            "checkbox-import",
            "use orbit_ui::{Checkbox, CheckboxSize};",
            "checkbox-basic-usage",
            "Checkbox::new(\"select-row\").checked(true).size(CheckboxSize::Sm)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "States & Sizes",
            Some("Supports checked, unchecked, indeterminate, disabled, and Sm/Md densities."),
            "checkbox-states",
            "Checkbox::new(\"ind\").indeterminate(true).label(\"Indeterminate\")",
            states,
        ),
    ]
}

pub fn render_alert(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;

    let hero = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.sm)
        .child(
            Alert::info("al-info", "Connected to prod-us-east (v1.31.2)")
                .title("Cluster Ready"),
        )
        .child(
            Alert::success("al-ok", "Deployment rollout completed across 6 replicas.")
                .size(AlertSize::Sm),
        )
        .child(
            Alert::warning("al-warn", "Metrics Server is unavailable; showing pod requests.")
                .size(AlertSize::Sm),
        )
        .child(
            Alert::danger("al-err", "RBAC policy denied access to cluster secrets.")
                .title("Permission Denied")
                .action(
                    Button::new("al-retry", "Retry")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs),
                ),
        )
        .into_any_element();

    let banner = Alert::new("al-banner", "Safe Mode is active — write operations are paused.")
        .variant(AlertVariant::Warning)
        .size(AlertSize::Sm)
        .banner(true)
        .on_close(|_, _, _| {})
        .into_any_element();

    vec![
        pctx.showcase_card(
            "alert-hero",
            "Alert::warning(\"metrics\", \"Metrics Server unavailable\")\n    .title(\"Telemetry\")",
            hero,
        ),
        render_usage_section(
            "alert-import",
            "use orbit_ui::{Alert, AlertSize, AlertVariant};",
            "alert-basic-usage",
            "Alert::danger(\"err\", \"Connection timed out\").size(AlertSize::Sm)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Workspace Banner",
            Some("Square-cornered full-width banner with optional dismiss control."),
            "alert-banner",
            "Alert::warning(\"safe\", \"Safe Mode active\").banner(true).on_close(|_, _, _| {})",
            banner,
        ),
    ]
}

pub fn render_spinner(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;

    let hero = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.spacing.xl)
        .child(Spinner::new().id("gal-sp-xs").size(SpinnerSize::Xs))
        .child(Spinner::new().id("gal-sp-sm").size(SpinnerSize::Sm))
        .child(Spinner::new().id("gal-sp-md").size(SpinnerSize::Md))
        .child(
            Spinner::new()
                .id("gal-sp-lg")
                .size(SpinnerSize::Lg)
                .color(theme.semantic.success.solid),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "spinner-hero",
            "Spinner::new().size(SpinnerSize::Md)",
            hero,
        ),
        render_usage_section(
            "spinner-import",
            "use orbit_ui::{Spinner, SpinnerSize};",
            "spinner-basic-usage",
            "Spinner::new().id(\"loading\").size(SpinnerSize::Sm)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
    ]
}

pub fn render_progress(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;

    let hero = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.md)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.lg)
                .child(
                    div()
                        .relative()
                        .w(px(56.0))
                        .h(px(56.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            ProgressRing::new("gal-ring-cpu")
                                .diameter(px(56.0))
                                .color(theme.semantic.success.solid)
                                .value(64.0),
                        )
                        .child(
                            apply_text_step(div(), theme.typography.size_xs)
                                .absolute()
                                .font(theme.typography.tabular_ui_font(FontWeight::SEMIBOLD))
                                .text_color(theme.text.primary)
                                .child("64%"),
                        ),
                )
                .child(
                    div()
                        .relative()
                        .w(px(56.0))
                        .h(px(56.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            ProgressRing::new("gal-ring-mem")
                                .diameter(px(56.0))
                                .color(theme.semantic.warning.solid)
                                .value(82.0),
                        )
                        .child(
                            apply_text_step(div(), theme.typography.size_xs)
                                .absolute()
                                .font(theme.typography.tabular_ui_font(FontWeight::SEMIBOLD))
                                .text_color(theme.text.primary)
                                .child("82%"),
                        ),
                )
                .child(ProgressRing::new("gal-ring-ind").diameter(px(44.0)).loading(true)),
        )
        .child(
            div()
                .w_full()
                .max_w(px(420.0))
                .flex()
                .flex_col()
                .gap(theme.spacing.sm)
                .child(ProgressBar::new("gal-bar-xs").size(ProgressSize::Xs).value(38.0))
                .child(
                    ProgressBar::new("gal-bar-sm")
                        .size(ProgressSize::Sm)
                        .color(theme.semantic.success.solid)
                        .value(68.0),
                )
                .child(
                    ProgressBar::new("gal-bar-md")
                        .size(ProgressSize::Md)
                        .color(theme.semantic.danger.solid)
                        .value(92.0),
                )
                .child(ProgressBar::new("gal-bar-load").loading(true)),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "progress-hero",
            "ProgressRing::new(\"cpu\").diameter(px(56.0)).value(64.0)\nProgressBar::new(\"mem\").size(ProgressSize::Sm).value(82.0)",
            hero,
        ),
        render_usage_section(
            "progress-import",
            "use orbit_ui::{ProgressBar, ProgressRing, ProgressSize};",
            "progress-basic-usage",
            "ProgressBar::new(\"drain\").value(45.0).size(ProgressSize::Sm)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
    ]
}

pub fn render_empty_state(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;

    let hero = EmptyState::new("No Active Workloads")
        .description("Deploy a workload or switch namespaces to inspect running pods and events.")
        .icon(
            apply_text_step(div(), theme.typography.size_base)
                .font(theme.typography.ui_font(FontWeight::BOLD))
                .text_color(theme.accent.accent)
                .child("◎"),
        )
        .action(
            Button::new("gal-empty-retry", "Refresh Cluster")
                .variant(ButtonVariant::Primary)
                .size(ButtonSize::Sm),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "empty-hero",
            "EmptyState::new(\"No Active Workloads\")\n    .description(\"Switch namespaces or refresh.\")\n    .action(Button::new(\"retry\", \"Refresh\"))",
            hero,
        ),
        render_usage_section(
            "empty-import",
            "use orbit_ui::EmptyState;",
            "empty-basic-usage",
            "EmptyState::new(\"No results\").compact(true)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
    ]
}

pub fn render_copy_button(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;

    let hero = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.sm)
        .child(
            CopyButton::new("gal-copy-static")
                .value("kubectl get pods -A")
                .label("Copy Command")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm),
        )
        .child(
            CopyButton::new("gal-copy-lazy")
                .label("Copy Timestamp")
                .size(ButtonSize::Sm)
                .value_fn(|_, _| SharedString::from("2026-12-31T20:30:00Z")),
        )
        .child(
            CopyButton::new("gal-copy-disabled")
                .label("Disabled")
                .size(ButtonSize::Sm)
                .disabled(true),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "copy-hero",
            "CopyButton::new(\"copy-cmd\")\n    .value(\"kubectl get pods -A\")\n    .label(\"Copy Command\")",
            hero,
        ),
        render_usage_section(
            "copy-import",
            "use orbit_ui::CopyButton;",
            "copy-basic-usage",
            "CopyButton::new(\"copy\").value(\"payload\").on_copied(|text, _, _| { /* ... */ })",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
    ]
}

pub fn render_description_list(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;

    let hero = DescriptionList::new()
        .columns(1)
        .bordered(true)
        .compact(true)
        .item(
            DescriptionItem::new("Context")
                .value_text("prod-us-east-1")
                .monospace(true),
        )
        .item(DescriptionItem::new("Cluster").value_text("eks-primary-01"))
        .item(
            DescriptionItem::new("Status").value_element(
                Badge::new("Connected")
                    .tone(StatusTone::Success)
                    .variant(BadgeVariant::Soft)
                    .with_dot(true),
            ),
        )
        .item(
            DescriptionItem::new("Endpoint")
                .value_text("https://api.prod.orbit.internal:6443")
                .monospace(true),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "desc-hero",
            "DescriptionList::new()\n    .item(DescriptionItem::new(\"Context\").value_text(\"prod-us-east-1\").monospace(true))",
            hero,
        ),
        render_usage_section(
            "desc-import",
            "use orbit_ui::{DescriptionItem, DescriptionList};",
            "desc-basic-usage",
            "DescriptionList::new().columns(1).bordered(true).item(DescriptionItem::new(\"Kind\").value_text(\"Pod\"))",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
    ]
}
