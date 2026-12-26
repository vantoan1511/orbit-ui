use std::rc::Rc;

use gpui::{AnyElement, App, FontWeight, SharedString, div, prelude::*, px};
use orbit_ui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Input, InputSize, OrbitTheme,
    SearchInput, StatusDot, StatusTone, TabItem, TabVariant, Tabs, Tooltip, apply_text_step,
    tooltip_view,
};

use crate::pages::PageContext;
use crate::snippets::render_usage_section;

pub fn render_button(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let on_click = Rc::clone(&pctx.callbacks.on_button_click);
    let on_toggle_loading = Rc::clone(&pctx.callbacks.on_toggle_loading);
    let clicks = pctx.demos.button_click_count;
    let loading = pctx.demos.button_loading;

    let hero = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(theme.spacing.md)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(theme.spacing.sm)
                .child(
                    Button::new("btn-hero-primary", "Apply Manifest")
                        .variant(ButtonVariant::Primary)
                        .on_click({
                            let cb = Rc::clone(&on_click);
                            move |_e, w, cx| cb(w, cx)
                        }),
                )
                .child(
                    Button::new("btn-hero-secondary", "Refresh")
                        .variant(ButtonVariant::Secondary)
                        .on_click({
                            let cb = Rc::clone(&on_click);
                            move |_e, w, cx| cb(w, cx)
                        }),
                )
                .child(
                    Button::new("btn-hero-ghost", "Cancel")
                        .variant(ButtonVariant::Ghost)
                        .on_click({
                            let cb = Rc::clone(&on_click);
                            move |_e, w, cx| cb(w, cx)
                        }),
                )
                .child(
                    Button::new("btn-hero-danger", "Delete Pod")
                        .variant(ButtonVariant::Danger)
                        .on_click({
                            let cb = Rc::clone(&on_click);
                            move |_e, w, cx| cb(w, cx)
                        }),
                ),
        )
        .child(
            Badge::new(format!("Clicks: {clicks}"))
                .tone(StatusTone::Info)
                .variant(BadgeVariant::Soft)
                .tabular(true),
        )
        .into_any_element();

    let basic = Button::new("btn-basic", "Submit")
        .on_click(move |_e, w, cx| on_click(w, cx))
        .into_any_element();

    let variants = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.sm)
        .child(Button::new("btn-v-primary", "Primary").variant(ButtonVariant::Primary))
        .child(Button::new("btn-v-secondary", "Secondary").variant(ButtonVariant::Secondary))
        .child(Button::new("btn-v-ghost", "Ghost").variant(ButtonVariant::Ghost))
        .child(Button::new("btn-v-danger", "Danger").variant(ButtonVariant::Danger))
        .into_any_element();

    let sizes = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.sm)
        .child(
            Button::new("btn-s-sm", "Small (32px)")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm),
        )
        .child(
            Button::new("btn-s-md", "Medium (36px)")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Md),
        )
        .into_any_element();

    let states = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.sm)
        .child(
            Button::new("btn-st-disabled", "Disabled")
                .variant(ButtonVariant::Secondary)
                .disabled(true),
        )
        .child(
            Button::new("btn-st-loading", "Syncing...")
                .variant(ButtonVariant::Primary)
                .loading(loading),
        )
        .child(
            Button::new(
                "btn-st-toggle-loading",
                if loading {
                    "Stop Loading"
                } else {
                    "Simulate Loading"
                },
            )
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .on_click(move |_e, w, cx| on_toggle_loading(w, cx)),
        )
        .into_any_element();

    let shortcuts = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.sm)
        .child(
            Button::new("btn-sc-apply", "Apply")
                .variant(ButtonVariant::Primary)
                .shortcut_hint("⌘S")
                .tooltip(Tooltip::new("Apply changes to cluster").shortcut("⌘S")),
        )
        .child(
            Button::new("btn-sc-logs", "Logs")
                .variant(ButtonVariant::Secondary)
                .shortcut_hint("L")
                .tooltip(Tooltip::new("Stream live container logs").shortcut("L")),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "button-hero",
            "Button::new(\"apply\", \"Apply Manifest\")\n    .variant(ButtonVariant::Primary)",
            hero,
        ),
        render_usage_section(
            "button-import",
            "use orbit_ui::{Button, ButtonSize, ButtonVariant};",
            "button-basic-usage",
            "Button::new(\"submit\", \"Submit\").on_click(|_e, _w, _cx| { /* ... */ })",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Basic",
            Some("Default Button renders as Secondary / Md."),
            "button-basic",
            "Button::new(\"submit\", \"Submit\")",
            basic,
        ),
        pctx.example_section(
            "Variants",
            Some("Four hierarchy levels cover primary, neutral, subtle, and destructive actions."),
            "button-variants",
            "Button::new(\"p\", \"Primary\").variant(ButtonVariant::Primary)\nButton::new(\"s\", \"Secondary\").variant(ButtonVariant::Secondary)\nButton::new(\"g\", \"Ghost\").variant(ButtonVariant::Ghost)\nButton::new(\"d\", \"Danger\").variant(ButtonVariant::Danger)",
            variants,
        ),
        pctx.example_section(
            "Sizes",
            Some("Compact 32px toolbars or standard 36px dialog actions."),
            "button-sizes",
            "Button::new(\"sm\", \"Small\").size(ButtonSize::Sm)\nButton::new(\"md\", \"Medium\").size(ButtonSize::Md)",
            sizes,
        ),
        pctx.example_section(
            "States",
            Some("Disabled and loading states suppress click callbacks and accent fills."),
            "button-states",
            "Button::new(\"d\", \"Disabled\").disabled(true)\nButton::new(\"l\", \"Syncing...\").loading(is_loading)",
            states,
        ),
        pctx.example_section(
            "Shortcuts & Tooltips",
            Some("Pair inline shortcut chips with hover Orbit Tooltip overlays."),
            "button-shortcuts",
            "Button::new(\"apply\", \"Apply\")\n    .variant(ButtonVariant::Primary)\n    .shortcut_hint(\"⌘S\")\n    .tooltip(Tooltip::new(\"Apply changes\").shortcut(\"⌘S\"))",
            shortcuts,
        ),
    ]
}

