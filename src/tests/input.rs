use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use gpui::{Entity, Modifiers, TestAppContext};

use super::*;
use crate::theme::OrbitTheme;

#[test]
fn test_resolve_input_style_unfocused_focused_and_disabled() {
    for theme in [OrbitTheme::dark(), OrbitTheme::light()] {
        let unfocused = resolve_input_style(false, false, &theme);
        assert_eq!(unfocused.bg, theme.surface.bg_input);
        assert_eq!(unfocused.border_color, theme.border.input);
        assert_eq!(unfocused.border_width, theme.border_width.hairline);
        assert_eq!(unfocused.text_color, theme.text.primary);

        let focused = resolve_input_style(true, false, &theme);
        assert_eq!(focused.bg, theme.surface.bg_input);
        assert_eq!(focused.border_color, theme.accent.accent);
        assert_eq!(focused.border_width, theme.border_width.focus);
        assert_eq!(focused.text_color, theme.text.primary);

        let disabled_unfocused = resolve_input_style(false, true, &theme);
        let disabled_focused = resolve_input_style(true, true, &theme);
        assert_eq!(disabled_unfocused, disabled_focused);
        assert_eq!(disabled_unfocused.bg, theme.surface.bg_panel);
        assert_eq!(disabled_unfocused.text_color, theme.text.disabled);
        assert_eq!(disabled_unfocused.border_color, theme.border.subtle);
        assert_eq!(disabled_unfocused.border_width, theme.border_width.hairline);
    }
}

#[gpui::test]
fn test_input_typing_focus_and_clear_lifecycle(cx: &mut TestAppContext) {
    struct InputHarness {
        state: Entity<InputState>,
        clear_count: Arc<AtomicUsize>,
    }

    impl gpui::Render for InputHarness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let clear_count = Arc::clone(&self.clear_count);
            gpui::div().size_full().child(
                Input::new("pods-filter", &self.state)
                    .size(InputSize::Sm)
                    .clearable(true)
                    .prefix_text("ns:")
                    .on_clear(move |_window, _cx| {
                        clear_count.fetch_add(1, Ordering::SeqCst);
                    }),
            )
        }
    }

    let clear_count = Arc::new(AtomicUsize::new(0));
    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let state = create_input_state("Filter pods...", window, cx);
        InputHarness {
            state,
            clear_count: Arc::clone(&clear_count),
        }
    });

    let state = cx.read(|cx| view.read(cx).state.clone());
    cx.update(|window, cx| {
        focus_input(&state, window, cx);
        assert!(input_focus_handle(&state, cx).is_focused(window));
    });

    cx.simulate_keystrokes("n g i n x");
    assert_eq!(cx.read(|cx| state.read(cx).value().clone()), "nginx");

    cx.simulate_keystrokes("backspace");
    assert_eq!(cx.read(|cx| state.read(cx).value().clone()), "ngin");

    cx.update(|window, cx| {
        clear_input(&state, window, cx);
    });
    assert_eq!(cx.read(|cx| state.read(cx).value().clone()), "");

    // Also verify clicking the rendered clear button resets the input and calls on_clear.
    cx.simulate_keystrokes("c o r e d n s");
    let _ = cx.refresh();
    assert_eq!(cx.read(|cx| state.read(cx).value().clone()), "coredns");
    let Some(clear_bounds) = cx.debug_bounds("orbit-input-clear") else {
        panic!("missing bounds for orbit-input-clear");
    };
    cx.simulate_click(clear_bounds.center(), Modifiers::default());
    assert_eq!(cx.read(|cx| state.read(cx).value().clone()), "");
    assert_eq!(clear_count.load(Ordering::SeqCst), 1);
}

#[gpui::test]
fn test_search_input_defaults_clearable_and_renders_with_shortcut(cx: &mut TestAppContext) {
    struct SearchHarness {
        state: Entity<InputState>,
    }

    impl gpui::Render for SearchHarness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let search = SearchInput::new("search", &self.state).shortcut_hint("/");
            assert!(search.is_clearable());
            assert_eq!(search.shortcut(), Some("/"));
            gpui::div().size_full().child(search)
        }
    }

    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let state = create_input_state("Search resources...", window, cx);
        SearchHarness { state }
    });

    let _ = cx.refresh();

    let state = cx.read(|cx| view.read(cx).state.clone());
    cx.update(|window, cx| {
        focus_input(&state, window, cx);
    });
    cx.simulate_keystrokes("i n g r e s s");
    let _ = cx.refresh();
    assert_eq!(cx.read(|cx| state.read(cx).value().clone()), "ingress");
}
