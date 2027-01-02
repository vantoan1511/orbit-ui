use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Anchor, Bounds, ClipboardItem, DismissEvent, Entity, EntityInputHandler, Focusable,
    SharedString, TestAppContext, div, point, prelude::*, px, size,
};

use crate::{
    CommandGroup, CommandIndexPath, CommandItem, CommandList, CommandState, DropdownMenu, Input,
    InputEvent, InputState, MenuItem, MotionConfig, MotionPreference, MotionSpeed, NumberInput,
    NumberInputEvent, OrbitTheme, OverlayPhase, Popover, PopoverState, PopupMenu, Select,
    SelectEvent, SelectState, SpringCharacter, StepAction, focus_input,
    resolve_popover_anchor_position, resolve_popover_motion_offset,
};

#[gpui::test]
fn test_text_input_ime_cursor_selection_clipboard_undo_redo_and_events(cx: &mut TestAppContext) {
    struct Harness {
        state: Entity<InputState>,
    }

    impl gpui::Render for Harness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            div()
                .size_full()
                .child(Input::new("ime-input", &self.state).mask_toggle(true))
        }
    }

    let change_count = Rc::new(Cell::new(0usize));
    let enter_shift = Rc::new(Cell::new(None::<bool>));

    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let state = cx.new(|cx| InputState::new(window, cx).placeholder("Type here"));
        let change_cb = Rc::clone(&change_count);
        let enter_cb = Rc::clone(&enter_shift);
        cx.subscribe_in(&state, window, move |_this, _state, ev: &InputEvent, _w, _cx| {
            match ev {
                InputEvent::Change => change_cb.set(change_cb.get() + 1),
                InputEvent::PressEnter { shift, .. } => enter_cb.set(Some(*shift)),
                InputEvent::Focus | InputEvent::Blur => {}
            }
        })
        .detach();
        Harness { state }
    });

    let state = cx.read(|cx| view.read(cx).state.clone());
    cx.update(|window, cx| {
        focus_input(&state, window, cx);
    });
    let _ = cx.refresh();

    // IME replace_text_in_range insertion
    cx.update(|window, cx| {
        state.update(cx, |input, cx| {
            input.replace_text_in_range(None, "pods", window, cx);
        });
    });
    assert_eq!(cx.read(|cx| state.read(cx).value().as_ref().to_string()), "pods");
    assert!(change_count.get() >= 1);

    // Move left + insert in middle
    cx.simulate_keystrokes("left");
    cx.update(|window, cx| {
        state.update(cx, |input, cx| {
            input.replace_text_in_range(None, "X", window, cx);
        });
    });
    assert_eq!(cx.read(|cx| state.read(cx).value().as_ref().to_string()), "podXs");

    // Undo and redo
    cx.update(|window, cx| {
        state.update(cx, |input, cx| input.undo(window, cx));
    });
    assert_eq!(cx.read(|cx| state.read(cx).value().as_ref().to_string()), "pods");
    cx.update(|window, cx| {
        state.update(cx, |input, cx| input.redo(window, cx));
    });
    assert_eq!(cx.read(|cx| state.read(cx).value().as_ref().to_string()), "podXs");

    // Select all + replace via IME
    cx.update(|window, cx| {
        state.update(cx, |input, cx| {
            input.select_all(window, cx);
            input.replace_text_in_range(None, "redis:7", window, cx);
        });
    });
    assert_eq!(
        cx.read(|cx| state.read(cx).value().as_ref().to_string()),
        "redis:7"
    );

    // Clipboard copy / paste (also check masked blocks copy)
    cx.update(|window, cx| {
        state.update(cx, |input, cx| {
            input.select_all(window, cx);
        });
    });
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-c"
    } else {
        "ctrl-c"
    });
    let copied = cx.read(|cx| cx.read_from_clipboard().and_then(|c| c.text()));
    assert_eq!(copied.as_deref(), Some("redis:7"));

    cx.update(|_window, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string("nginx:1.27".to_string()));
    });
    cx.simulate_keystrokes(if cfg!(target_os = "macos") {
        "cmd-v"
    } else {
        "ctrl-v"
    });
    assert_eq!(
        cx.read(|cx| state.read(cx).value().as_ref().to_string()),
        "nginx:1.27"
    );

    // PressEnter emits shift flag
    cx.simulate_keystrokes("shift-enter");
    assert_eq!(enter_shift.get(), Some(true));
}

