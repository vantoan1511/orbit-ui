use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use gpui::{Modifiers, SharedString, TestAppContext, div, prelude::*, px};

use crate::components::alert::{Alert, AlertSize, AlertVariant, resolve_alert_style};
use crate::components::badge::{Badge, BadgeSize, BadgeVariant, StatusTone};
use crate::components::button::{Button, ButtonSize, ButtonVariant, resolve_button_style};
use crate::components::checkbox::{Checkbox, CheckboxSize, resolve_checkbox_style};
use crate::components::copy_button::CopyButton;
use crate::components::description_list::{DescriptionItem, DescriptionList};
use crate::components::empty_state::EmptyState;
use crate::components::progress::{ProgressBar, ProgressRing, ProgressSize, clamp_progress_percent};
use crate::components::spinner::{Spinner, SpinnerSize};
use crate::components::tooltip::Tooltip;
use crate::theme::OrbitTheme;

#[test]
fn test_clamp_progress_percent_handles_bounds_and_non_finite() {
    assert_eq!(clamp_progress_percent(f32::NAN), 0.0);
    assert_eq!(clamp_progress_percent(f32::INFINITY), 0.0);
    assert_eq!(clamp_progress_percent(f32::NEG_INFINITY), 0.0);
    assert_eq!(clamp_progress_percent(-12.5), 0.0);
    assert_eq!(clamp_progress_percent(0.0), 0.0);
    assert_eq!(clamp_progress_percent(42.5), 42.5);
    assert_eq!(clamp_progress_percent(140.0), 100.0);
}

#[test]
fn test_resolve_checkbox_and_alert_and_outline_button_styles() {
    for theme in [OrbitTheme::dark(), OrbitTheme::light()] {
        let unchecked = resolve_checkbox_style(false, false, false, &theme);
        let checked = resolve_checkbox_style(true, false, false, &theme);
        let indeterminate = resolve_checkbox_style(false, true, false, &theme);
        let disabled = resolve_checkbox_style(true, false, true, &theme);

        assert_eq!(checked.box_bg, theme.accent.accent);
        assert_eq!(indeterminate.box_bg, theme.accent.accent);
        assert_ne!(unchecked.box_bg, checked.box_bg);
        assert_eq!(disabled.label_color, theme.text.disabled);
        assert_eq!(disabled.box_hover_bg, disabled.box_bg);

        for variant in [
            AlertVariant::Info,
            AlertVariant::Success,
            AlertVariant::Warning,
            AlertVariant::Danger,
        ] {
            let style = resolve_alert_style(variant, &theme);
            assert!(style.bg.a > 0.0);
            assert!(style.border.a > 0.0);
            assert_eq!(style.body_color, theme.text.primary);
        }

        let outline = resolve_button_style(ButtonVariant::Outline, false, false, &theme);
        assert_eq!(outline.bg.a, 0.0);
        assert!(outline.border.a > 0.0);
        assert!(outline.hover_bg.a > 0.0);
    }
}

