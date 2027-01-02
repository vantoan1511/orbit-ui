use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Axis, Context, Keystroke, Render, SharedString, TestAppContext, Window, div, prelude::*, px,
};

use crate::{
    AlertDialog, CancelOverlay, Dialog, DialogFooter, DialogHeader, DialogTitle, Kbd,
    MotionPreference, NumberFieldOptions, OrbitTheme, OverlayLayer, OverlayRoot, OverlayState,
    OverlayWindowExt as _, SettingsField, SettingsGroup, SettingsItem, SettingsLayout,
    SettingsPage, Sheet, Toast, ToastVariant, format_keystroke_parts,
};

struct BlankHost;

impl Render for BlankHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child("Host Content")
    }
}

struct ToastNsA;
struct ToastNsB;

#[test]
fn test_kbd_formats_keystroke_parts() {
    let Ok(ks) = Keystroke::parse("ctrl-shift-k") else {
        panic!("valid keystroke");
    };
    let parts = format_keystroke_parts(&ks);
    let labels: Vec<&str> = parts.iter().map(SharedString::as_ref).collect();
    assert_eq!(labels, vec!["Ctrl", "Shift", "K"]);

    let Ok(esc) = Keystroke::parse("escape") else {
        panic!("valid escape");
    };
    let esc_parts = format_keystroke_parts(&esc);
    assert_eq!(esc_parts.len(), 1);
    assert_eq!(esc_parts[0].as_ref(), "Esc");

    let _kbd = Kbd::from_keystroke(&ks);
}

#[gpui::test]
fn test_overlay_root_dialog_open_veto_and_escape_dismiss(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        let mut theme = OrbitTheme::dark();
        theme.motion.animations = MotionPreference::Off;
        crate::set_theme(theme, cx);
    });

    let (_root, visual_cx) = cx.add_window_view(|window, cx| {
        let inner = cx.new(|_| BlankHost);
        OverlayRoot::new(inner, window, cx)
    });

    let allow_close = Rc::new(Cell::new(false));
    let closed_count = Rc::new(Cell::new(0usize));
    let allow_for_dialog = Rc::clone(&allow_close);
    let closed_for_dialog = Rc::clone(&closed_count);

    visual_cx.update(|window, cx| {
        assert!(window.has_overlay_host(cx));
        assert!(!window.has_active_dialog(cx));
        window.open_dialog(cx, move |dialog: Dialog, _window, _cx| {
            let allow = Rc::clone(&allow_for_dialog);
            let closed = Rc::clone(&closed_for_dialog);
            dialog
                .centered()
                .width(px(460.0))
                .header(DialogHeader::new().child(DialogTitle::new().child("Confirm")))
                .child("Are you sure?")
                .footer(DialogFooter::new().child("OK"))
                .on_cancel(move |_, _, _| allow.get())
                .on_close(move |_, _, _| {
                    closed.set(closed.get() + 1);
                })
        });
        assert!(window.has_active_dialog(cx));
    });
    visual_cx.run_until_parked();
    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });

    // Vetoed cancel keeps dialog open and does not invoke on_close.
    visual_cx.update(|window, cx| {
        window.dismiss_active_overlay(cx);
        assert!(window.has_active_dialog(cx));
        assert_eq!(closed_count.get(), 0);
    });

    // Allowing cancel closes dialog and invokes on_close exactly once.
    allow_close.set(true);
    visual_cx.update(|window, cx| {
        window.dismiss_active_overlay(cx);
        assert!(!window.has_active_dialog(cx));
        assert_eq!(closed_count.get(), 1);
    });

    // AlertDialog programmatic close_dialog does not fire on_close.
    let alert_closed = Rc::new(Cell::new(0usize));
    let alert_closed_cb = Rc::clone(&alert_closed);
    visual_cx.update(|window, cx| {
        window.open_alert_dialog(cx, move |dialog: AlertDialog, _window, _cx| {
            let c = Rc::clone(&alert_closed_cb);
            dialog.child("Delete?").on_close(move |_, _, _| {
                c.set(c.get() + 1);
            })
        });
        assert!(window.has_active_dialog(cx));
        window.close_dialog(cx);
        assert!(!window.has_active_dialog(cx));
        assert_eq!(alert_closed.get(), 0);
    });
}