#[gpui::test]
fn test_number_input_up_down_steps(cx: &mut TestAppContext) {
    struct Harness {
        state: Entity<InputState>,
    }

    impl gpui::Render for Harness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            div().size_full().child(NumberInput::new(&self.state).small())
        }
    }

    let steps = Rc::new(std::cell::RefCell::new(Vec::<StepAction>::new()));
    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let state = cx.new(|cx| InputState::new(window, cx).default_value("3"));
        let steps_cb = Rc::clone(&steps);
        cx.subscribe_in(
            &state,
            window,
            move |_this, _state, ev: &NumberInputEvent, _w, _cx| {
                let NumberInputEvent::Step(action) = *ev;
                steps_cb.borrow_mut().push(action);
            },
        )
        .detach();
        Harness { state }
    });

    let state = cx.read(|cx| view.read(cx).state.clone());
    cx.update(|window, cx| focus_input(&state, window, cx));
    let _ = cx.refresh();

    cx.simulate_keystrokes("up down");
    assert_eq!(
        steps.borrow().as_slice(),
        &[StepAction::Increment, StepAction::Decrement]
    );
}

#[gpui::test]
fn test_popup_menu_keyboard_navigation_skips_disabled_and_dismisses(cx: &mut TestAppContext) {
    struct Harness {
        menu: Entity<PopupMenu>,
    }

    impl gpui::Render for Harness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            div().size_full().child(self.menu.clone())
        }
    }

    let activated = Rc::new(Cell::new(0u32));
    let dismissed = Rc::new(Cell::new(false));
    let act1 = Rc::clone(&activated);
    let act2 = Rc::clone(&activated);
    let dis_cb = Rc::clone(&dismissed);

    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let menu = PopupMenu::build(window, cx, move |menu, _w, _cx| {
            menu.label("SECTION")
                .item(MenuItem::new("First").on_click(move |_, _| act1.set(1)))
                .separator()
                .item(MenuItem::new("Disabled").disabled(true))
                .item(MenuItem::new("Last").on_click(move |_, _| act2.set(4)))
        });
        cx.subscribe(&menu, move |_this, _menu, _: &DismissEvent, _cx| {
            dis_cb.set(true);
        })
        .detach();
        Harness { menu }
    });

    cx.update(|window, cx| {
        view.read(cx).menu.focus_handle(cx).focus(window, cx);
    });
    let _ = cx.refresh();

    // Down -> First, Down -> Last (skips separator & disabled), Down -> First, Up -> Last, Enter -> activates Last
    cx.simulate_keystrokes("down down down up enter");
    assert_eq!(activated.get(), 4);
    assert!(dismissed.get());
}

#[gpui::test]
fn test_select_state_filtering_set_items_and_confirm(cx: &mut TestAppContext) {
    struct Harness {
        select: Entity<SelectState>,
    }

    impl gpui::Render for Harness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            div().size_full().child(Select::new(&self.select).small())
        }
    }

    let confirmed = Rc::new(std::cell::RefCell::new(None::<SharedString>));
    let confirmed_cb = Rc::clone(&confirmed);

    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let items = vec![
            SharedString::from("default"),
            SharedString::from("staging"),
            SharedString::from("production"),
        ];
        let select = cx.new(|cx| SelectState::new(items, Some(1), window, cx).searchable(true));
        cx.subscribe_in(
            &select,
            window,
            move |_this, _sel, ev: &SelectEvent, _w, _cx| {
                if let SelectEvent::Confirm(Some(val)) = ev {
                    *confirmed_cb.borrow_mut() = Some(val.clone());
                }
            },
        )
        .detach();
        Harness { select }
    });

    let select = cx.read(|cx| view.read(cx).select.clone());
    assert_eq!(
        cx.read(|cx| select.read(cx).selected_value().cloned()),
        Some(SharedString::from("staging"))
    );

    // Updating items preserves existing selection if still present
    cx.update(|window, cx| {
        select.update(cx, |s, cx| {
            s.set_items(
                vec![
                    SharedString::from("canary"),
                    SharedString::from("staging"),
                ],
                window,
                cx,
            );
        });
    });
    assert_eq!(
        cx.read(|cx| select.read(cx).selected_value().cloned()),
        Some(SharedString::from("staging"))
    );

    // Confirming an index updates selection and emits SelectEvent::Confirm
    cx.update(|window, cx| {
        select.update(cx, |s, cx| s.confirm_index(0, window, cx));
    });
    assert_eq!(
        cx.read(|cx| select.read(cx).selected_value().cloned()),
        Some(SharedString::from("canary"))
    );
    assert_eq!(confirmed.borrow().as_ref(), Some(&SharedString::from("canary")));
}