#[gpui::test]
fn test_checkbox_toggles_when_enabled_and_ignores_clicks_when_disabled(cx: &mut TestAppContext) {
    struct CheckboxHarness {
        last_checked: Arc<AtomicBool>,
        change_count: Arc<AtomicUsize>,
        disabled_count: Arc<AtomicUsize>,
    }

    impl gpui::Render for CheckboxHarness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let last_checked = Arc::clone(&self.last_checked);
            let change_count = Arc::clone(&self.change_count);
            let disabled_count = Arc::clone(&self.disabled_count);

            div()
                .size_full()
                .flex()
                .flex_row()
                .items_center()
                .gap_4()
                .child(
                    div()
                        .debug_selector(|| "cb-enabled".to_string())
                        .child(
                            Checkbox::new("cb-enabled")
                                .size(CheckboxSize::Sm)
                                .label("Drain Pods")
                                .tooltip(Tooltip::new("Evict non-DaemonSet pods"))
                                .on_change(move |next, _, _| {
                                    last_checked.store(*next, Ordering::SeqCst);
                                    change_count.fetch_add(1, Ordering::SeqCst);
                                }),
                        ),
                )
                .child(
                    div()
                        .debug_selector(|| "cb-indeterminate".to_string())
                        .child(Checkbox::new("cb-indeterminate").indeterminate(true)),
                )
                .child(
                    div()
                        .debug_selector(|| "cb-disabled".to_string())
                        .child(
                            Checkbox::new("cb-disabled")
                                .checked(true)
                                .disabled(true)
                                .on_change(move |_, _, _| {
                                    disabled_count.fetch_add(1, Ordering::SeqCst);
                                }),
                        ),
                )
        }
    }

    let last_checked = Arc::new(AtomicBool::new(false));
    let change_count = Arc::new(AtomicUsize::new(0));
    let disabled_count = Arc::new(AtomicUsize::new(0));

    cx.update(crate::init);
    let (_view, cx) = cx.add_window_view(|_, _| CheckboxHarness {
        last_checked: Arc::clone(&last_checked),
        change_count: Arc::clone(&change_count),
        disabled_count: Arc::clone(&disabled_count),
    });

    for selector in ["cb-enabled", "cb-disabled"] {
        let Some(bounds) = cx.debug_bounds(selector) else {
            panic!("missing bounds for {selector}");
        };
        cx.simulate_click(bounds.center(), Modifiers::default());
    }

    assert!(last_checked.load(Ordering::SeqCst));
    assert_eq!(change_count.load(Ordering::SeqCst), 1);
    assert_eq!(disabled_count.load(Ordering::SeqCst), 0);
}

#[gpui::test]
fn test_copy_button_writes_static_and_lazy_payloads_to_clipboard(cx: &mut TestAppContext) {
    struct CopyHarness {
        static_copies: Arc<AtomicUsize>,
        lazy_evals: Arc<AtomicUsize>,
        lazy_copies: Arc<AtomicUsize>,
    }

    impl gpui::Render for CopyHarness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let static_copies = Arc::clone(&self.static_copies);
            let lazy_evals = Arc::clone(&self.lazy_evals);
            let lazy_copies = Arc::clone(&self.lazy_copies);

            div()
                .size_full()
                .flex()
                .flex_row()
                .items_center()
                .gap_4()
                .child(
                    div()
                        .debug_selector(|| "copy-static".to_string())
                        .child(
                            CopyButton::new("copy-static")
                                .value("api-deployment")
                                .label("Copy Name")
                                .size(ButtonSize::Sm)
                                .on_copied(move |copied, _, _| {
                                    assert_eq!(copied.as_ref(), "api-deployment");
                                    static_copies.fetch_add(1, Ordering::SeqCst);
                                }),
                        ),
                )
                .child(
                    div()
                        .debug_selector(|| "copy-lazy".to_string())
                        .child(
                            CopyButton::new("copy-lazy")
                                .label("Copy Logs")
                                .value_fn(move |_, _| {
                                    lazy_evals.fetch_add(1, Ordering::SeqCst);
                                    SharedString::from("line-1\nline-2")
                                })
                                .on_copied(move |copied, _, _| {
                                    assert_eq!(copied.as_ref(), "line-1\nline-2");
                                    lazy_copies.fetch_add(1, Ordering::SeqCst);
                                }),
                        ),
                )
                .child(
                    div()
                        .debug_selector(|| "copy-disabled".to_string())
                        .child(CopyButton::new("copy-disabled").value("ignored").disabled(true)),
                )
        }
    }

    let static_copies = Arc::new(AtomicUsize::new(0));
    let lazy_evals = Arc::new(AtomicUsize::new(0));
    let lazy_copies = Arc::new(AtomicUsize::new(0));

    cx.update(crate::init);
    let (_view, cx) = cx.add_window_view(|_, _| CopyHarness {
        static_copies: Arc::clone(&static_copies),
        lazy_evals: Arc::clone(&lazy_evals),
        lazy_copies: Arc::clone(&lazy_copies),
    });

    // Lazy value_fn must not run before the user clicks.
    assert_eq!(lazy_evals.load(Ordering::SeqCst), 0);

    let Some(static_bounds) = cx.debug_bounds("copy-static") else {
        panic!("missing bounds for copy-static");
    };
    cx.simulate_click(static_bounds.center(), Modifiers::default());
    assert_eq!(static_copies.load(Ordering::SeqCst), 1);
    assert_eq!(
        cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("api-deployment")
    );

    let Some(lazy_bounds) = cx.debug_bounds("copy-lazy") else {
        panic!("missing bounds for copy-lazy");
    };
    cx.simulate_click(lazy_bounds.center(), Modifiers::default());
    assert_eq!(lazy_evals.load(Ordering::SeqCst), 1);
    assert_eq!(lazy_copies.load(Ordering::SeqCst), 1);
    assert_eq!(
        cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("line-1\nline-2")
    );

    let Some(disabled_bounds) = cx.debug_bounds("copy-disabled") else {
        panic!("missing bounds for copy-disabled");
    };
    cx.simulate_click(disabled_bounds.center(), Modifiers::default());
    assert_eq!(
        cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("line-1\nline-2")
    );
}

