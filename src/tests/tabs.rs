use std::sync::Arc;
use std::sync::Mutex;

use gpui::{Modifiers, SharedString, TestAppContext};

use super::*;
use crate::theme::OrbitTheme;

#[test]
fn test_resolve_tab_style_active_inactive_disabled_across_variants() {
    for theme in [OrbitTheme::dark(), OrbitTheme::light()] {
        let underline_active = resolve_tab_style(true, false, TabVariant::Underline, &theme);
        assert_eq!(underline_active.indicator_color, Some(theme.accent.accent));
        assert_eq!(underline_active.fg, theme.text.primary);
        assert_eq!(underline_active.border_color, None);

        let underline_inactive = resolve_tab_style(false, false, TabVariant::Underline, &theme);
        assert_eq!(underline_inactive.indicator_color, None);
        assert_eq!(underline_inactive.fg, theme.text.muted);
        assert!(underline_inactive.hover_bg.a > 0.0);

        let seg_active = resolve_tab_style(true, false, TabVariant::Segmented, &theme);
        assert!(seg_active.bg.a > 0.0 && seg_active.bg.a < 1.0);
        assert_eq!(seg_active.border_color, None);
        assert_eq!(seg_active.fg, theme.text.primary);
        assert_eq!(seg_active.indicator_color, None);

        let bordered = theme.with_glass_config(crate::theme::GlassConfig {
            border: crate::theme::GlassBorderStyle::Normal,
            ..theme.glass_config
        });
        let seg_active_bordered = resolve_tab_style(true, false, TabVariant::Segmented, &bordered);
        assert_eq!(
            seg_active_bordered.border_color,
            Some(bordered.control_border())
        );

        let seg_inactive = resolve_tab_style(false, false, TabVariant::Segmented, &theme);
        assert_eq!(seg_inactive.border_color, None);
        assert_eq!(seg_inactive.fg, theme.text.muted);
        assert!(seg_inactive.hover_bg.a > 0.0);

        for variant in [TabVariant::Underline, TabVariant::Segmented] {
            for is_active in [false, true] {
                let disabled = resolve_tab_style(is_active, true, variant, &theme);
                assert_eq!(disabled.fg, theme.text.disabled);
                assert_eq!(disabled.hover_bg, disabled.bg);
                assert_eq!(disabled.indicator_color, None);
            }
        }
    }
}

#[gpui::test]
fn test_tabs_render_underline_and_segmented_with_badges_and_disabled(cx: &mut TestAppContext) {
    struct TabsHarness {
        active_id: Arc<Mutex<SharedString>>,
    }

    impl gpui::Render for TabsHarness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let current = self
                .active_id
                .lock()
                .map(|g| g.clone())
                .unwrap_or_else(|_| SharedString::from("events"));
            let on_select_u = Arc::clone(&self.active_id);
            let on_select_s = Arc::clone(&self.active_id);

            let items = vec![
                TabItem::new("events", "Events").badge("12"),
                TabItem::new("yaml", "YAML").tooltip("Raw resource manifest"),
                TabItem::new("shell", "Exec").disabled(true),
            ];

            gpui::div()
                .size_full()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    Tabs::new("underline-tabs")
                        .variant(TabVariant::Underline)
                        .items(items.clone())
                        .active_id(current.clone())
                        .on_select(move |id, _, _| {
                            if let Ok(mut guard) = on_select_u.lock() {
                                *guard = id.clone();
                            }
                        }),
                )
                .child(
                    Tabs::new("segmented-tabs")
                        .variant(TabVariant::Segmented)
                        .items(items)
                        .active_id(current)
                        .on_select(move |id, _, _| {
                            if let Ok(mut guard) = on_select_s.lock() {
                                *guard = id.clone();
                            }
                        }),
                )
        }
    }

    let active_id = Arc::new(Mutex::new(SharedString::from("events")));
    cx.update(crate::init);
    let (_view, cx) = cx.add_window_view(|_window, _cx| TabsHarness {
        active_id: Arc::clone(&active_id),
    });

    let Some(yaml_bounds) = cx.debug_bounds("orbit-tab-yaml") else {
        panic!("missing bounds for orbit-tab-yaml");
    };
    cx.simulate_click(yaml_bounds.center(), Modifiers::default());
    assert_eq!(
        active_id.lock().map(|g| g.to_string()).unwrap_or_default(),
        "yaml"
    );

    // Clicking disabled tab must not change selection.
    let Some(shell_bounds) = cx.debug_bounds("orbit-tab-shell") else {
        panic!("missing bounds for orbit-tab-shell");
    };
    cx.simulate_click(shell_bounds.center(), Modifiers::default());
    assert_eq!(
        active_id.lock().map(|g| g.to_string()).unwrap_or_default(),
        "yaml"
    );
}