#[gpui::test]
fn test_command_list_filters_queries_and_resolves_index_path(cx: &mut TestAppContext) {
    struct Harness {
        state: Entity<CommandState>,
        confirmed: Rc<Cell<Option<CommandIndexPath>>>,
    }

    impl gpui::Render for Harness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let confirmed = Rc::clone(&self.confirmed);
            div().size_full().child(
                CommandList::new(&self.state)
                    .placeholder("Filter views...")
                    .group(
                        CommandGroup::new()
                            .label("Workloads")
                            .item(CommandItem::new().label("Pods").keywords(["core", "pods"]))
                            .item(
                                CommandItem::new()
                                    .label("Deployments")
                                    .keywords(["apps", "deploy"]),
                            ),
                    )
                    .group(
                        CommandGroup::new()
                            .label("Network")
                            .item(CommandItem::new().label("Services")),
                    )
                    .on_confirm(move |path, _w, _cx| confirmed.set(Some(path))),
            )
        }
    }

    let confirmed = Rc::new(Cell::new(None::<CommandIndexPath>));
    cx.update(crate::init);
    let (view, cx) = cx.add_window_view(|window, cx| {
        let state = cx.new(|cx| CommandState::new(window, cx));
        Harness {
            state,
            confirmed: Rc::clone(&confirmed),
        }
    });

    let _ = cx.refresh();
    let state = cx.read(|cx| view.read(cx).state.clone());
    assert_eq!(cx.read(|cx| state.read(cx).matched_count()), 3);

    cx.update(|window, cx| {
        state.update(cx, |cmd, cx| cmd.set_query("deploy", window, cx));
    });
    assert_eq!(cx.read(|cx| state.read(cx).matched_count()), 1);
    assert_eq!(
        cx.read(|cx| state.read(cx).selected_path()),
        Some(CommandIndexPath::new(0, 1))
    );

    cx.update(|window, cx| {
        state.update(cx, |cmd, cx| cmd.focus(window, cx));
    });
    cx.simulate_keystrokes("enter");
    assert_eq!(confirmed.get(), Some(CommandIndexPath::new(0, 1)));
}

#[test]
fn test_popover_anchor_position_calculations() {
    let bounds = Bounds::new(point(px(100.0), px(50.0)), size(px(80.0), px(30.0)));
    assert_eq!(
        resolve_popover_anchor_position(bounds, Anchor::TopLeft),
        point(px(100.0), px(84.0))
    );
    assert_eq!(
        resolve_popover_anchor_position(bounds, Anchor::TopRight),
        point(px(180.0), px(84.0))
    );
    assert_eq!(
        resolve_popover_anchor_position(bounds, Anchor::BottomLeft),
        point(px(100.0), px(46.0))
    );
    assert_eq!(
        resolve_popover_anchor_position(bounds, Anchor::BottomRight),
        point(px(180.0), px(46.0))
    );

    // Smoke-check builder ergonomics
    let _popover = Popover::new("smoke-popover")
        .anchor(Anchor::TopRight)
        .open(false)
        .overlay_closable(true)
        .p_1();
}