pub fn render_input(pctx: &PageContext<'_>, cx: &App) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let basic_val = pctx.demos.input_basic.read(cx).value().clone();

    let hero = div()
        .w_full()
        .max_w(px(420.0))
        .flex()
        .flex_col()
        .gap(theme.spacing.xs)
        .child(Input::new("input-hero", &pctx.demos.input_basic).clearable(true))
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(theme.text.muted),
                theme.typography.size_xs,
            )
            .child(format!("Current value: \"{basic_val}\"")),
        )
        .into_any_element();

    let basic = div()
        .w_full()
        .max_w(px(360.0))
        .child(Input::new("input-basic-demo", &pctx.demos.input_basic))
        .into_any_element();

    let sizes = div()
        .w_full()
        .max_w(px(360.0))
        .flex()
        .flex_col()
        .gap(theme.spacing.sm)
        .child(Input::new("input-size-sm", &pctx.demos.input_basic).size(InputSize::Sm))
        .child(Input::new("input-size-md", &pctx.demos.input_basic).size(InputSize::Md))
        .into_any_element();

    let prefix = div()
        .w_full()
        .max_w(px(360.0))
        .child(
            Input::new("input-prefix-demo", &pctx.demos.input_prefix)
                .prefix_text("ns:")
                .clearable(true),
        )
        .into_any_element();

    let shortcut = div()
        .w_full()
        .max_w(px(360.0))
        .child(Input::new("input-shortcut-demo", &pctx.demos.input_shortcut).shortcut_hint("⌘K"))
        .into_any_element();

    let disabled = div()
        .w_full()
        .max_w(px(360.0))
        .child(Input::new("input-disabled-demo", &pctx.demos.input_disabled).disabled(true))
        .into_any_element();

    vec![
        pctx.showcase_card(
            "input-hero",
            "let state = create_input_state(\"Enter namespace...\", window, cx);\nInput::new(\"ns\", &state).clearable(true)",
            hero,
        ),
        render_usage_section(
            "input-import",
            "use orbit_ui::{Input, InputSize, InputState, create_input_state};",
            "input-basic-usage",
            "let state = create_input_state(\"Filter...\", window, cx);\nInput::new(\"filter\", &state)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Basic",
            Some("Single-line editable field backed by a GPUI Entity<InputState>."),
            "input-basic",
            "Input::new(\"ns\", &self.input_state)",
            basic,
        ),
        pctx.example_section(
            "Sizes",
            Some("Small (32px) for filter bars and Medium (36px) for forms."),
            "input-sizes",
            "Input::new(\"sm\", &state).size(InputSize::Sm)\nInput::new(\"md\", &state).size(InputSize::Md)",
            sizes,
        ),
        pctx.example_section(
            "Prefix & Clearable",
            Some("Add a muted leading label and inline × clear button when non-empty."),
            "input-prefix",
            "Input::new(\"label\", &state).prefix_text(\"ns:\").clearable(true)",
            prefix,
        ),
        pctx.example_section(
            "Shortcut Hint",
            Some("Display a trailing shortcut chip while the field is empty."),
            "input-shortcut",
            "Input::new(\"jump\", &state).shortcut_hint(\"⌘K\")",
            shortcut,
        ),
        pctx.example_section(
            "Disabled",
            Some("Read-only appearance suppressing focus and text entry."),
            "input-disabled",
            "Input::new(\"ro\", &state).disabled(true)",
            disabled,
        ),
    ]
}

