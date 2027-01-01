use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    ClipboardItem, Context, Entity, Focusable as _, IntoElement, Keystroke, Modifiers, MouseButton,
    Render, TestAppContext, Window, div, point, prelude::*, px,
};

use crate::{
    CodeEditor, CodeEditorState, Collapsible, HighlightKind, HighlightSpan, InlineSpan,
    MarkdownBlock, OrbitTheme, Radio, RadioGroup, SyntaxHighlighter, TabItem, TabSize, Tabs,
    TextView, Textarea, TextareaState, compute_line_starts, field, find_case_insensitive_matches,
    parse_inline_spans, parse_markdown_blocks, plain_text_from_blocks, v_form,
};

struct SimpleKeyValueHighlighter;

impl SyntaxHighlighter for SimpleKeyValueHighlighter {
    fn highlight_line(&self, line: &str) -> Vec<HighlightSpan> {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            return vec![HighlightSpan::new(0..line.len(), HighlightKind::Comment)];
        }
        if let Some(colon) = line.find(':') {
            let mut spans = vec![
                HighlightSpan::new(0..colon, HighlightKind::Key),
                HighlightSpan::new(colon..colon + 1, HighlightKind::Punctuation),
            ];
            let val_start = colon + 1;
            if val_start < line.len() {
                spans.push(HighlightSpan::new(val_start..line.len(), HighlightKind::String));
            }
            return spans;
        }
        Vec::new()
    }
}

#[test]
fn test_line_starts_and_case_insensitive_search() {
    assert_eq!(compute_line_starts(""), vec![0]);
    assert_eq!(compute_line_starts("a\nb\nc"), vec![0, 2, 4]);
    assert_eq!(compute_line_starts("a\n"), vec![0, 2]);

    let matches = find_case_insensitive_matches("kind: ConfigMap\nKIND: Pod", "kind");
    assert_eq!(matches, vec![0..4, 16..20]);
    assert!(find_case_insensitive_matches("abc", "").is_empty());
}

#[test]
fn test_markdown_parser_handles_headings_lists_code_escapes_and_links() {
    let md = "# Release v1.3.0\n\n- Added **Glass** UI and `CodeEditor`\n- See [Notes](https://example.com)\n\n```yaml\nkind: Pod\n```\n\n---\n\nType my\\_test\\_ns\\-1 to confirm";
    let blocks = parse_markdown_blocks(md);

    assert!(matches!(blocks[0], MarkdownBlock::Heading { level: 1, .. }));
    assert!(matches!(blocks[1], MarkdownBlock::ListItem { .. }));
    assert!(matches!(blocks[2], MarkdownBlock::ListItem { .. }));
    assert!(matches!(blocks[3], MarkdownBlock::CodeBlock { .. }));
    assert!(matches!(blocks[4], MarkdownBlock::Rule));

    let escaped = parse_inline_spans("Type my\\_test\\_ns\\-1");
    assert_eq!(escaped, vec![InlineSpan::Text("Type my_test_ns-1".to_string())]);

    let plain = plain_text_from_blocks(&blocks);
    assert!(plain.contains("Release v1.3.0"));
    assert!(plain.contains("Type my_test_ns-1 to confirm"));
}