#[test]
fn test_popover_motion_offset_direction_matches_anchor() {
    assert_eq!(
        resolve_popover_motion_offset(Anchor::TopLeft, 0.0),
        point(px(0.0), px(-6.0))
    );
    assert_eq!(
        resolve_popover_motion_offset(Anchor::TopCenter, 0.0),
        point(px(0.0), px(-6.0))
    );
    assert_eq!(
        resolve_popover_motion_offset(Anchor::TopRight, 1.0),
        point(px(0.0), px(0.0))
    );
    assert_eq!(
        resolve_popover_motion_offset(Anchor::BottomLeft, 0.0),
        point(px(0.0), px(6.0))
    );
    assert_eq!(
        resolve_popover_motion_offset(Anchor::BottomRight, 1.0),
        point(px(0.0), px(0.0))
    );
    assert_eq!(
        resolve_popover_motion_offset(Anchor::LeftCenter, 0.0),
        point(px(-6.0), px(0.0))
    );
    assert_eq!(
        resolve_popover_motion_offset(Anchor::RightCenter, 0.0),
        point(px(6.0), px(0.0))
    );
    assert_eq!(
        resolve_popover_motion_offset(Anchor::RightCenter, 1.0),
        point(px(0.0), px(0.0))
    );
}

#[gpui::test]
fn test_popover_spring_exit_blocks_duplicate_dismiss_reopens_mid_exit_and_restores_focus(
    cx: &mut TestAppContext,
) {
    struct Harness {
        host_focus: gpui::FocusHandle,
        captured_state: Rc<std::cell::RefCell<Option<Entity<PopoverState>>>>,
        open_changes: Rc<std::cell::RefCell<Vec<bool>>>,
    }

    impl gpui::Render for Harness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let captured = Rc::clone(&self.captured_state);
            let changes = Rc::clone(&self.open_changes);
            div()
                .id("popover-harness")
                .track_focus(&self.host_focus)
                .size_full()
                .child(
                    Popover::new("spring-popover")
                        .anchor(Anchor::TopLeft)
                        .trigger(
                            div()
                                .id("popover-trigger")
                                .debug_selector(|| "popover-trigger".to_string())
                                .w(px(100.0))
                                .h(px(30.0))
                                .child("Open"),
                        )
                        .on_open_change(move |open, _, _| {
                            changes.borrow_mut().push(*open);
                        })
                        .content(move |state, _w, _cx| {
                            *captured.borrow_mut() = Some(state.clone());
                            div()
                                .id("popover-body")
                                .debug_selector(|| "popover-body".to_string())
                                .w(px(160.0))
                                .h(px(80.0))
                                .child("Content")
                                .into_any_element()
                        }),
                )
        }
    }

    cx.update(|cx| {
        crate::init(cx);
        let theme = OrbitTheme::dark().with_motion_config(MotionConfig {
            animations: MotionPreference::On,
            character: SpringCharacter::Springy,
            speed: MotionSpeed::Snappy,
        });
        crate::set_theme(theme, cx);
    });

    let captured_state: Rc<std::cell::RefCell<Option<Entity<PopoverState>>>> =
        Rc::new(std::cell::RefCell::new(None));
    let open_changes: Rc<std::cell::RefCell<Vec<bool>>> = Rc::new(std::cell::RefCell::new(Vec::new()));
    let cap_init = Rc::clone(&captured_state);
    let chg_init = Rc::clone(&open_changes);

    let (view, visual_cx) = cx.add_window_view(|_window, cx| Harness {
        host_focus: cx.focus_handle(),
        captured_state: cap_init,
        open_changes: chg_init,
    });

    let host_focus = visual_cx.read(|cx| view.read(cx).host_focus.clone());
    visual_cx.update(|window, cx| {
        window.focus(&host_focus, cx);
        let _ = window.draw(cx);
        assert!(host_focus.is_focused(window));
    });

    let Some(trigger_bounds) = visual_cx.debug_bounds("popover-trigger") else {
        panic!("expected popover-trigger bounds");
    };
    visual_cx.simulate_click(trigger_bounds.center(), gpui::Modifiers::default());
    visual_cx.run_until_parked();

    for _ in 0..40 {
        visual_cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        std::thread::sleep(Duration::from_millis(2));
    }

    let Some(state) = captured_state.borrow().clone() else {
        panic!("expected PopoverState to be captured");
    };
    visual_cx.update(|window, cx| {
        assert!(state.read(cx).is_open());
        assert!(state.read(cx).is_mounted());
        // Focus inside popover panel so unmount must restore host focus.
        state.focus_handle(cx).focus(window, cx);
        assert!(!host_focus.is_focused(window));
    });

    // Dismiss once -> enters Exiting, logical open is false, still mounted.
    visual_cx.update(|window, cx| {
        state.update(cx, |s, cx| s.dismiss(window, cx));
        assert!(!state.read(cx).is_open());
        assert!(state.read(cx).is_mounted());
        assert_eq!(state.read(cx).phase(), OverlayPhase::Exiting);

        // Duplicate dismiss during Exiting is blocked (no second false event).
        state.update(cx, |s, cx| s.dismiss(window, cx));
        let _ = window.draw(cx);
    });
    assert_eq!(open_changes.borrow().as_slice(), &[true, false]);
    assert!(visual_cx.debug_bounds("popover-body").is_some());

    // Mid-exit re-open via trigger click reverses back to Entering/Open.
    visual_cx.simulate_click(trigger_bounds.center(), gpui::Modifiers::default());
    visual_cx.run_until_parked();
    visual_cx.update(|window, cx| {
        assert!(state.read(cx).is_open());
        assert!(state.read(cx).is_mounted());
        state.focus_handle(cx).focus(window, cx);
        let _ = window.draw(cx);
    });
    assert_eq!(open_changes.borrow().as_slice(), &[true, false, true]);

    // Dismiss again and let exit finish -> unmounts and restores host focus.
    visual_cx.update(|window, cx| {
        state.update(cx, |s, cx| s.dismiss(window, cx));
    });
    for _ in 0..120 {
        visual_cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        if !visual_cx.read(|cx| state.read(cx).is_mounted()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    visual_cx.update(|window, cx| {
        assert!(!state.read(cx).is_mounted());
        assert_eq!(state.read(cx).phase(), OverlayPhase::Closed);
        assert!(
            host_focus.is_focused(window),
            "popover unmount should restore prior host focus"
        );
    });

    // System + OS reduce_motion snaps instantaneously.
    visual_cx.update(|window, cx| {
        cx.set_reduce_motion(true);
        let theme = OrbitTheme::get(cx).with_motion_config(MotionConfig {
            animations: MotionPreference::System,
            character: SpringCharacter::Springy,
            speed: MotionSpeed::Relaxed,
        });
        crate::set_theme(theme, cx);

        state.update(cx, |s, cx| s.set_open(true, window, cx));
        assert_eq!(state.read(cx).phase(), OverlayPhase::Open);
        state.update(cx, |s, cx| s.dismiss(window, cx));
        assert_eq!(state.read(cx).phase(), OverlayPhase::Closed);
        assert!(!state.read(cx).is_mounted());
    });
}

#[gpui::test]
fn test_dropdown_menu_keeps_menu_alive_during_exit_and_cleans_up_on_unmount(
    cx: &mut TestAppContext,
) {
    struct Harness {
        build_count: Rc<Cell<usize>>,
    }

    impl gpui::Render for Harness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            let builds = Rc::clone(&self.build_count);
            div().size_full().child(DropdownMenu::new(
                "spring-dropdown",
                div()
                    .id("dropdown-trigger")
                    .debug_selector(|| "dropdown-trigger".to_string())
                    .w(px(100.0))
                    .h(px(30.0))
                    .child("Menu"),
                move |menu, _w, _cx| {
                    builds.set(builds.get() + 1);
                    menu.item(MenuItem::new("Action"))
                },
            ))
        }
    }

    cx.update(|cx| {
        crate::init(cx);
        let theme = OrbitTheme::dark().with_motion_config(MotionConfig {
            animations: MotionPreference::On,
            character: SpringCharacter::Calm,
            speed: MotionSpeed::Snappy,
        });
        crate::set_theme(theme, cx);
    });

    let build_count = Rc::new(Cell::new(0usize));
    let builds_init = Rc::clone(&build_count);
    let (_view, visual_cx) = cx.add_window_view(|_window, _cx| Harness {
        build_count: builds_init,
    });

    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });
    let Some(trigger_bounds) = visual_cx.debug_bounds("dropdown-trigger") else {
        panic!("expected dropdown-trigger bounds");
    };

    // Open dropdown menu -> built once.
    visual_cx.simulate_click(trigger_bounds.center(), gpui::Modifiers::default());
    visual_cx.run_until_parked();
    for _ in 0..20 {
        visual_cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(build_count.get(), 1);

    // Dismiss via Escape -> enters Exiting, must NOT rebuild menu during exit frames!
    visual_cx.simulate_keystrokes("escape");
    visual_cx.run_until_parked();
    for _ in 0..100 {
        visual_cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        std::thread::sleep(Duration::from_millis(3));
    }
    assert_eq!(
        build_count.get(),
        1,
        "DropdownMenu must keep PopupMenu alive during exit instead of rebuilding it"
    );

    // Opening again after unmount builds a fresh PopupMenu (proving cleanup ran on unmount).
    visual_cx.simulate_click(trigger_bounds.center(), gpui::Modifiers::default());
    visual_cx.run_until_parked();
    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });
    assert_eq!(
        build_count.get(),
        2,
        "DropdownMenu should rebuild fresh menu after previous unmount cleanup"
    );
}