pub fn render_search_input(pctx: &PageContext<'_>, cx: &App) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let query = pctx.demos.search_basic.read(cx).value().clone();
    let clear_count = pctx.demos.search_clear_count;
    let on_clear = Rc::clone(&pctx.callbacks.on_search_cleared);

    let hero = div()
        .w_full()
        .max_w(px(420.0))
        .flex()
        .flex_col()
        .gap(theme.spacing.xs)
        .child(SearchInput::new("search-hero", &pctx.demos.search_basic).shortcut_hint("/"))
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(theme.text.muted),
                theme.typography.size_xs,
            )
            .child(format!("Live query: \"{query}\"")),
        )
        .into_any_element();

    let basic = div()
        .w_full()
        .max_w(px(360.0))
        .child(SearchInput::new(
            "search-basic-demo",
            &pctx.demos.search_basic,
        ))
        .into_any_element();

    let sizes = div()
        .w_full()
        .max_w(px(360.0))
        .flex()
        .flex_col()
        .gap(theme.spacing.sm)
        .child(SearchInput::new("search-sm", &pctx.demos.search_basic).size(InputSize::Sm))
        .child(SearchInput::new("search-md", &pctx.demos.search_basic).size(InputSize::Md))
        .into_any_element();

    let clear_demo = div()
        .w_full()
        .max_w(px(420.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.spacing.md)
        .child(
            div().flex_1().child(
                SearchInput::new("search-cb-demo", &pctx.demos.search_callback)
                    .size(InputSize::Sm)
                    .shortcut_hint("/")
                    .on_clear(move |w, cx| on_clear(w, cx)),
            ),
        )
        .child(
            Badge::new(format!("Clears: {clear_count}"))
                .tone(StatusTone::Neutral)
                .variant(BadgeVariant::Outline)
                .tabular(true),
        )
        .into_any_element();

    let disabled = div()
        .w_full()
        .max_w(px(360.0))
        .child(SearchInput::new("search-disabled-demo", &pctx.demos.search_disabled).disabled(true))
        .into_any_element();

    vec![
        pctx.showcase_card(
            "search-hero",
            "SearchInput::new(\"search\", &self.search_state).shortcut_hint(\"/\")",
            hero,
        ),
        render_usage_section(
            "search-import",
            "use orbit_ui::{InputSize, SearchInput, create_input_state};",
            "search-basic-usage",
            "let state = create_input_state(\"Search pods...\", window, cx);\nSearchInput::new(\"search\", &state).size(InputSize::Sm)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Basic",
            Some("Defaults to a \"Search\" prefix and clearable inline × button."),
            "search-basic",
            "SearchInput::new(\"search\", &self.search_state)",
            basic,
        ),
        pctx.example_section(
            "Sizes",
            Some("Compact Sm matches sidebars and toolbars; Md matches standalone bars."),
            "search-sizes",
            "SearchInput::new(\"sm\", &state).size(InputSize::Sm)\nSearchInput::new(\"md\", &state).size(InputSize::Md)",
            sizes,
        ),
        pctx.example_section(
            "Shortcut & Clear Callback",
            Some("Observe clear button clicks via .on_clear(...) to reset pagination or filters."),
            "search-clear-cb",
            "SearchInput::new(\"filter\", &state)\n    .shortcut_hint(\"/\")\n    .on_clear(|_w, _cx| { /* reset */ })",
            clear_demo,
        ),
        pctx.example_section(
            "Disabled",
            Some("Suppresses typing, focus ring, and clear button."),
            "search-disabled",
            "SearchInput::new(\"ro\", &state).disabled(true)",
            disabled,
        ),
    ]
}