#[gpui::test]
fn test_overlay_root_sheet_lifecycle_and_cancel_action(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        let mut theme = OrbitTheme::dark();
        theme.motion.animations = MotionPreference::Off;
        crate::set_theme(theme, cx);
    });

    let (_root, visual_cx) = cx.add_window_view(|window, cx| {
        let inner = cx.new(|_| BlankHost);
        OverlayRoot::new(inner, window, cx)
    });

    let closed_count = Rc::new(Cell::new(0usize));
    let closed_cb = Rc::clone(&closed_count);

    visual_cx.update(|window, cx| {
        assert!(!window.has_active_sheet(cx));
        window.open_sheet(cx, move |sheet: Sheet, _window, _cx| {
            let c = Rc::clone(&closed_cb);
            sheet
                .size(px(420.0))
                .title("Inspector")
                .child("Details")
                .on_close(move |_, _, _| {
                    c.set(c.get() + 1);
                })
        });
        assert!(window.has_active_sheet(cx));
        let _ = window.draw(cx);
    });

    visual_cx.update(|window, cx| {
        window.dispatch_action(Box::new(CancelOverlay), cx);
    });
    visual_cx.run_until_parked();

    visual_cx.update(|window, cx| {
        assert!(!window.has_active_sheet(cx));
        assert_eq!(closed_count.get(), 1);
    });
}

#[gpui::test]
fn test_overlay_root_toasts_namespace_removal_and_autohide(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
    });

    let (_root, visual_cx) = cx.add_window_view(|window, cx| {
        let inner = cx.new(|_| BlankHost);
        OverlayRoot::new(inner, window, cx)
    });

    visual_cx.update(|window, cx| {
        window.push_toast(
            Toast::new("Saved")
                .namespace::<ToastNsA>()
                .variant(ToastVariant::Success)
                .message("Applied config")
                .autohide(false),
            cx,
        );
        window.push_toast(
            Toast::new("Error")
                .namespace::<ToastNsB>()
                .variant(ToastVariant::Danger)
                .autohide(true)
                .duration(Duration::from_millis(200)),
            cx,
        );
        assert_eq!(window.toasts(cx).len(), 2);
        let _ = window.draw(cx);

        window.remove_toasts::<ToastNsA>(cx);
        let remaining = window.toasts(cx);
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].title.as_ref(), "Error");
    });

    visual_cx
        .background_executor
        .advance_clock(Duration::from_millis(250));
    visual_cx.run_until_parked();

    visual_cx.update(|window, cx| {
        assert!(window.toasts(cx).is_empty());
    });
}

struct SettingsHarness {
    enabled: bool,
    retention: f64,
    shell_path: SharedString,
}

impl Render for SettingsHarness {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity_bool_get = cx.entity().clone();
        let entity_bool_set = cx.entity().clone();
        let entity_num_get = cx.entity().clone();
        let entity_num_set = cx.entity().clone();
        let entity_str_get = cx.entity().clone();
        let entity_str_set = cx.entity().clone();

        let general = SettingsPage::new("General")
            .default_open(true)
            .resettable(true)
            .group(
                SettingsGroup::new()
                    .title("Basics")
                    .item(
                        SettingsItem::new(
                            "Enable Auto Updates",
                            SettingsField::switch(
                                move |cx| entity_bool_get.read(cx).enabled,
                                move |val, cx| {
                                    entity_bool_set.update(cx, |s, cx| {
                                        s.enabled = val;
                                        cx.notify();
                                    });
                                },
                            )
                            .default_value(true),
                        )
                        .description("Periodically check for updates"),
                    )
                    .item(SettingsItem::new(
                        "Log Retention",
                        SettingsField::number_input(
                            NumberFieldOptions {
                                min: 1.0,
                                max: 100.0,
                                step: 1.0,
                            },
                            move |cx| entity_num_get.read(cx).retention,
                            move |val, cx| {
                                entity_num_set.update(cx, |s, cx| {
                                    s.retention = val;
                                    cx.notify();
                                });
                            },
                        )
                        .default_value(10.0),
                    ))
                    .item(
                        SettingsItem::new(
                            "Terminal Shell",
                            SettingsField::input(
                                move |cx| entity_str_get.read(cx).shell_path.clone(),
                                move |val, cx| {
                                    entity_str_set.update(cx, |s, cx| {
                                        s.shell_path = val;
                                        cx.notify();
                                    });
                                },
                            )
                            .default_value(""),
                        )
                        .layout(Axis::Vertical),
                    ),
            );