#[gpui::test]
fn test_popup_menu_hover_highlight_tracks_keyboard_skips_disabled_and_fades_on_leave(
    cx: &mut TestAppContext,
) {
    use crate::HoverHighlightPhase;

    cx.update(|cx| {
        crate::init(cx);
        let theme = OrbitTheme::dark().with_motion_config(MotionConfig {
            animations: MotionPreference::On,
            character: SpringCharacter::Calm,
            speed: MotionSpeed::Snappy,
        });
        crate::set_theme(theme, cx);
    });

    let (menu, visual_cx) = cx.add_window_view(|_window, cx| {
        PopupMenu::new(cx)
            .label("Actions")
            .item(MenuItem::new("First"))
            .item(MenuItem::new("Disabled").disabled(true))
            .separator()
            .item(MenuItem::new("Second"))
    });

    visual_cx.update(|window, cx| {
        menu.read(cx).focus_handle(cx).focus(window, cx);
        let _ = window.draw(cx);
    });

    // Keyboard Down selects index 1 ("First"), skipping Label at index 0.
    visual_cx.simulate_keystrokes("down");
    visual_cx.run_until_parked();
    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });

    let (first_rect, pill_on_first) = menu.read_with(visual_cx, |m, cx| {
        let st = m.hover_highlight_state().read(cx);
        (st.measured_rect(1), st.highlight().rect())
    });
    let Some(first_rect) = first_rect else {
        panic!("item 1 measured");
    };
    assert_eq!(menu.read_with(visual_cx, |m, _| m.selected_index()), Some(1));
    assert_eq!(pill_on_first, first_rect);

    // Let fade-in advance so opacity > 0.02, then Down skips disabled (2) & separator (3) -> index 4 ("Second").
    visual_cx.update(|window, cx| {
        for _ in 0..3 {
            let _ = window.draw(cx);
        }
    });
    visual_cx.simulate_keystrokes("down");
    visual_cx.run_until_parked();
    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });

    assert_eq!(menu.read_with(visual_cx, |m, _| m.selected_index()), Some(4));
    let (second_rect, pill_moving) = menu.read_with(visual_cx, |m, cx| {
        let st = m.hover_highlight_state().read(cx);
        (st.measured_rect(4), st.highlight().rect())
    });
    let Some(second_rect) = second_rect else {
        panic!("item 4 measured");
    };
    assert!(second_rect.y > first_rect.y);
    assert!(
        pill_moving.y < second_rect.y,
        "pill should glide toward item 4 rather than jumping instantaneously"
    );

    // Pointer leaving the menu while selection is keyboard-driven must preserve the visible highlight.
    visual_cx.simulate_mouse_move(
        gpui::point(px(600.0), px(600.0)),
        None,
        gpui::Modifiers::default(),
    );
    visual_cx.run_until_parked();
    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });
    let phase_after_kbd_leave = menu.read_with(visual_cx, |m, cx| {
        m.hover_highlight_state().read(cx).highlight().phase()
    });
    assert_eq!(phase_after_kbd_leave, HoverHighlightPhase::Visible);
    assert_eq!(menu.read_with(visual_cx, |m, _| m.selected_index()), Some(4));

    // Clearing hover highlight enters FadingOut cleanly.
    visual_cx.update(|window, cx| {
        let hl = menu.read(cx).hover_highlight_state().clone();
        hl.update(cx, |st, cx| st.clear(cx));
        let _ = window.draw(cx);
    });
    let phase = menu.read_with(visual_cx, |m, cx| {
        m.hover_highlight_state().read(cx).highlight().phase()
    });
    assert_eq!(phase, HoverHighlightPhase::FadingOut);
}