pub fn render_badge(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let tones = [
        ("Neutral", StatusTone::Neutral),
        ("Running", StatusTone::Success),
        ("Pending", StatusTone::Warning),
        ("CrashLoop", StatusTone::Danger),
        ("ClusterIP", StatusTone::Info),
    ];

    let hero = tone_row(
        &tones,
        |label, tone| {
            Badge::new(label)
                .tone(tone)
                .variant(BadgeVariant::Soft)
                .with_dot(true)
                .into_any_element()
        },
        theme,
    );

    let variants = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.md)
        .child(
            Badge::new("Soft")
                .tone(StatusTone::Info)
                .variant(BadgeVariant::Soft),
        )
        .child(
            Badge::new("Outline")
                .tone(StatusTone::Info)
                .variant(BadgeVariant::Outline),
        )
        .child(
            Badge::new("Inline")
                .tone(StatusTone::Info)
                .variant(BadgeVariant::Inline),
        )
        .into_any_element();

    let tones_preview = tone_row(
        &tones,
        |label, tone| Badge::new(label).tone(tone).into_any_element(),
        theme,
    );

    let with_dot = tone_row(
        &tones,
        |label, tone| {
            Badge::new(label)
                .tone(tone)
                .variant(BadgeVariant::Outline)
                .with_dot(true)
                .into_any_element()
        },
        theme,
    );

    let tabular = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.sm)
        .child(
            Badge::new("248 pods")
                .tone(StatusTone::Success)
                .tabular(true),
        )
        .child(
            Badge::new("1,111 events")
                .tone(StatusTone::Info)
                .tabular(true),
        )
        .child(
            Badge::new("03 warnings")
                .tone(StatusTone::Warning)
                .tabular(true),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "badge-hero",
            "Badge::new(\"Running\")\n    .tone(StatusTone::Success)\n    .with_dot(true)",
            hero,
        ),
        render_usage_section(
            "badge-import",
            "use orbit_ui::{Badge, BadgeVariant, StatusTone};",
            "badge-basic-usage",
            "Badge::new(\"Ready\").tone(StatusTone::Success)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Variants",
            Some("Soft fills for pills, Outline for quiet metadata, Inline for dense rows."),
            "badge-variants",
            "Badge::new(\"Soft\").variant(BadgeVariant::Soft)\nBadge::new(\"Outline\").variant(BadgeVariant::Outline)\nBadge::new(\"Inline\").variant(BadgeVariant::Inline)",
            variants,
        ),
        pctx.example_section(
            "Semantic Tones",
            Some("Automatically adapt between Noir Dark and Noir Light palettes."),
            "badge-tones",
            "Badge::new(\"Pending\").tone(StatusTone::Warning)",
            tones_preview,
        ),
        pctx.example_section(
            "With Status Dot",
            Some("Prepends a paired 6px StatusDot matching the badge tone."),
            "badge-with-dot",
            "Badge::new(\"CrashLoop\").tone(StatusTone::Danger).with_dot(true)",
            with_dot,
        ),
        pctx.example_section(
            "Tabular Numerals",
            Some("Enable .tabular(true) on numeric counters to avoid width jitter."),
            "badge-tabular",
            "Badge::new(\"248 pods\").tone(StatusTone::Success).tabular(true)",
            tabular,
        ),
    ]
}