        div().w(px(960.0)).h(px(640.0)).child(
            SettingsLayout::new("test-settings")
                .sidebar_width(px(220.0))
                .pages([general]),
        )
    }
}

#[gpui::test]
fn test_settings_layout_renders_controls_and_shows_reset_when_modified(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
    });

    let (harness, visual_cx) = cx.add_window_view(|_window, _cx| SettingsHarness {
        enabled: true,
        retention: 10.0,
        shell_path: SharedString::from(""),
    });

    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });
    assert!(
        visual_cx.debug_bounds("reset").is_none(),
        "Reset button should be hidden when all fields match defaults"
    );

    visual_cx.update(|window, cx| {
        harness.update(cx, |s, cx| {
            s.enabled = false;
            s.retention = 25.0;
            cx.notify();
        });
        let _ = window.draw(cx);
    });

    let Some(reset_bounds) = visual_cx.debug_bounds("reset") else {
        panic!("Reset button should appear when fields diverge from defaults");
    };

    visual_cx.simulate_click(reset_bounds.center(), gpui::Modifiers::default());
    visual_cx.run_until_parked();

    visual_cx.update(|_window, cx| {
        let state = harness.read(cx);
        assert!(state.enabled);
        assert_eq!(state.retention, 10.0);
    });
}

struct FlexColOverlayHost {
    overlay_state: gpui::Entity<OverlayState>,
    _overlay_obs: gpui::Subscription,
    button_clicks: Rc<Cell<usize>>,
}

impl Render for FlexColOverlayHost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let clicks = Rc::clone(&self.button_clicks);
        div()
            .id("flex-col-host")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .child(div().w_full().h(px(38.0)).flex_shrink_0().child("Titlebar"))
            .child(
                div()
                    .flex_1()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .id("underlying-action-btn")
                            .debug_selector(|| "underlying-action-btn".to_string())
                            .w(px(120.0))
                            .h(px(32.0))
                            .on_click(move |_, _, _| {
                                clicks.set(clicks.get() + 1);
                            })
                            .child("Click Me"),
                    ),
            )
            .child(OverlayLayer::new(self.overlay_state.clone()))
    }
}

#[gpui::test]
fn test_overlay_layer_in_flex_col_host_centers_dialog_and_allows_toast_passthrough(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        crate::init(cx);
        let mut theme = OrbitTheme::dark();
        theme.motion.animations = MotionPreference::Off;
        crate::set_theme(theme, cx);
    });

    let button_clicks = Rc::new(Cell::new(0usize));
    let clicks_for_host = Rc::clone(&button_clicks);
    let (_host, visual_cx) = cx.add_window_view(|window, cx| {
        let overlay_state = OverlayState::attach(window, cx);
        let _overlay_obs = cx.observe(&overlay_state, |_, _, cx| cx.notify());
        FlexColOverlayHost {
            overlay_state,
            _overlay_obs,
            button_clicks: clicks_for_host,
        }
    });

    let viewport = visual_cx.update(|window, cx| {
        window.open_dialog(cx, |dialog: Dialog, _window, _cx| {
            dialog
                .centered()
                .width(px(400.0))
                .p_0()
                .child(div().w_full().h(px(240.0)).child("Centered Settings"))
        });
        let _ = window.draw(cx);
        window.viewport_size()
    });

    let Some(backdrop) = visual_cx.debug_bounds("orbit-dialog-backdrop-1") else {
        panic!("expected orbit-dialog-backdrop-1 bounds");
    };
    let Some(panel) = visual_cx.debug_bounds("orbit-dialog-panel-1") else {
        panic!("expected orbit-dialog-panel-1 bounds");
    };

    assert!(f32::from(backdrop.origin.x).abs() <= 1.0);
    assert!(f32::from(backdrop.origin.y).abs() <= 1.0);
    assert!((f32::from(backdrop.size.width) - f32::from(viewport.width)).abs() <= 1.0);
    assert!((f32::from(backdrop.size.height) - f32::from(viewport.height)).abs() <= 1.0);

    let panel_center = panel.center();
    let expected_cx = f32::from(viewport.width) * 0.5;
    let expected_cy = f32::from(viewport.height) * 0.5;
    assert!(
        (f32::from(panel_center.x) - expected_cx).abs() <= 2.0,
        "panel center X {} should match viewport center {}",
        f32::from(panel_center.x),
        expected_cx
    );
    assert!(
        (f32::from(panel_center.y) - expected_cy).abs() <= 2.0,
        "panel center Y {} should match viewport center {} (not pushed to bottom)",
        f32::from(panel_center.y),
        expected_cy
    );

    // Dismiss dialog and push a toast: underlying button clicks must pass through OverlayLayer.
    visual_cx.update(|window, cx| {
        window.close_dialog(cx);
        window.push_toast(Toast::new("Saved").autohide(false), cx);
        let _ = window.draw(cx);
    });
    let Some(btn_bounds) = visual_cx.debug_bounds("underlying-action-btn") else {
        panic!("expected underlying-action-btn bounds");
    };
    visual_cx.simulate_click(btn_bounds.center(), gpui::Modifiers::default());
    visual_cx.run_until_parked();
    assert_eq!(button_clicks.get(), 1);
}