#[gpui::test]
fn test_select_hover_highlight_tracks_selection_inside_scrollable_list_and_resets_on_close(
    cx: &mut TestAppContext,
) {
    use crate::HoverHighlightPhase;

    struct SelectHarness {
        state: Entity<SelectState>,
    }

    impl gpui::Render for SelectHarness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            div()
                .mt(px(40.0))
                .ml(px(40.0))
                .w(px(240.0))
                .child(Select::new(&self.state))
        }
    }

    cx.update(|cx| {
        crate::init(cx);
        let theme = OrbitTheme::dark().with_motion_config(MotionConfig {
            animations: MotionPreference::On,
            character: SpringCharacter::Calm,
            speed: MotionSpeed::Snappy,
        });
        crate::set_theme(theme, cx);
    });

    let (view, visual_cx) = cx.add_window_view(|window, cx| {
        let items = (0..12)
            .map(|i| SharedString::from(format!("Option {i}")))
            .collect();
        let state = cx.new(|cx| SelectState::new(items, Some(2), window, cx).searchable(true));
        SelectHarness { state }
    });

    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });

    // Open Select -> highlight should snap directly to initially selected option 2 (no (0, 0) fly-in).
    let state = view.read_with(visual_cx, |v, _| v.state.clone());
    visual_cx.update(|window, cx| {
        state.update(cx, |s, cx| s.open(window, cx));
        let _ = window.draw(cx);
    });

    let (opt2_rect, opt3_rect, pill_on_open) = state.read_with(visual_cx, |s, cx| {
        let st = s.hover_highlight_state().read(cx);
        (st.measured_rect(2), st.measured_rect(3), st.highlight().rect())
    });
    let Some(opt2_rect) = opt2_rect else {
        panic!("option 2 measured");
    };
    let Some(opt3_rect) = opt3_rect else {
        panic!("option 3 measured");
    };
    assert_eq!(pill_on_open, opt2_rect);
    assert!(opt3_rect.y > opt2_rect.y);

    // Advance fade-in, then press Down -> highlight targets option 3 and glides.
    visual_cx.update(|window, cx| {
        for _ in 0..3 {
            let _ = window.draw(cx);
        }
    });
    visual_cx.simulate_keystrokes("down");
    visual_cx.run_until_parked();
    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });

    let (active_key, pill_mid) = state.read_with(visual_cx, |s, cx| {
        let st = s.hover_highlight_state().read(cx);
        (st.active_key(), st.highlight().rect())
    });
    assert_eq!(active_key, Some(3));
    assert!(pill_mid.y < opt3_rect.y);

    // Close Select -> highlight resets to Hidden with no ghost state.
    visual_cx.update(|window, cx| {
        state.update(cx, |s, cx| s.close(window, cx));
        let _ = window.draw(cx);
    });
    let (phase_closed, key_closed) = state.read_with(visual_cx, |s, cx| {
        let st = s.hover_highlight_state().read(cx);
        (st.highlight().phase(), st.active_key())
    });
    assert_eq!(phase_closed, HoverHighlightPhase::Hidden);
    assert_eq!(key_closed, None);

    // Reopen Select after close -> cleanly re-measures and snaps to option 2 without ghost state.
    visual_cx.update(|window, cx| {
        state.update(cx, |s, cx| s.open(window, cx));
        let _ = window.draw(cx);
    });
    let (reopened_phase, reopened_rect) = state.read_with(visual_cx, |s, cx| {
        let st = s.hover_highlight_state().read(cx);
        (st.highlight().phase(), st.highlight().rect())
    });
    assert_eq!(reopened_phase, HoverHighlightPhase::Visible);
    assert_eq!(reopened_rect, opt2_rect);
}