#[gpui::test]
fn test_alert_spinner_progress_empty_state_and_description_list_render_cleanly(
    cx: &mut TestAppContext,
) {
    struct PrimitivesHarness {
        closed: Arc<AtomicUsize>,
    }

    impl gpui::Render for PrimitivesHarness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let closed = Arc::clone(&self.closed);

            div()
                .size_full()
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .child(
                    Alert::warning("alert-warn", "Metrics Server unavailable")
                        .title("Telemetry Warning")
                        .size(AlertSize::Sm)
                        .banner(true)
                        .on_close(move |_, _, _| {
                            closed.fetch_add(1, Ordering::SeqCst);
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(Spinner::new().id("sp-xs").size(SpinnerSize::Xs))
                        .child(Spinner::new().id("sp-md").size(SpinnerSize::Md))
                        .child(
                            ProgressRing::new("ring-cpu")
                                .diameter(px(48.0))
                                .value(72.5),
                        )
                        .child(
                            ProgressRing::new("ring-loading")
                                .diameter(px(32.0))
                                .loading(true),
                        )
                        .child(
                            Button::icon("btn-icon-only", div().child("×"))
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Xs)
                                .selected(true),
                        )
                        .child(
                            Badge::new("v1.31")
                                .tone(StatusTone::Info)
                                .variant(BadgeVariant::Soft)
                                .size(BadgeSize::Xs),
                        ),
                )
                .child(
                    ProgressBar::new("bar-mem")
                        .size(ProgressSize::Sm)
                        .value(64.0),
                )
                .child(ProgressBar::new("bar-loading").loading(true))
                .child(
                    EmptyState::new("No Helm Releases")
                        .description("Deploy a chart to this namespace to inspect revisions.")
                        .icon(div().child("!"))
                        .action(Button::new("empty-retry", "Retry").size(ButtonSize::Sm))
                        .compact(true),
                )
                .child(
                    DescriptionList::new()
                        .columns(0)
                        .bordered(true)
                        .item(DescriptionItem::new("Context").value_text("prod-us-east").monospace(true))
                        .item(
                            DescriptionItem::new("Status")
                                .value_element(Badge::new("Running").tone(StatusTone::Success)),
                        ),
                )
        }
    }

    let closed = Arc::new(AtomicUsize::new(0));
    cx.update(crate::init);

    let (_view, _cx) = cx.add_window_view(|_, _| PrimitivesHarness {
        closed: Arc::clone(&closed),
    });
}
