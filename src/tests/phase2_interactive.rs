use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Anchor, Bounds, ClipboardItem, DismissEvent, Entity, EntityInputHandler, Focusable,
    SharedString, TestAppContext, div, point, prelude::*, px, size,
};

use crate::{
    CommandGroup, CommandIndexPath, CommandItem, CommandList, CommandState, Input, InputEvent,
    InputState, MenuItem, NumberInput, NumberInputEvent, Popover, PopupMenu, Select, SelectEvent,
    SelectState, StepAction, focus_input, resolve_popover_anchor_position,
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