pub fn render_status_dot(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let tones = [
        ("Neutral", StatusTone::Neutral),
        ("Success", StatusTone::Success),
        ("Warning", StatusTone::Warning),
        ("Danger", StatusTone::Danger),
        ("Info", StatusTone::Info),
    ];

    let hero = tone_row(
        &tones,
        |label, tone| {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.xs)
                .child(StatusDot::new(tone).size(px(8.0)).pulse_ring(true))
                .child(
                    apply_text_step(
                        div()
                            .font(theme.typography.ui_font(FontWeight::MEDIUM))
                            .text_color(theme.text.secondary),
                        theme.typography.size_xs,
                    )
                    .child(label),
                )
                .into_any_element()
        },
        theme,
    );

    let tones_preview = tone_row(
        &tones,
        |label, tone| {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.xs)
                .child(StatusDot::new(tone))
                .child(
                    apply_text_step(
                        div()
                            .font(theme.typography.ui_font(FontWeight::NORMAL))
                            .text_color(theme.text.secondary),
                        theme.typography.size_xs,
                    )
                    .child(label),
                )
                .into_any_element()
        },
        theme,
    );

    let sizes = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.spacing.lg)
        .child(dot_size_sample(6.0, theme))
        .child(dot_size_sample(8.0, theme))
        .child(dot_size_sample(10.0, theme))
        .child(dot_size_sample(12.0, theme))
        .into_any_element();

    let pulse = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.spacing.lg)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.xs)
                .child(StatusDot::new(StatusTone::Success).size(px(8.0)))
                .child(
                    apply_text_step(
                        div().text_color(theme.text.secondary),
                        theme.typography.size_xs,
                    )
                    .child("pulse_ring(false)"),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.xs)
                .child(
                    StatusDot::new(StatusTone::Success)
                        .size(px(8.0))
                        .pulse_ring(true),
                )
                .child(
                    apply_text_step(
                        div().text_color(theme.text.secondary),
                        theme.typography.size_xs,
                    )
                    .child("pulse_ring(true)"),
                ),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "dot-hero",
            "StatusDot::new(StatusTone::Success)\n    .size(px(8.0))\n    .pulse_ring(true)",
            hero,
        ),
        render_usage_section(
            "dot-import",
            "use orbit_ui::{StatusDot, StatusTone};",
            "dot-basic-usage",
            "StatusDot::new(StatusTone::Success)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Semantic Tones",
            Some("Five paired status colors shared with Badge and OrbitTheme::semantic."),
            "dot-tones",
            "StatusDot::new(StatusTone::Warning)",
            tones_preview,
        ),
        pctx.example_section(
            "Sizes",
            Some("Default diameter is 6px; scale up for headers and health cards."),
            "dot-sizes",
            "StatusDot::new(StatusTone::Info).size(px(10.0))",
            sizes,
        ),
        pctx.example_section(
            "Pulse Ring",
            Some("Adds a translucent outer halo using the tone's soft shade."),
            "dot-pulse",
            "StatusDot::new(StatusTone::Success).size(px(8.0)).pulse_ring(true)",
            pulse,
        ),
    ]
}