#[gpui::test]
fn test_code_editor_editing_tabs_auto_indent_undo_clipboard_and_search(cx: &mut TestAppContext) {
    struct EditorHarness {
        editor: Entity<CodeEditorState>,
        readonly: bool,
    }

    impl Render for EditorHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(
                CodeEditor::new(&self.editor)
                    .readonly(self.readonly)
                    .size_full(),
            )
        }
    }

    cx.update(crate::init);

    let (view, visual_cx) = cx.add_window_view(|window, cx| {
        let editor = cx.new(|cx| {
            CodeEditorState::new(window, cx)
                .tab_size(TabSize {
                    tab_size: 2,
                    hard_tabs: false,
                })
                .line_numbers(true)
                .auto_indent(true)
                .searchable(true)
                .highlighter(SimpleKeyValueHighlighter)
                .default_value("metadata:")
        });
        EditorHarness {
            editor,
            readonly: false,
        }
    });

    let editor = view.read_with(visual_cx, |h, _| h.editor.clone());
    visual_cx.update(|window, cx| {
        let fh = editor.read(cx).focus_handle(cx);
        window.focus(&fh, cx);
        let _ = window.draw(cx);
    });

    // Move to end of "metadata:" and press Enter -> auto-indent adds 2 spaces
    visual_cx.update(|window, cx| {
        if let Ok(end_key) = Keystroke::parse("end") {
            window.dispatch_keystroke(end_key, cx);
        }
        if let Ok(enter_key) = Keystroke::parse("enter") {
            window.dispatch_keystroke(enter_key, cx);
        }
    });
    assert_eq!(editor.read_with(visual_cx, |e, _| e.value()), "metadata:\n  ");

    // Tab inserts 2 spaces; Shift+Tab outdents 2 spaces
    visual_cx.update(|window, cx| {
        if let Ok(tab_key) = Keystroke::parse("tab") {
            window.dispatch_keystroke(tab_key, cx);
        }
    });
    assert_eq!(editor.read_with(visual_cx, |e, _| e.value()), "metadata:\n    ");

    visual_cx.update(|window, cx| {
        if let Ok(shift_tab) = Keystroke::parse("shift-tab") {
            window.dispatch_keystroke(shift_tab, cx);
        }
    });
    assert_eq!(editor.read_with(visual_cx, |e, _| e.value()), "metadata:\n  ");

    // Undo / Redo
    visual_cx.update(|window, cx| {
        if let Ok(undo_key) = Keystroke::parse("ctrl-z") {
            window.dispatch_keystroke(undo_key, cx);
        }
    });
    assert_eq!(editor.read_with(visual_cx, |e, _| e.value()), "metadata:\n    ");

    visual_cx.update(|window, cx| {
        if let Ok(redo_key) = Keystroke::parse("ctrl-y") {
            window.dispatch_keystroke(redo_key, cx);
        }
    });
    assert_eq!(editor.read_with(visual_cx, |e, _| e.value()), "metadata:\n  ");

    // Clipboard paste + select-all + copy
    visual_cx.update(|window, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string("name: demo\n  kind: Pod".to_string()));
        if let Ok(paste_key) = Keystroke::parse("ctrl-v") {
            window.dispatch_keystroke(paste_key, cx);
        }
    });
    assert_eq!(
        editor.read_with(visual_cx, |e, _| e.value()),
        "metadata:\n  name: demo\n  kind: Pod"
    );

    // Ctrl+F search opens, finds matches, cycles next/prev, Esc closes
    visual_cx.update(|window, cx| {
        if let Ok(find_key) = Keystroke::parse("ctrl-f") {
            window.dispatch_keystroke(find_key, cx);
        }
    });
    assert!(editor.read_with(visual_cx, |e, _| e.is_search_open()));

    editor.update(visual_cx, |st, cx| {
        st.set_search_query("a", cx);
    });
    let match_count = editor.read_with(visual_cx, |e, _| e.search_matches().len());
    assert!(match_count >= 2);
    assert_eq!(editor.read_with(visual_cx, |e, _| e.active_match_index()), Some(0));

    editor.update(visual_cx, |st, cx| st.next_match(cx));
    assert_eq!(editor.read_with(visual_cx, |e, _| e.active_match_index()), Some(1));

    editor.update(visual_cx, |st, cx| st.prev_match(cx));
    assert_eq!(editor.read_with(visual_cx, |e, _| e.active_match_index()), Some(0));

    visual_cx.update(|window, cx| {
        if let Ok(esc_key) = Keystroke::parse("escape") {
            window.dispatch_keystroke(esc_key, cx);
        }
    });
    assert!(!editor.read_with(visual_cx, |e, _| e.is_search_open()));

    // Read-only mode blocks edits while still allowing Ctrl+A + Ctrl+C
    view.update(visual_cx, |h, cx| {
        h.readonly = true;
        cx.notify();
    });
    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
        let before = editor.read(cx).value();
        if let Ok(bs) = Keystroke::parse("backspace") {
            window.dispatch_keystroke(bs, cx);
        }
        assert_eq!(editor.read(cx).value(), before);

        if let Ok(sel_all) = Keystroke::parse("ctrl-a") {
            window.dispatch_keystroke(sel_all, cx);
        }
        if let Ok(copy_key) = Keystroke::parse("ctrl-c") {
            window.dispatch_keystroke(copy_key, cx);
        }
        let copied = cx.read_from_clipboard().and_then(|c| c.text());
        assert_eq!(copied.as_deref(), Some(before.as_ref()));
    });
}