#[gpui::test]
fn test_settings_layout_in_closable_dialog_aligns_reset_and_close_without_overlap(
    cx: &mut TestAppContext,
) {
    cx.update(|cx| {
        crate::init(cx);
        let mut theme = OrbitTheme::dark();
        theme.motion.animations = MotionPreference::Off;
        crate::set_theme(theme, cx);
    });

    let modified = Rc::new(Cell::new(true));
    let (_root, visual_cx) = cx.add_window_view(|window, cx| {
        let content = cx.new(|_| gpui::Empty);
        OverlayRoot::new(content, window, cx)
    });

    let modified_for_dialog = Rc::clone(&modified);
    visual_cx.update(|window, cx| {
        window.open_dialog(cx, move |dialog: Dialog, _window, _cx| {
            let get_flag = Rc::clone(&modified_for_dialog);
            let set_flag = Rc::clone(&modified_for_dialog);
            let general = SettingsPage::new("General")
                .default_open(true)
                .resettable(true)
                .group(
                    SettingsGroup::new().title("Basics").item(
                        SettingsItem::new(
                            "Enable Auto Updates",
                            SettingsField::switch(
                                move |_| get_flag.get(),
                                move |val, _| set_flag.set(val),
                            )
                            .default_value(false),
                        ),
                    ),
                );

            dialog
                .centered()
                .width(px(820.0))
                .p_0()
                .gap_0()
                .child(
                    div().w_full().h(px(520.0)).child(
                        SettingsLayout::new("modal-settings")
                            .in_closable_dialog(true)
                            .pages([general]),
                    ),
                )
        });
        let _ = window.draw(cx);
    });

    let Some(reset) = visual_cx.debug_bounds("reset") else {
        panic!("expected reset button bounds in modified closable settings dialog");
    };
    let Some(close) = visual_cx.debug_bounds("orbit-dialog-close-1") else {
        panic!("expected orbit-dialog-close-1 bounds");
    };
    assert!(
        visual_cx
            .debug_bounds("orbit-settings-page-header")
            .is_some(),
        "expected orbit-settings-page-header debug selector"
    );

    let y_delta = (f32::from(reset.center().y) - f32::from(close.center().y)).abs();
    assert!(
        y_delta <= 2.0,
        "reset center Y ({}) should align with close center Y ({}) within 2px (delta={y_delta})",
        f32::from(reset.center().y),
        f32::from(close.center().y)
    );
    assert!(
        f32::from(reset.right()) <= f32::from(close.left()) - 8.0,
        "reset right ({}) must clear close left ({}) by at least 8px",
        f32::from(reset.right()),
        f32::from(close.left())
    );
}