pub fn render_tabs(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let underline_active = pctx.demos.tabs_underline.clone();
    let segmented_active = pctx.demos.tabs_segmented.clone();
    let on_underline = Rc::clone(&pctx.callbacks.on_underline_tab);
    let on_segmented = Rc::clone(&pctx.callbacks.on_segmented_tab);

    let panel_copy = match underline_active.as_ref() {
        "events" => "Active tab: Events — displaying 12 recent cluster events.",
        "yaml" => "Active tab: YAML — displaying read-only manifest view.",
        _ => "Active tab: Overview — displaying workload health & replicas.",
    };

    let make_underline_items = || {
        vec![
            TabItem::new("overview", "Overview"),
            TabItem::new("events", "Events").badge("12"),
            TabItem::new("yaml", "YAML").tooltip("View live Kubernetes manifest"),
            TabItem::new("exec", "Shell").disabled(true),
        ]
    };

    let make_segmented_items = || {
        vec![
            TabItem::new("all", "All Pods").badge("248"),
            TabItem::new("warnings", "Warnings").badge("3"),
            TabItem::new("failed", "Failed").badge("1"),
        ]
    };

    let hero = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.md)
        .child(
            Tabs::new("tabs-hero-underline")
                .variant(TabVariant::Underline)
                .items(make_underline_items())
                .active_id(underline_active.clone())
                .on_select({
                    let cb = Rc::clone(&on_underline);
                    move |id: &SharedString, w, cx| cb(id.clone(), w, cx)
                }),
        )
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.ui_font(FontWeight::NORMAL))
                    .text_color(theme.text.secondary),
                theme.typography.size_xs,
            )
            .child(panel_copy),
        )
        .into_any_element();

    let underline_demo = Tabs::new("tabs-demo-underline")
        .variant(TabVariant::Underline)
        .items(make_underline_items())
        .active_id(underline_active.clone())
        .on_select({
            let cb = Rc::clone(&on_underline);
            move |id: &SharedString, w, cx| cb(id.clone(), w, cx)
        })
        .into_any_element();

    let segmented_demo = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(theme.spacing.md)
        .child(
            Tabs::new("tabs-demo-segmented")
                .variant(TabVariant::Segmented)
                .items(make_segmented_items())
                .active_id(segmented_active.clone())
                .on_select({
                    let cb = Rc::clone(&on_segmented);
                    move |id: &SharedString, w, cx| cb(id.clone(), w, cx)
                }),
        )
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(theme.text.muted),
                theme.typography.size_xs,
            )
            .child(format!("Filter: {segmented_active}")),
        )
        .into_any_element();

    let badges_disabled = Tabs::new("tabs-demo-badges")
        .variant(TabVariant::Underline)
        .items(vec![
            TabItem::new("overview", "Logs").badge("99+"),
            TabItem::new("events", "Metrics").tooltip("CPU & memory charts"),
            TabItem::new("locked", "Admin").disabled(true),
        ])
        .active_id(underline_active)
        .on_select(move |id: &SharedString, w, cx| on_underline(id.clone(), w, cx))
        .into_any_element();

    vec![
        pctx.showcase_card(
            "tabs-hero",
            "Tabs::new(\"views\")\n    .variant(TabVariant::Underline)\n    .items(items)\n    .active_id(active_id)\n    .on_select(|id, _w, _cx| { /* ... */ })",
            hero,
        ),
        render_usage_section(
            "tabs-import",
            "use orbit_ui::{TabItem, TabVariant, Tabs};",
            "tabs-basic-usage",
            "Tabs::new(\"nav\")\n    .item(TabItem::new(\"one\", \"One\"))\n    .item(TabItem::new(\"two\", \"Two\"))\n    .active_id(\"one\")",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Underline Variant",
            Some("Full-width hairline rule with 2px accent indicator under the active tab."),
            "tabs-underline",
            "Tabs::new(\"u\").variant(TabVariant::Underline).items(items)",
            underline_demo,
        ),
        pctx.example_section(
            "Segmented Variant",
            Some("Compact pill-grouped control suited for filtering views and statuses."),
            "tabs-segmented",
            "Tabs::new(\"s\").variant(TabVariant::Segmented).items(items)",
            segmented_demo,
        ),
        pctx.example_section(
            "Badges & Disabled Items",
            Some("Attach tabular counts, hover tooltips, or disable unavailable tabs."),
            "tabs-badges",
            "TabItem::new(\"logs\", \"Logs\").badge(\"99+\")\nTabItem::new(\"admin\", \"Admin\").disabled(true)",
            badges_disabled,
        ),
    ]
}