#[gpui::test]
fn test_command_list_hover_highlight_glides_across_groups_and_fades_when_empty(
    cx: &mut TestAppContext,
) {
    use crate::HoverHighlightPhase;

    struct CommandHarness {
        state: Entity<CommandState>,
    }

    impl gpui::Render for CommandHarness {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            div().mt(px(40.0)).ml(px(40.0)).child(
                CommandList::new(&self.state)
                    .w(px(320.0))
                    .group(
                        CommandGroup::new()
                            .label("Navigation")
                            .item(CommandItem::new().label("Go to Pods")),
                    )
                    .group(
                        CommandGroup::new()
                            .label("Actions")
                            .item(CommandItem::new().label("Restart Deployment")),
                    ),
            )
        }
    }

    cx.update(|cx| {
        crate::init(cx);
        let theme = OrbitTheme::dark().with_motion_config(MotionConfig {
            animations: MotionPreference::On,
            character: SpringCharacter::Calm,
            speed: MotionSpeed::Snappy,
        });
        crate::set_theme(theme, cx);
    });

    let (view, visual_cx) = cx.add_window_view(|window, cx| {
        let state = cx.new(|cx| CommandState::new(window, cx));
        CommandHarness { state }
    });

    let state = view.read_with(visual_cx, |v, _| v.state.clone());
    visual_cx.update(|window, cx| {
        state.update(cx, |s, cx| s.focus(window, cx));
        let _ = window.draw(cx);
    });

    let key_0_0 = 0u64;
    let key_1_0 = 1u64 << 32;
    let (rect_0, rect_1, initial_pill) = state.read_with(visual_cx, |s, cx| {
        let st = s.hover_highlight_state().read(cx);
        (
            st.measured_rect(key_0_0),
            st.measured_rect(key_1_0),
            st.highlight().rect(),
        )
    });
    let Some(rect_0) = rect_0 else {
        panic!("group 0 item 0 measured");
    };
    let Some(rect_1) = rect_1 else {
        panic!("group 1 item 0 measured");
    };
    assert_eq!(initial_pill, rect_0);
    assert!(rect_1.y > rect_0.y);

    // Advance fade-in, then press Down to glide across group header to (1, 0).
    visual_cx.update(|window, cx| {
        for _ in 0..3 {
            let _ = window.draw(cx);
        }
    });
    visual_cx.simulate_keystrokes("down");
    visual_cx.run_until_parked();
    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });

    let (selected_after_down, pill_mid) = state.read_with(visual_cx, |s, cx| {
        let st = s.hover_highlight_state().read(cx);
        (s.selected_path(), st.highlight().rect())
    });
    assert_eq!(selected_after_down, Some(CommandIndexPath::new(1, 0)));
    assert!(pill_mid.y < rect_1.y);

    // Filter to non-matching query -> highlight fades out cleanly.
    visual_cx.update(|window, cx| {
        state.update(cx, |s, cx| s.set_query("zzz-no-match", window, cx));
        let _ = window.draw(cx);
    });
    let phase_empty = state.read_with(visual_cx, |s, cx| {
        s.hover_highlight_state().read(cx).highlight().phase()
    });
    assert_eq!(phase_empty, HoverHighlightPhase::FadingOut);
}
