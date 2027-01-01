use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{Modifiers, SharedString, TestAppContext, prelude::*, px};

use super::{Slider, SliderVariant, normalize_slider_position};
use crate::components::badge::{BadgeVariant, StatusTone, resolve_badge_style};
use crate::components::button::{ButtonVariant, resolve_button_style};
use crate::components::input::resolve_input_style;
use crate::components::segmented::{SegmentOption, SegmentedControl};
use crate::components::setting_row::SettingRow;
use crate::components::switch::Switch;
use crate::theme::{GlassBorderStyle, GlassConfig, OrbitTheme};

#[test]
fn test_normalize_slider_position_clamps_and_handles_edge_inputs() {
    assert_eq!(normalize_slider_position(10.0, 10.0, 200.0, 10.0), 0.0);
    assert_eq!(normalize_slider_position(210.0, 10.0, 200.0, 10.0), 1.0);
    assert!((normalize_slider_position(110.0, 10.0, 200.0, 10.0) - 0.5).abs() < 1e-5);
    assert_eq!(normalize_slider_position(-50.0, 10.0, 200.0, 10.0), 0.0);
    assert_eq!(normalize_slider_position(999.0, 10.0, 200.0, 10.0), 1.0);
    assert_eq!(normalize_slider_position(f32::NAN, 10.0, 200.0, 10.0), 0.0);
    assert_eq!(normalize_slider_position(50.0, 10.0, 0.0, 10.0), 0.0);
}

#[gpui::test]
fn test_switch_and_slider_render_and_fire_callbacks(cx: &mut TestAppContext) {
    cx.update(crate::init);

    let toggled = Rc::new(Cell::new(false));
    let toggled_ref = Rc::clone(&toggled);
    let slider_val = Rc::new(Cell::new(0.4_f32));
    let slider_ref = Rc::clone(&slider_val);

    struct Host {
        toggled: Rc<Cell<bool>>,
        slider_val: Rc<Cell<f32>>,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            let t = Rc::clone(&self.toggled);
            let s = Rc::clone(&self.slider_val);
            gpui::div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(12.0))
                .p(px(16.0))
                .child(
                    gpui::div()
                        .debug_selector(|| "test-switch".to_string())
                        .child(Switch::new("sw", t.get()).on_toggle(move |&next, _w, _cx| {
                            t.set(next);
                        })),
                )
                .child(
                    gpui::div()
                        .debug_selector(|| "test-slider-capsule".to_string())
                        .child(
                            Slider::new("sl-cap", s.get())
                                .variant(SliderVariant::Capsule)
                                .width(px(160.0))
                                .on_change(move |&v, _w, _cx| s.set(v)),
                        ),
                )
                .child(
                    Slider::new("sl-knob", 0.25)
                        .variant(SliderVariant::Knob)
                        .width(px(200.0)),
                )
        }
    }

    let (_view, cx) = cx.add_window_view(|_window, _cx| Host {
        toggled: toggled_ref,
        slider_val: slider_ref,
    });
    cx.run_until_parked();

    let Some(sw_bounds) = cx.debug_bounds("test-switch") else {
        panic!("missing test-switch bounds");
    };
    cx.simulate_click(sw_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert!(toggled.get());

    let Some(sl_bounds) = cx.debug_bounds("test-slider-capsule") else {
        panic!("missing test-slider-capsule bounds");
    };
    cx.simulate_click(sl_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert!((slider_val.get() - 0.5).abs() < 0.1);
}

#[test]
fn test_glass_config_adapts_button_badge_and_input_uniformly() {
    let base = OrbitTheme::dark();
    let glass_off = base.with_glass_config(GlassConfig {
        tint: 0.25,
        shadows: 0.4,
        round_corners: 0.85,
        border: GlassBorderStyle::Off,
    });
    let glass_clearer = glass_off.with_glass_config(GlassConfig {
        border: GlassBorderStyle::Clearer,
        ..glass_off.glass_config
    });

    // Control radius scales smoothly with GlassConfig::round_corners.
    assert!(glass_off.control_radius() > base.control_radius());

    // Secondary button uses translucent glass fill and honors border style.
    let glass_btn = resolve_button_style(ButtonVariant::Secondary, false, false, &glass_off);
    let clearer_btn = resolve_button_style(ButtonVariant::Secondary, false, false, &glass_clearer);
    assert!(glass_btn.bg.a > 0.0 && glass_btn.bg.a < 0.3);
    assert_eq!(glass_btn.border.a, 0.0);
    assert!(clearer_btn.border.a > 0.15);

    // Soft badge hides border when GlassBorderStyle::Off and restores it when Clearer.
    let glass_badge = resolve_badge_style(StatusTone::Info, BadgeVariant::Soft, &glass_off);
    let clearer_badge = resolve_badge_style(StatusTone::Info, BadgeVariant::Soft, &glass_clearer);
    assert!(glass_badge.border_color.is_none());
    assert!(clearer_badge.border_color.is_some());

    // Unfocused glass input uses translucent fill and respects GlassBorderStyle.
    let glass_input = resolve_input_style(false, false, &glass_off);
    let focused_input = resolve_input_style(true, false, &glass_off);
    assert!(glass_input.bg.a < 0.2);
    assert_eq!(glass_input.border_color.a, 0.0);
    assert_eq!(focused_input.border_color, glass_off.accent.accent);
}

#[gpui::test]
fn test_segmented_control_and_setting_row_render_and_select(cx: &mut TestAppContext) {
    cx.update(crate::init);

    let selected = Rc::new(RefCell::new(SharedString::from("a")));
    let selected_ref = Rc::clone(&selected);

    struct Host {
        selected: Rc<RefCell<SharedString>>,
    }

    impl Render for Host {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            let current = self.selected.borrow().clone();
            let sel_cb = Rc::clone(&self.selected);
            gpui::div().p(px(16.0)).child(
                SettingRow::new("Mode")
                    .subtitle("Shared across glass and Noir themes")
                    .control(
                        SegmentedControl::new(
                            "test-seg",
                            current,
                            [
                                SegmentOption::new("a", "Alpha"),
                                SegmentOption::new("b", "Beta"),
                            ],
                        )
                        .item_width(px(80.0))
                        .indicator_progress(0.0)
                        .on_select(move |id, _w, _cx| {
                            *sel_cb.borrow_mut() = id.clone();
                        }),
                    ),
            )
        }
    }

    let (_view, cx) = cx.add_window_view(|_window, _cx| Host {
        selected: selected_ref,
    });
    cx.run_until_parked();

    let Some(beta_bounds) = cx.debug_bounds("test-seg-b") else {
        panic!("missing test-seg-b bounds");
    };
    cx.simulate_click(beta_bounds.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(selected.borrow().as_ref(), "b");
}