pub fn render_tooltip(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;

    let hero = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.sm)
        .child(hover_chip(
            "tt-hero-plain",
            "Hover: Plain Tooltip",
            Tooltip::new("Standard UI tooltip"),
            theme,
        ))
        .child(hover_chip(
            "tt-hero-shortcut",
            "Hover: Shortcut Tooltip",
            Tooltip::new("Open Command Palette").shortcut("⌘K"),
            theme,
        ))
        .child(hover_chip(
            "tt-hero-mono",
            "Hover: Truncated Mono",
            Tooltip::truncated(
                "registry.k8s.io/ingress-nginx/controller:v1.15.1@sha256:d94ceea78b0123456789abcdef",
            )
            .monospace(true),
            theme,
        ))
        .into_any_element();

    let basic = hover_chip(
        "tt-basic",
        "Hover me",
        Tooltip::new("Displays helpful contextual copy on hover."),
        theme,
    );

    let shortcut = hover_chip(
        "tt-shortcut",
        "Command Palette",
        Tooltip::new("Open Command Palette").shortcut("⌘K"),
        theme,
    );

    let truncated = hover_chip(
        "tt-truncated",
        "registry.k8s.io/ingress-nginx/controller:v1.15.1…",
        Tooltip::truncated(
            "registry.k8s.io/ingress-nginx/controller:v1.15.1@sha256:d94ceea78b0123456789abcdef",
        )
        .monospace(true),
        theme,
    );

    let max_width = hover_chip(
        "tt-max-width",
        "Hover: Narrow 200px Wrap",
        Tooltip::new(
            "Custom max_width(px(200.0)) wraps longer tooltip explanations gracefully across multiple lines.",
        )
        .max_width(px(200.0)),
        theme,
    );

    vec![
        pctx.showcase_card(
            "tooltip-hero",
            "div().tooltip(tooltip_view(Tooltip::new(\"Open Command Palette\").shortcut(\"⌘K\")))",
            hero,
        ),
        render_usage_section(
            "tooltip-import",
            "use orbit_ui::{Tooltip, tooltip_view};",
            "tooltip-basic-usage",
            "el.tooltip(tooltip_view(Tooltip::new(\"Helpful tip\")))",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Basic",
            Some("Default 360px max-width overlay styled with OrbitTheme::style_overlay."),
            "tooltip-basic",
            "el.tooltip(tooltip_view(Tooltip::new(\"Contextual copy\")))",
            basic,
        ),
        pctx.example_section(
            "With Shortcut",
            Some("Appends a monospace shortcut hint chip beside the label."),
            "tooltip-shortcut",
            "Tooltip::new(\"Open Command Palette\").shortcut(\"⌘K\")",
            shortcut,
        ),
        pctx.example_section(
            "Truncated & Monospace",
            Some("Uses a wider 480px cap and mono_font (tnum) for full digests or paths."),
            "tooltip-truncated",
            "Tooltip::truncated(full_image_digest).monospace(true)",
            truncated,
        ),
        pctx.example_section(
            "Custom Max Width",
            Some("Override max_width(px(...)) when tooltips sit inside narrow panels."),
            "tooltip-max-width",
            "Tooltip::new(long_text).max_width(px(200.0))",
            max_width,
        ),
    ]
}

fn tone_row(
    tones: &[(&'static str, StatusTone)],
    render_item: impl Fn(&'static str, StatusTone) -> AnyElement,
    theme: &OrbitTheme,
) -> AnyElement {
    let mut row = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.sm);
    for &(label, tone) in tones {
        row = row.child(render_item(label, tone));
    }
    row.into_any_element()
}

fn dot_size_sample(size: f32, theme: &OrbitTheme) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.spacing.xs)
        .child(StatusDot::new(StatusTone::Info).size(px(size)))
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(theme.text.secondary),
                theme.typography.size_xs,
            )
            .child(format!("{size:.0}px")),
        )
        .into_any_element()
}

fn hover_chip(
    id: &'static str,
    label: &'static str,
    tooltip: Tooltip,
    theme: &OrbitTheme,
) -> AnyElement {
    theme
        .style_control(div())
        .id(id)
        .px(theme.spacing.md)
        .py(theme.spacing.xs)
        .cursor_pointer()
        .tooltip(tooltip_view(tooltip))
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.ui_font(FontWeight::MEDIUM))
                    .text_color(theme.text.primary),
                theme.typography.size_xs,
            )
            .child(label),
        )
        .into_any_element()
}