#[gpui::test]
fn test_code_editor_handles_5000_lines_and_theme_switch(cx: &mut TestAppContext) {
    let mut big = String::from("apiVersion: v1\nkind: ConfigMap\ndata:\n");
    for i in 0..5050 {
        big.push_str(&format!("  key-{i:04}: \"value-{i:04}\"\n"));
    }

    struct BigHarness {
        editor: Entity<CodeEditorState>,
    }

    impl Render for BigHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().w(px(640.0)).h(px(400.0)).child(
                CodeEditor::new(&self.editor)
                    .readonly(true)
                    .bordered(false)
                    .size_full(),
            )
        }
    }

    cx.update(crate::init);
    let (_view, visual_cx) = cx.add_window_view(move |window, cx| {
        let editor = cx.new(|cx| {
            CodeEditorState::new(window, cx)
                .highlighter(SimpleKeyValueHighlighter)
                .default_value(big)
        });
        BigHarness { editor }
    });

    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
        crate::set_theme(OrbitTheme::light(), cx);
        let _ = window.draw(cx);
    });
}

#[gpui::test]
fn test_text_view_selectable_drag_and_copy(cx: &mut TestAppContext) {
    struct TextViewHarness;

    impl Render for TextViewHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(420.0))
                .h(px(120.0))
                .p_2()
                .child(
                    div()
                        .debug_selector(|| "selectable-prompt-wrap".into())
                        .child(
                            TextView::markdown("prompt-md", "Type my\\_test\\_ns\\-1 to confirm")
                                .selectable(true),
                        ),
                )
        }
    }

    cx.update(crate::init);
    let (_view, visual_cx) = cx.add_window_view(|_window, _cx| TextViewHarness);
    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });

    let bounds = visual_cx.debug_bounds("selectable-prompt-wrap");
    assert!(bounds.is_some());
    if let Some(b) = bounds {
        let from = point(b.left() + px(1.0), b.center().y);
        let to = point(b.right() - px(1.0), b.center().y);
        visual_cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
        visual_cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
        visual_cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
        visual_cx.update(|window, cx| {
            let selected = TextView::selected_text(cx);
            assert!(selected.contains("my_test_ns-1"), "got: {selected:?}");
            if let Ok(copy_key) = Keystroke::parse("ctrl-c") {
                window.dispatch_keystroke(copy_key, cx);
            }
            let clip = cx.read_from_clipboard().and_then(|c| c.text()).unwrap_or_default();
            assert!(clip.contains("my_test_ns-1"), "clipboard got: {clip:?}");
        });
    }
}

#[gpui::test]
fn test_textarea_radio_collapsible_form_and_tabs_prefix_render(cx: &mut TestAppContext) {
    struct FormsHarness {
        textarea: Entity<TextareaState>,
        selected_radio: Rc<Cell<usize>>,
    }

    impl Render for FormsHarness {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let selected = self.selected_radio.get();
            let tracker = Rc::clone(&self.selected_radio);
            div().w(px(520.0)).h(px(640.0)).p_4().child(
                v_form()
                    .child(
                        field().label("Tabs").child(
                            Tabs::new("phase5-tabs")
                                .active_id("first")
                                .item(
                                    TabItem::new("first", "First")
                                        .prefix(|| div().child("*").into_any_element()),
                                )
                                .item(TabItem::new("second", "Second")),
                        ),
                    )
                    .child(
                        field().label("Auth").required(true).child(
                            RadioGroup::horizontal("phase5-radios")
                                .selected_index(Some(selected))
                                .child(Radio::new("r0").small().label("Token"))
                                .child(Radio::new("r1").small().label("Cert"))
                                .on_change(move |idx, _, _| tracker.set(*idx)),
                        ),
                    )
                    .child(
                        field().label("Notes").child(
                            Textarea::new(&self.textarea)
                                .h(px(72.0))
                                .small(),
                        ),
                    )
                    .child(
                        Collapsible::new()
                            .open(true)
                            .child(div().child("Advanced"))
                            .content(div().child("Expanded content")),
                    ),
            )
        }
    }

    cx.update(crate::init);
    let (view, visual_cx) = cx.add_window_view(|window, cx| {
        let textarea = cx.new(|cx| TextareaState::new_textarea(window, cx).placeholder("Enter notes"));
        FormsHarness {
            textarea,
            selected_radio: Rc::new(Cell::new(0)),
        }
    });

    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
        let ta = view.read(cx).textarea.clone();
        let fh = ta.read(cx).focus_handle(cx);
        window.focus(&fh, cx);
        assert!(ta.read(cx).focus_handle(cx).is_focused(window));
        ta.update(cx, |st, cx| st.set_value("line 1\nline 2", window, cx));
        assert_eq!(ta.read(cx).line_count(), 2);
        let _ = window.draw(cx);
    });
}
