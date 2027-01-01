use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable,
    FontWeight, GlobalElementId, IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent,
    PaintQuad, Pixels, Point, RenderOnce, Rgba, ScrollStrategy, ShapedLine, SharedString, Style,
    Subscription, TextRun, UTF16Selection, UniformListScrollHandle, Window, div, fill, point,
    prelude::*, px, relative, size, uniform_list,
};

use crate::components::input::{InputEvent, resolve_input_style};
use crate::components::scrollbar::Scrollbar;
use crate::theme::{OrbitTheme, apply_text_step, rgba_hex, tabular_features};

const MAX_UNDO_HISTORY: usize = 100;
const EDITOR_LINE_HEIGHT_PX: f32 = 20.0;

/// Tab indentation configuration for [`CodeEditorState`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TabSize {
    pub tab_size: usize,
    pub hard_tabs: bool,
}

impl Default for TabSize {
    fn default() -> Self {
        Self {
            tab_size: 2,
            hard_tabs: false,
        }
    }
}

/// Semantic syntax highlight token category mapped to active [`OrbitTheme`] colors at paint time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HighlightKind {
    Plain,
    Key,
    String,
    Number,
    Boolean,
    Null,
    Comment,
    Punctuation,
    Keyword,
    Type,
    Anchor,
}

/// Byte-range highlight span within a single line (`range` indexes into that line's UTF-8 slice).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightSpan {
    pub range: Range<usize>,
    pub kind: HighlightKind,
}

impl HighlightSpan {
    /// Creates a [`HighlightSpan`] for a UTF-8 byte `range` inside one line.
    pub fn new(range: Range<usize>, kind: HighlightKind) -> Self {
        Self { range, kind }
    }
}

/// Pluggable line-level syntax highlighter for [`CodeEditor`].
///
/// Keeping this trait inside `orbit-ui` lets downstream apps plug in YAML, JSON, or tree-sitter
/// lexers while `orbit-ui` remains strictly zero-extra-deps.
pub trait SyntaxHighlighter: 'static {
    /// Returns ordered, non-overlapping byte-range spans within `line`.
    fn highlight_line(&self, line: &str) -> Vec<HighlightSpan>;
}

/// Default no-op highlighter that renders every line as plain text.
#[derive(Debug, Default, Clone, Copy)]
pub struct PlainTextHighlighter;

impl SyntaxHighlighter for PlainTextHighlighter {
    fn highlight_line(&self, _line: &str) -> Vec<HighlightSpan> {
        Vec::new()
    }
}

/// Resolves a semantic [`HighlightKind`] to an [`Rgba`] color for the active [`OrbitTheme`].
pub fn resolve_highlight_color(kind: HighlightKind, theme: &OrbitTheme) -> Rgba {
    if theme.is_dark {
        match kind {
            HighlightKind::Plain => theme.text.primary,
            HighlightKind::Key => rgba_hex(0x7dd3fc, 1.0),
            HighlightKind::String => rgba_hex(0x86efac, 1.0),
            HighlightKind::Number => rgba_hex(0xfdba74, 1.0),
            HighlightKind::Boolean => rgba_hex(0xc4b5fd, 1.0),
            HighlightKind::Null => rgba_hex(0x94a3b8, 1.0),
            HighlightKind::Comment => theme.text.muted,
            HighlightKind::Punctuation => theme.text.secondary,
            HighlightKind::Keyword => rgba_hex(0xf472b6, 1.0),
            HighlightKind::Type => rgba_hex(0xfde047, 1.0),
            HighlightKind::Anchor => rgba_hex(0x67e8f9, 1.0),
        }
    } else {
        match kind {
            HighlightKind::Plain => theme.text.primary,
            HighlightKind::Key => rgba_hex(0x0369a1, 1.0),
            HighlightKind::String => rgba_hex(0x15803d, 1.0),
            HighlightKind::Number => rgba_hex(0xc2410c, 1.0),
            HighlightKind::Boolean => rgba_hex(0x6d28d9, 1.0),
            HighlightKind::Null => rgba_hex(0x64748b, 1.0),
            HighlightKind::Comment => theme.text.muted,
            HighlightKind::Punctuation => theme.text.secondary,
            HighlightKind::Keyword => rgba_hex(0xbe185d, 1.0),
            HighlightKind::Type => rgba_hex(0xa16207, 1.0),
            HighlightKind::Anchor => rgba_hex(0x0e7490, 1.0),
        }
    }
}

/// Computes starting byte indices for every line in `text` (always at least `[0]`).
pub fn compute_line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (idx, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            starts.push(idx + 1);
        }
    }
    starts
}

/// Computes all case-insensitive byte-range occurrences of `query` inside `text`.
pub fn find_case_insensitive_matches(text: &str, query: &str) -> Vec<Range<usize>> {
    if query.is_empty() || text.is_empty() {
        return Vec::new();
    }
    let hay = text.to_lowercase();
    let needle = query.to_lowercase();
    if hay.len() != text.len() {
        // Fallback when Unicode lowercasing shifts byte lengths: case-sensitive search on original.
        let mut matches = Vec::new();
        let mut start = 0;
        while let Some(rel) = text[start..].find(query) {
            let abs = start + rel;
            matches.push(abs..abs + query.len());
            start = abs + query.len().max(1);
        }
        return matches;
    }

    let mut matches = Vec::new();
    let mut start = 0;
    while let Some(rel) = hay[start..].find(&needle) {
        let abs = start + rel;
        matches.push(abs..abs + needle.len());
        start = abs + needle.len().max(1);
    }
    matches
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EditorSnapshot {
    value: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
}

/// Multi-line text buffer and editor state shared by [`CodeEditor`] and [`Textarea`].
pub struct CodeEditorState {
    focus_handle: FocusHandle,
    value: SharedString,
    line_starts: Vec<usize>,
    placeholder: SharedString,
    tab_size: TabSize,
    line_numbers: bool,
    auto_indent: bool,
    searchable: bool,
    readonly: bool,
    highlighter: Option<Rc<dyn SyntaxHighlighter>>,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    undo_stack: Vec<EditorSnapshot>,
    redo_stack: Vec<EditorSnapshot>,
    scroll_handle: UniformListScrollHandle,
    search_open: bool,
    search_query: String,
    search_matches: Vec<Range<usize>>,
    active_match_index: Option<usize>,
    search_input_focused: bool,
    _focus_subscriptions: [Subscription; 2],
}

/// Alias so multi-line form inputs share [`CodeEditorState`] with zero duplicated editing code.
pub type TextareaState = CodeEditorState;

impl CodeEditorState {
    /// Creates a new multi-line [`CodeEditorState`] with line numbers and 2-space auto-indent on.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        let on_focus = cx.on_focus(&focus_handle, window, |_this, _window, cx| {
            cx.emit(InputEvent::Focus);
            cx.notify();
        });
        let on_blur = cx.on_blur(&focus_handle, window, |this, _window, cx| {
            this.marked_range = None;
            this.search_input_focused = false;
            cx.emit(InputEvent::Blur);
            cx.notify();
        });

        Self {
            focus_handle,
            value: SharedString::default(),
            line_starts: vec![0],
            placeholder: SharedString::default(),
            tab_size: TabSize::default(),
            line_numbers: true,
            auto_indent: true,
            searchable: false,
            readonly: false,
            highlighter: None,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            scroll_handle: UniformListScrollHandle::new(),
            search_open: false,
            search_query: String::new(),
            search_matches: Vec::new(),
            active_match_index: None,
            search_input_focused: false,
            _focus_subscriptions: [on_focus, on_blur],
        }
    }

    /// Creates a multi-line state preconfigured for plain-text [`Textarea`] fields.
    pub fn new_textarea(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new(window, cx)
            .line_numbers(false)
            .auto_indent(false)
            .searchable(false)
    }

    /// Sets the placeholder text shown when the buffer is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the initial buffer contents without emitting a change event.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        let normalized = normalize_line_endings(value.into().as_ref());
        self.line_starts = compute_line_starts(&normalized);
        self.value = SharedString::from(normalized);
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self
    }

    /// Configures tab width and soft vs. hard tabs.
    pub fn tab_size(mut self, tab_size: TabSize) -> Self {
        self.tab_size = TabSize {
            tab_size: tab_size.tab_size.max(1),
            hard_tabs: tab_size.hard_tabs,
        };
        self
    }

    /// Enables or disables the line-number gutter.
    pub fn line_numbers(mut self, show: bool) -> Self {
        self.line_numbers = show;
        self
    }

    /// Enables or disables indentation preservation on `Enter`.
    pub fn auto_indent(mut self, enabled: bool) -> Self {
        self.auto_indent = enabled;
        self
    }

    /// Enables or disables the `Ctrl+F` / `Cmd+F` inline search bar.
    pub fn searchable(mut self, enabled: bool) -> Self {
        self.searchable = enabled;
        self
    }

    /// Marks the editor read-only (blocks edits while preserving navigation, selection, copy, search).
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Plugs a custom [`SyntaxHighlighter`] implementation into this editor.
    pub fn highlighter(mut self, highlighter: impl SyntaxHighlighter) -> Self {
        self.highlighter = Some(Rc::new(highlighter));
        self
    }

    /// Plugs a shared [`SyntaxHighlighter`] trait object into this editor.
    pub fn highlighter_rc(mut self, highlighter: Rc<dyn SyntaxHighlighter>) -> Self {
        self.highlighter = Some(highlighter);
        self
    }

    /// Returns the current buffer text.
    pub fn value(&self) -> SharedString {
        self.value.clone()
    }

    /// Returns the configured placeholder text.
    pub fn placeholder_text(&self) -> &SharedString {
        &self.placeholder
    }

    /// Returns the number of lines in the buffer (at least 1).
    pub fn line_count(&self) -> usize {
        self.line_starts.len().max(1)
    }

    /// Returns the UTF-8 byte range of line `row` (excluding any trailing `\n`).
    pub fn line_byte_range(&self, row: usize) -> Range<usize> {
        let Some(&start) = self.line_starts.get(row) else {
            return self.value.len()..self.value.len();
        };
        let end = match self.line_starts.get(row + 1) {
            Some(&next_start) => next_start.saturating_sub(1),
            None => self.value.len(),
        };
        start..end.max(start)
    }

    /// Returns the slice for line `row` (without trailing `\n`).
    pub fn line_text(&self, row: usize) -> &str {
        let range = self.line_byte_range(row);
        &self.value[range]
    }

    /// Converts a UTF-8 byte offset into a zero-based `(line, byte_col)` pair.
    pub fn byte_to_line_col(&self, offset: usize) -> (usize, usize) {
        let clamped = self.clamp_char_boundary(offset);
        let row = match self.line_starts.binary_search(&clamped) {
            Ok(idx) => idx,
            Err(idx) => idx.saturating_sub(1),
        };
        let line_start = self.line_starts.get(row).copied().unwrap_or(0);
        (row, clamped.saturating_sub(line_start))
    }

    /// Converts a zero-based `(line, byte_col)` into a valid UTF-8 byte offset.
    pub fn line_col_to_byte(&self, row: usize, byte_col: usize) -> usize {
        let row = row.min(self.line_count().saturating_sub(1));
        let range = self.line_byte_range(row);
        let target = (range.start + byte_col).min(range.end);
        self.clamp_char_boundary(target)
    }

    /// Returns the active UTF-8 byte selection range.
    pub fn selected_range(&self) -> Range<usize> {
        self.selected_range.clone()
    }

    /// Returns the active caret byte offset.
    pub fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    /// Returns the currently selected text slice.
    pub fn selected_text(&self) -> &str {
        &self.value[self.selected_range.clone()]
    }

    /// Returns the underlying virtualized vertical scroll handle.
    pub fn scroll_handle(&self) -> &UniformListScrollHandle {
        &self.scroll_handle
    }

    /// Returns `true` when the inline search bar is open.
    pub fn is_search_open(&self) -> bool {
        self.search_open
    }

    /// Returns the current search query.
    pub fn search_query(&self) -> &str {
        &self.search_query
    }

    /// Returns all byte-range search matches in the buffer.
    pub fn search_matches(&self) -> &[Range<usize>] {
        &self.search_matches
    }

    /// Returns the active zero-based match index, if any.
    pub fn active_match_index(&self) -> Option<usize> {
        self.active_match_index
    }

    /// Replaces the buffer text programmatically, emits `InputEvent::Change`, and updates line index.
    pub fn set_value(
        &mut self,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let normalized = normalize_line_endings(value.into().as_ref());
        let len = normalized.len();
        self.line_starts = compute_line_starts(&normalized);
        self.value = SharedString::from(normalized);
        self.selected_range = self.selected_range.start.min(len)..self.selected_range.end.min(len);
        self.selection_reversed = false;
        self.marked_range = None;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.recompute_search_matches();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change);
        cx.notify();
    }

    /// Updates the placeholder text at runtime.
    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.placeholder = placeholder.into();
        cx.notify();
    }

    /// Toggles read-only mode at runtime.
    pub fn set_readonly(&mut self, readonly: bool, cx: &mut Context<Self>) {
        self.readonly = readonly;
        cx.notify();
    }

    /// Replaces or clears the active [`SyntaxHighlighter`].
    pub fn set_highlighter(
        &mut self,
        highlighter: Option<Rc<dyn SyntaxHighlighter>>,
        cx: &mut Context<Self>,
    ) {
        self.highlighter = highlighter;
        cx.notify();
    }

    /// Focuses this editor in `window`.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.focus_handle, cx);
    }

    /// Opens the inline search bar (when `searchable` is enabled) and focuses search typing.
    pub fn open_search(&mut self, cx: &mut Context<Self>) {
        if !self.searchable {
            return;
        }
        self.search_open = true;
        self.search_input_focused = true;
        if !self.selected_range.is_empty() {
            let selected = self.selected_text();
            if !selected.contains('\n') {
                self.search_query = selected.to_string();
            }
        }
        self.recompute_search_matches();
        self.scroll_to_active_match();
        cx.notify();
    }

    /// Closes the inline search bar.
    pub fn close_search(&mut self, cx: &mut Context<Self>) {
        self.search_open = false;
        self.search_input_focused = false;
        cx.notify();
    }

    /// Updates the inline search query and jumps to the first match.
    pub fn set_search_query(&mut self, query: impl Into<String>, cx: &mut Context<Self>) {
        self.search_query = query.into();
        self.recompute_search_matches();
        self.scroll_to_active_match();
        cx.notify();
    }

    /// Advances to the next search match (wrapping around).
    pub fn next_match(&mut self, cx: &mut Context<Self>) {
        if self.search_matches.is_empty() {
            self.active_match_index = None;
            cx.notify();
            return;
        }
        let next = match self.active_match_index {
            Some(idx) => (idx + 1) % self.search_matches.len(),
            None => 0,
        };
        self.active_match_index = Some(next);
        self.scroll_to_active_match();
        cx.notify();
    }

    /// Moves to the previous search match (wrapping around).
    pub fn prev_match(&mut self, cx: &mut Context<Self>) {
        if self.search_matches.is_empty() {
            self.active_match_index = None;
            cx.notify();
            return;
        }
        let prev = match self.active_match_index {
            Some(0) | None => self.search_matches.len() - 1,
            Some(idx) => idx - 1,
        };
        self.active_match_index = Some(prev);
        self.scroll_to_active_match();
        cx.notify();
    }

    /// Selects the entire buffer.
    pub fn select_all(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = 0..self.value.len();
        self.selection_reversed = false;
        cx.notify();
    }

    fn recompute_search_matches(&mut self) {
        self.search_matches = find_case_insensitive_matches(self.value.as_ref(), &self.search_query);
        if self.search_matches.is_empty() {
            self.active_match_index = None;
        } else {
            let current = self.active_match_index.unwrap_or(0);
            self.active_match_index = Some(current.min(self.search_matches.len() - 1));
        }
    }

    fn scroll_to_active_match(&mut self) {
        if let Some(idx) = self.active_match_index
            && let Some(range) = self.search_matches.get(idx).cloned()
        {
            self.selected_range = range.clone();
            self.selection_reversed = false;
            let (row, _) = self.byte_to_line_col(range.start);
            self.scroll_handle
                .scroll_to_item(row, ScrollStrategy::Center);
        }
    }

    fn clamp_char_boundary(&self, offset: usize) -> usize {
        let mut idx = offset.min(self.value.len());
        while idx > 0 && !self.value.is_char_boundary(idx) {
            idx -= 1;
        }
        idx
    }

    fn previous_char_boundary(&self, offset: usize) -> usize {
        let clamped = self.clamp_char_boundary(offset);
        self.value[..clamped]
            .char_indices()
            .next_back()
            .map(|(idx, _)| idx)
            .unwrap_or(0)
    }

    fn next_char_boundary(&self, offset: usize) -> usize {
        let clamped = self.clamp_char_boundary(offset);
        self.value[clamped..]
            .chars()
            .next()
            .map(|ch| clamped + ch.len_utf8())
            .unwrap_or(self.value.len())
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let clamped = self.clamp_char_boundary(offset);
        self.value[..clamped].encode_utf16().count()
    }

    fn offset_from_utf16(&self, utf16_offset: usize) -> usize {
        let mut utf16_count = 0;
        for (byte_idx, ch) in self.value.char_indices() {
            if utf16_count >= utf16_offset {
                return byte_idx;
            }
            utf16_count += ch.len_utf16();
        }
        self.value.len()
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range.start)..self.offset_from_utf16(range.end)
    }

    fn push_undo_snapshot(&mut self) {
        self.undo_stack.push(EditorSnapshot {
            value: self.value.clone(),
            selected_range: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
        });
        if self.undo_stack.len() > MAX_UNDO_HISTORY {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn restore_snapshot(
        &mut self,
        snapshot: EditorSnapshot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.line_starts = compute_line_starts(snapshot.value.as_ref());
        self.value = snapshot.value;
        self.selected_range = snapshot.selected_range;
        self.selection_reversed = snapshot.selection_reversed;
        self.marked_range = None;
        self.recompute_search_matches();
        self.scroll_cursor_into_view();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change);
        cx.notify();
    }

    fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly {
            return;
        }
        let Some(prev) = self.undo_stack.pop() else {
            return;
        };
        self.redo_stack.push(EditorSnapshot {
            value: self.value.clone(),
            selected_range: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
        });
        self.restore_snapshot(prev, window, cx);
    }

    fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly {
            return;
        }
        let Some(next) = self.redo_stack.pop() else {
            return;
        };
        self.undo_stack.push(EditorSnapshot {
            value: self.value.clone(),
            selected_range: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
        });
        self.restore_snapshot(next, window, cx);
    }

    fn scroll_cursor_into_view(&self) {
        let (row, _) = self.byte_to_line_col(self.cursor_offset());
        self.scroll_handle
            .scroll_to_item(row, ScrollStrategy::Nearest);
    }

    fn move_to(&mut self, offset: usize, keep_selection: bool, cx: &mut Context<Self>) {
        let target = self.clamp_char_boundary(offset);
        if keep_selection {
            let anchor = if self.selection_reversed {
                self.selected_range.end
            } else {
                self.selected_range.start
            };
            if target < anchor {
                self.selected_range = target..anchor;
                self.selection_reversed = true;
            } else {
                self.selected_range = anchor..target;
                self.selection_reversed = false;
            }
        } else {
            self.selected_range = target..target;
            self.selection_reversed = false;
        }
        self.scroll_cursor_into_view();
        cx.notify();
    }

    fn replace_utf8_range(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        record_undo: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.readonly {
            return;
        }
        let start = self.clamp_char_boundary(range.start);
        let end = self.clamp_char_boundary(range.end.max(start));
        let clean = normalize_line_endings(new_text);

        if record_undo {
            self.push_undo_snapshot();
        }

        let mut next = String::with_capacity(self.value.len() - (end - start) + clean.len());
        next.push_str(&self.value[..start]);
        next.push_str(&clean);
        next.push_str(&self.value[end..]);

        let caret = start + clean.len();
        self.line_starts = compute_line_starts(&next);
        self.value = SharedString::from(next);
        self.selected_range = caret..caret;
        self.selection_reversed = false;
        self.marked_range = None;
        self.recompute_search_matches();
        self.scroll_cursor_into_view();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change);
        cx.notify();
    }

    fn copy_selection(&self, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(self.selected_text().to_string()));
    }

    fn cut_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly || self.selected_range.is_empty() {
            return;
        }
        self.copy_selection(cx);
        self.replace_utf8_range(self.selected_range.clone(), "", true, window, cx);
    }

    fn paste_clipboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly {
            return;
        }
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let range = self
                .marked_range
                .clone()
                .unwrap_or_else(|| self.selected_range.clone());
            self.replace_utf8_range(range, &text, true, window, cx);
        }
    }

    fn indent_unit(&self) -> String {
        if self.tab_size.hard_tabs {
            "\t".to_string()
        } else {
            " ".repeat(self.tab_size.tab_size)
        }
    }

    fn insert_tab(&mut self, outdent: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly {
            return;
        }
        if !outdent {
            let unit = self.indent_unit();
            self.replace_utf8_range(self.selected_range.clone(), &unit, true, window, cx);
            return;
        }

        let (row, _) = self.byte_to_line_col(self.cursor_offset());
        let line_range = self.line_byte_range(row);
        let line = &self.value[line_range.clone()];
        let remove_len = if line.starts_with('\t') {
            1
        } else {
            line.bytes()
                .take(self.tab_size.tab_size)
                .take_while(|&b| b == b' ')
                .count()
        };
        if remove_len == 0 {
            return;
        }
        let cursor_before = self.cursor_offset();
        self.replace_utf8_range(
            line_range.start..line_range.start + remove_len,
            "",
            true,
            window,
            cx,
        );
        let adjusted = cursor_before.saturating_sub(remove_len).max(line_range.start);
        self.selected_range = adjusted..adjusted;
        cx.notify();
    }

    fn insert_newline(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly {
            return;
        }
        let mut insertion = String::from("\n");
        if self.auto_indent {
            let cursor = self.selected_range.start;
            let (row, _) = self.byte_to_line_col(cursor);
            let line_range = self.line_byte_range(row);
            let before_cursor = &self.value[line_range.start..cursor.min(line_range.end)];
            let leading: String = before_cursor
                .chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .collect();
            insertion.push_str(&leading);
            let trimmed = before_cursor.trim_end();
            if trimmed.ends_with(':') || trimmed.ends_with('{') || trimmed.ends_with('[') {
                insertion.push_str(&self.indent_unit());
            }
        }
        self.replace_utf8_range(self.selected_range.clone(), &insertion, true, window, cx);
    }

    fn backspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly {
            return;
        }
        if !self.selected_range.is_empty() {
            self.replace_utf8_range(self.selected_range.clone(), "", true, window, cx);
            return;
        }
        let cursor = self.cursor_offset();
        let prev = self.previous_char_boundary(cursor);
        if prev < cursor {
            self.replace_utf8_range(prev..cursor, "", true, window, cx);
        }
    }

    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.readonly {
            return;
        }
        if !self.selected_range.is_empty() {
            self.replace_utf8_range(self.selected_range.clone(), "", true, window, cx);
            return;
        }
        let cursor = self.cursor_offset();
        let next = self.next_char_boundary(cursor);
        if next > cursor {
            self.replace_utf8_range(cursor..next, "", true, window, cx);
        }
    }

    fn handle_search_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let keystroke = &event.keystroke;
        let mods = keystroke.modifiers;
        let primary = mods.control || mods.platform;

        match keystroke.key.as_str() {
            "escape" => {
                self.close_search(cx);
                true
            }
            "enter" | "f3" => {
                if mods.shift {
                    self.prev_match(cx);
                } else {
                    self.next_match(cx);
                }
                true
            }
            "backspace" => {
                self.search_query.pop();
                self.recompute_search_matches();
                self.scroll_to_active_match();
                cx.notify();
                true
            }
            "f" if primary && !mods.alt => {
                self.search_input_focused = true;
                cx.notify();
                true
            }
            _ => {
                if !primary
                    && !mods.alt
                    && let Some(ch) = keystroke.key_char.as_deref()
                    && !ch.chars().any(char::is_control)
                {
                    self.search_query.push_str(ch);
                    self.recompute_search_matches();
                    self.scroll_to_active_match();
                    cx.notify();
                    return true;
                }
                false
            }
        }
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        effective_readonly: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let prev_readonly = self.readonly;
        self.readonly = effective_readonly;

        if self.search_open && self.search_input_focused {
            let consumed = self.handle_search_key_down(event, cx);
            self.readonly = prev_readonly;
            return consumed;
        }

        let keystroke = &event.keystroke;
        let mods = keystroke.modifiers;
        let primary = mods.control || mods.platform;
        let key = keystroke.key.as_str();

        let consumed = match key {
            "f" if primary && !mods.alt && self.searchable => {
                self.open_search(cx);
                true
            }
            "escape" if self.search_open => {
                self.close_search(cx);
                true
            }
            "f3" if self.search_open => {
                if mods.shift {
                    self.prev_match(cx);
                } else {
                    self.next_match(cx);
                }
                true
            }
            "a" if primary && !mods.alt => {
                self.select_all(window, cx);
                true
            }
            "c" if primary && !mods.alt => {
                self.copy_selection(cx);
                true
            }
            "x" if primary && !mods.alt => {
                self.cut_selection(window, cx);
                true
            }
            "v" if primary && !mods.alt => {
                self.paste_clipboard(window, cx);
                true
            }
            "z" if primary && !mods.alt => {
                if mods.shift {
                    self.redo(window, cx);
                } else {
                    self.undo(window, cx);
                }
                true
            }
            "y" if primary && !mods.alt => {
                self.redo(window, cx);
                true
            }
            "tab" if !primary && !mods.alt && !self.readonly => {
                self.insert_tab(mods.shift, window, cx);
                true
            }
            "enter" => {
                if !self.readonly && !primary {
                    self.insert_newline(window, cx);
                }
                cx.emit(InputEvent::PressEnter {
                    secondary: primary,
                    shift: mods.shift,
                });
                true
            }
            "backspace" => {
                self.backspace(window, cx);
                true
            }
            "delete" => {
                self.delete(window, cx);
                true
            }
            "left" => {
                let target = if !mods.shift && !self.selected_range.is_empty() {
                    self.selected_range.start
                } else {
                    self.previous_char_boundary(self.cursor_offset())
                };
                self.move_to(target, mods.shift, cx);
                true
            }
            "right" => {
                let target = if !mods.shift && !self.selected_range.is_empty() {
                    self.selected_range.end
                } else {
                    self.next_char_boundary(self.cursor_offset())
                };
                self.move_to(target, mods.shift, cx);
                true
            }
            "up" => {
                let (row, col) = self.byte_to_line_col(self.cursor_offset());
                let target = if row == 0 {
                    0
                } else {
                    self.line_col_to_byte(row - 1, col)
                };
                self.move_to(target, mods.shift, cx);
                true
            }
            "down" => {
                let (row, col) = self.byte_to_line_col(self.cursor_offset());
                let target = if row + 1 >= self.line_count() {
                    self.value.len()
                } else {
                    self.line_col_to_byte(row + 1, col)
                };
                self.move_to(target, mods.shift, cx);
                true
            }
            "home" => {
                let target = if primary {
                    0
                } else {
                    let (row, _) = self.byte_to_line_col(self.cursor_offset());
                    self.line_byte_range(row).start
                };
                self.move_to(target, mods.shift, cx);
                true
            }
            "end" => {
                let target = if primary {
                    self.value.len()
                } else {
                    let (row, _) = self.byte_to_line_col(self.cursor_offset());
                    self.line_byte_range(row).end
                };
                self.move_to(target, mods.shift, cx);
                true
            }
            _ => false,
        };

        self.readonly = prev_readonly;
        consumed
    }
}

impl EventEmitter<InputEvent> for CodeEditorState {}

impl Focusable for CodeEditorState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for CodeEditorState {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        *actual_range = Some(self.range_to_utf16(&range));
        Some(self.value[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.search_open && self.search_input_focused {
            let clean = new_text.replace(['\r', '\n'], "");
            if !clean.is_empty() {
                self.search_query.push_str(&clean);
                self.recompute_search_matches();
                self.scroll_to_active_match();
                cx.notify();
            }
            return;
        }
        if self.readonly {
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());
        self.replace_utf8_range(range, new_text, true, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.readonly {
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());
        let start = self.clamp_char_boundary(range.start);
        let end = self.clamp_char_boundary(range.end.max(start));
        let clean = normalize_line_endings(new_text);

        let mut next = String::with_capacity(self.value.len() - (end - start) + clean.len());
        next.push_str(&self.value[..start]);
        next.push_str(&clean);
        next.push_str(&self.value[end..]);
        self.line_starts = compute_line_starts(&next);
        self.value = SharedString::from(next);

        self.marked_range = if clean.is_empty() {
            None
        } else {
            Some(start..start + clean.len())
        };

        let ins_utf16 = self.offset_to_utf16(start);
        let len_utf16 = clean.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|sel| {
                self.range_from_utf16(
                    &(ins_utf16 + sel.start.min(len_utf16)..ins_utf16 + sel.end.min(len_utf16)),
                )
            })
            .unwrap_or_else(|| start + clean.len()..start + clean.len());
        self.selection_reversed = false;
        self.recompute_search_matches();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(bounds)
    }

    fn selection_bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        vec![bounds]
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.offset_to_utf16(self.cursor_offset()))
    }
}

fn normalize_line_endings(raw: &str) -> String {
    raw.replace("\r\n", "\n").replace('\r', "\n")
}

/// Invisible zero-height element that registers [`CodeEditorState`]'s [`EntityInputHandler`] on the
/// active window so IME and programmatic text input route into the focused editor.
struct EditorInputHandlerElement {
    state: Entity<CodeEditorState>,
    focus_handle: FocusHandle,
}

impl Element for EditorInputHandlerElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = px(0.0).into();
        style.size.height = px(0.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.handle_input(
            &self.focus_handle,
            ElementInputHandler::new(Bounds::default(), self.state.clone()),
            cx,
        );
    }
}

/// Single virtualized editor line painted with syntax runs, search match highlights, selection
/// highlight, and blinking/crisp caret.
struct CodeLineElement {
    state: Entity<CodeEditorState>,
    line_range: Range<usize>,
    line_text: SharedString,
    is_placeholder: bool,
    spans: Vec<HighlightSpan>,
    search_highlights: Vec<(Range<usize>, bool)>,
    selection_local: Option<Range<usize>>,
    caret_local: Option<usize>,
    theme: OrbitTheme,
    monospace: bool,
    font_family_override: Option<SharedString>,
    font_size: Pixels,
    disabled: bool,
}

struct CodeLinePrepaint {
    shaped: ShapedLine,
    quads: Vec<PaintQuad>,
}

impl Element for CodeLineElement {
    type RequestLayoutState = ();
    type PrepaintState = CodeLinePrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = px(EDITOR_LINE_HEIGHT_PX).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
        let mut font = if self.monospace {
            self.theme.typography.mono_font(FontWeight::NORMAL)
        } else {
            self.theme.typography.ui_font(FontWeight::NORMAL)
        };
        if let Some(family) = &self.font_family_override {
            font.family = family.clone();
        }

        let runs = if self.is_placeholder {
            vec![TextRun {
                len: self.line_text.len(),
                font,
                color: self.theme.text.muted.into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            }]
        } else if self.disabled {
            vec![TextRun {
                len: self.line_text.len(),
                font,
                color: self.theme.text.disabled.into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            }]
        } else {
            build_line_text_runs(self.line_text.as_ref(), &self.spans, &font, &self.theme)
        };

        let shaped = window
            .text_system()
            .shape_line(self.line_text.clone(), self.font_size, &runs, None);

        let mut quads = Vec::new();

        // Search match backgrounds
        for (range, is_active) in &self.search_highlights {
            let x0 = shaped.x_for_index(range.start);
            let x1 = shaped.x_for_index(range.end);
            let color = if *is_active {
                rgba_hex(0xf59e0b, 0.50)
            } else {
                rgba_hex(0xf59e0b, 0.22)
            };
            quads.push(fill(
                Bounds::from_corners(
                    point(bounds.left() + x0, bounds.top() + px(1.0)),
                    point(bounds.left() + x1, bounds.bottom() - px(1.0)),
                ),
                color,
            ));
        }

        // Selection background
        if let Some(sel) = &self.selection_local
            && !sel.is_empty()
        {
            let x0 = shaped.x_for_index(sel.start);
            let x1 = shaped.x_for_index(sel.end);
            quads.push(fill(
                Bounds::from_corners(
                    point(bounds.left() + x0, bounds.top()),
                    point(bounds.left() + x1, bounds.bottom()),
                ),
                self.theme.accent.selection,
            ));
        }

        // Active caret bar
        if let Some(caret_col) = self.caret_local {
            let caret_x = shaped.x_for_index(caret_col);
            quads.push(fill(
                Bounds::new(
                    point(bounds.left() + caret_x, bounds.top() + px(2.0)),
                    size(px(1.5), px(EDITOR_LINE_HEIGHT_PX - 4.0)),
                ),
                self.theme.accent.accent,
            ));
        }

        CodeLinePrepaint { shaped, quads }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        for quad in prepaint.quads.drain(..) {
            window.paint_quad(quad);
        }

        let _ = prepaint.shaped.paint(
            bounds.origin,
            px(EDITOR_LINE_HEIGHT_PX),
            gpui::TextAlign::Left,
            None,
            window,
            cx,
        );

        // Wire click-to-position caret on this visible line.
        let shaped = prepaint.shaped.clone();
        let state = self.state.clone();
        let line_start = self.line_range.start;
        let line_len = self.line_range.end.saturating_sub(line_start);
        let is_placeholder = self.is_placeholder;

        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase != gpui::DispatchPhase::Bubble
                || event.button != MouseButton::Left
                || !bounds.contains(&event.position)
            {
                return;
            }
            let local_x = (event.position.x - bounds.left()).max(px(0.0));
            let col = if is_placeholder {
                0
            } else {
                shaped.closest_index_for_x(local_x).min(line_len)
            };
            let target = line_start + col;
            state.update(cx, |st, cx| {
                st.search_input_focused = false;
                window.focus(&st.focus_handle, cx);
                st.move_to(target, event.modifiers.shift, cx);
            });
        });
    }
}

fn build_line_text_runs(
    line: &str,
    spans: &[HighlightSpan],
    font: &gpui::Font,
    theme: &OrbitTheme,
) -> Vec<TextRun> {
    if line.is_empty() {
        return vec![TextRun {
            len: 0,
            font: font.clone(),
            color: theme.text.primary.into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }];
    }
    if spans.is_empty() {
        return vec![TextRun {
            len: line.len(),
            font: font.clone(),
            color: theme.text.primary.into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }];
    }

    let mut runs = Vec::with_capacity(spans.len() * 2 + 1);
    let mut cursor = 0;

    for span in spans {
        let start = span.range.start.min(line.len());
        let end = span.range.end.min(line.len());
        if start >= end || start < cursor || !line.is_char_boundary(start) || !line.is_char_boundary(end) {
            continue;
        }
        if start > cursor {
            runs.push(TextRun {
                len: start - cursor,
                font: font.clone(),
                color: theme.text.primary.into(),
                background_color: None,
                underline: None,
                strikethrough: None,
            });
        }
        runs.push(TextRun {
            len: end - start,
            font: font.clone(),
            color: resolve_highlight_color(span.kind, theme).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        });
        cursor = end;
    }

    if cursor < line.len() {
        runs.push(TextRun {
            len: line.len() - cursor,
            font: font.clone(),
            color: theme.text.primary.into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        });
    }

    runs
}

/// Virtualized multi-line code editor with line numbers, pluggable syntax highlighting,
/// selection, clipboard, undo/redo, soft tabs/auto-indent, read-only mode, and `Ctrl+F` search.
#[derive(IntoElement)]
pub struct CodeEditor {
    state: Entity<CodeEditorState>,
    readonly_override: Option<bool>,
    bordered: bool,
    size_full: bool,
    height: Option<Pixels>,
    line_numbers_override: Option<bool>,
    monospace: bool,
    font_family_override: Option<SharedString>,
    small: bool,
    disabled: bool,
}

impl CodeEditor {
    /// Creates a [`CodeEditor`] view bound to `state`.
    pub fn new(state: &Entity<CodeEditorState>) -> Self {
        Self {
            state: state.clone(),
            readonly_override: None,
            bordered: true,
            size_full: false,
            height: None,
            line_numbers_override: None,
            monospace: true,
            font_family_override: None,
            small: false,
            disabled: false,
        }
    }

    /// Overrides read-only behavior for this render.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly_override = Some(readonly);
        self
    }

    /// Disables editing and dims typography.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Toggles the outer glass border frame.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Expands the editor to fill its parent container (`size_full()`).
    pub fn size_full(mut self) -> Self {
        self.size_full = true;
        self
    }

    /// Sets an explicit height in pixels.
    pub fn h(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    /// Overrides whether the line-number gutter is displayed.
    pub fn line_numbers(mut self, show: bool) -> Self {
        self.line_numbers_override = Some(show);
        self
    }

    /// Toggles monospace vs. UI sans typography.
    pub fn monospace(mut self, monospace: bool) -> Self {
        self.monospace = monospace;
        self
    }

    /// Overrides the font family used to shape editor lines.
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.font_family_override = Some(family.into());
        self
    }

    /// Uses compact typography and padding.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
}

fn render_search_bar(
    state: &Entity<CodeEditorState>,
    query: &str,
    match_count: usize,
    active_match: Option<usize>,
    theme: &OrbitTheme,
) -> AnyElement {
    let counter_label = if query.is_empty() {
        String::new()
    } else if match_count == 0 {
        "No matches".to_string()
    } else {
        format!("{} / {match_count}", active_match.unwrap_or(0) + 1)
    };

    let state_focus = state.clone();
    let state_prev = state.clone();
    let state_next = state.clone();
    let state_close = state.clone();

    div()
        .id("orbit-code-editor-search-bar")
        .w_full()
        .px(px(10.0))
        .py(px(6.0))
        .border_b_1()
        .border_color(theme.border.default)
        .bg(theme.surface.bg_panel)
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .id("orbit-code-editor-search-field")
                .flex_1()
                .h(px(26.0))
                .px(px(8.0))
                .rounded(theme.control_radius())
                .border_1()
                .border_color(theme.accent.accent)
                .bg(rgba_hex(
                    if theme.is_dark { 0xffffff } else { 0x0f172a },
                    0.07,
                ))
                .flex()
                .items_center()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    state_focus.update(cx, |st, cx| {
                        st.search_input_focused = true;
                        window.focus(&st.focus_handle, cx);
                        cx.notify();
                    });
                })
                .child(
                    apply_text_step(div(), theme.typography.size_xs)
                        .text_color(if query.is_empty() {
                            theme.text.muted
                        } else {
                            theme.text.primary
                        })
                        .child(if query.is_empty() {
                            "Find in editor...".to_string()
                        } else {
                            query.to_string()
                        }),
                ),
        )
        .when(!counter_label.is_empty(), |el| {
            el.child(
                apply_text_step(div(), theme.typography.size_2xs)
                    .font(gpui::Font {
                        features: tabular_features(),
                        ..theme.typography.ui_font(FontWeight::MEDIUM)
                    })
                    .text_color(theme.text.muted)
                    .child(counter_label),
            )
        })
        .child(
            div()
                .id("orbit-code-editor-search-prev")
                .px(px(6.0))
                .py(px(2.0))
                .rounded(theme.control_radius())
                .cursor_pointer()
                .text_xs()
                .text_color(theme.text.secondary)
                .hover(|s| s.bg(theme.surface.bg_hover))
                .on_click(move |_, _, cx| {
                    state_prev.update(cx, |st, cx| st.prev_match(cx));
                })
                .child("↑"),
        )
        .child(
            div()
                .id("orbit-code-editor-search-next")
                .px(px(6.0))
                .py(px(2.0))
                .rounded(theme.control_radius())
                .cursor_pointer()
                .text_xs()
                .text_color(theme.text.secondary)
                .hover(|s| s.bg(theme.surface.bg_hover))
                .on_click(move |_, _, cx| {
                    state_next.update(cx, |st, cx| st.next_match(cx));
                })
                .child("↓"),
        )
        .child(
            div()
                .id("orbit-code-editor-search-close")
                .px(px(6.0))
                .py(px(2.0))
                .rounded(theme.control_radius())
                .cursor_pointer()
                .text_xs()
                .text_color(theme.text.muted)
                .hover(|s| s.bg(theme.surface.bg_hover))
                .on_click(move |_, _, cx| {
                    state_close.update(cx, |st, cx| st.close_search(cx));
                })
                .child("×"),
        )
        .into_any_element()
}

impl RenderOnce for CodeEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let snapshot = self.state.read(cx);
        let focus_handle = snapshot.focus_handle.clone();
        let focused = focus_handle.is_focused(window);
        let effective_readonly = self.disabled || self.readonly_override.unwrap_or(snapshot.readonly);
        let show_line_numbers = self.line_numbers_override.unwrap_or(snapshot.line_numbers);
        let line_count = snapshot.line_count();
        let is_empty = snapshot.value.is_empty();
        let placeholder = snapshot.placeholder.clone();
        let scroll_handle = snapshot.scroll_handle.clone();
        let selected_range = snapshot.selected_range.clone();
        let cursor_offset = snapshot.cursor_offset();
        let highlighter = snapshot.highlighter.clone();
        let search_open = snapshot.search_open;
        let search_query = snapshot.search_query.clone();
        let search_matches = snapshot.search_matches.clone();
        let search_match_count = search_matches.len();
        let active_match_index = snapshot.active_match_index;
        let search_input_focused = snapshot.search_input_focused;

        let style = resolve_input_style(focused && !effective_readonly, self.disabled, &theme);
        let font_size = if self.small {
            theme.typography.size_xs.font_size
        } else {
            theme.typography.size_sm.font_size
        };

        let digits = line_count.max(1).to_string().len().max(2);
        let gutter_width = px((digits as f32) * 8.0 + 18.0);
        let state_list = self.state.clone();
        let theme_list = theme.clone();
        let monospace = self.monospace;
        let font_family_override = self.font_family_override.clone();
        let disabled = self.disabled;
        let show_caret = focused && !effective_readonly && !search_input_focused;

        let list = uniform_list(
            ElementId::Name("orbit-code-editor-lines".into()),
            line_count,
            move |range, _window, cx| {
                let st = state_list.read(cx);
                let mut rows = Vec::with_capacity(range.len());

                for row in range {
                    let line_range = st.line_byte_range(row);
                    let is_placeholder_row = row == 0 && is_empty && !placeholder.is_empty();
                    let line_text = if is_placeholder_row {
                        placeholder.clone()
                    } else {
                        SharedString::from(st.value[line_range.clone()].to_string())
                    };

                    let spans = if is_placeholder_row {
                        Vec::new()
                    } else if let Some(hl) = highlighter.as_ref() {
                        hl.highlight_line(line_text.as_ref())
                    } else {
                        Vec::new()
                    };

                    // Project global selection range onto this line
                    let selection_local = if !selected_range.is_empty()
                        && selected_range.start <= line_range.end
                        && selected_range.end >= line_range.start
                    {
                        let s = selected_range.start.saturating_sub(line_range.start);
                        let e = selected_range
                            .end
                            .min(line_range.end)
                            .saturating_sub(line_range.start);
                        if s < e { Some(s..e) } else { None }
                    } else {
                        None
                    };

                    let caret_local = if show_caret
                        && cursor_offset >= line_range.start
                        && cursor_offset <= line_range.end
                    {
                        Some(cursor_offset - line_range.start)
                    } else {
                        None
                    };

                    // Project search matches overlapping this line
                    let mut line_search = Vec::new();
                    if !search_matches.is_empty() {
                        for (match_idx, m) in search_matches.iter().enumerate() {
                            if m.end <= line_range.start {
                                continue;
                            }
                            if m.start >= line_range.end {
                                break;
                            }
                            let s = m.start.saturating_sub(line_range.start);
                            let e = m.end.min(line_range.end).saturating_sub(line_range.start);
                            if s < e {
                                line_search.push((s..e, active_match_index == Some(match_idx)));
                            }
                        }
                    }

                    let line_el = CodeLineElement {
                        state: state_list.clone(),
                        line_range,
                        line_text,
                        is_placeholder: is_placeholder_row,
                        spans,
                        search_highlights: line_search,
                        selection_local,
                        caret_local,
                        theme: theme_list.clone(),
                        monospace,
                        font_family_override: font_family_override.clone(),
                        font_size,
                        disabled,
                    };

                    let mut row_div = div()
                        .w_full()
                        .h(px(EDITOR_LINE_HEIGHT_PX))
                        .flex()
                        .flex_row()
                        .items_center();

                    if show_line_numbers {
                        row_div = row_div.child(
                            div()
                                .w(gutter_width)
                                .h_full()
                                .pr(px(10.0))
                                .pl(px(6.0))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_end()
                                .border_r_1()
                                .border_color(theme_list.border.subtle)
                                .font(gpui::Font {
                                    features: tabular_features(),
                                    ..theme_list.typography.mono_font(FontWeight::NORMAL)
                                })
                                .text_xs()
                                .text_color(theme_list.text.muted)
                                .child(format!("{}", row + 1)),
                        );
                    }

                    row_div = row_div.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .px(px(10.0))
                            .child(line_el),
                    );
                    rows.push(row_div);
                }

                rows
            },
        )
        .track_scroll(&scroll_handle)
        .flex_1()
        .size_full();

        let state_key = self.state.clone();
        let state_down = self.state.clone();

        let mut root = div()
            .id("orbit-code-editor")
            .track_focus(&focus_handle)
            .relative()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(style.bg)
            .cursor(if self.disabled {
                CursorStyle::Arrow
            } else {
                CursorStyle::IBeam
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !disabled {
                    state_down.update(cx, |st, cx| {
                        st.search_input_focused = false;
                        window.focus(&st.focus_handle, cx);
                    });
                }
            })
            .on_key_down(move |event, window, cx| {
                let consumed = state_key.update(cx, |st, cx| {
                    st.handle_key_down(event, effective_readonly, window, cx)
                });
                if consumed {
                    cx.stop_propagation();
                }
            });

        if self.size_full {
            root = root.size_full();
        } else {
            root = root.w_full();
        }
        if let Some(h) = self.height {
            root = root.h(h);
        }
        if self.bordered {
            root = root
                .rounded(theme.control_radius())
                .border_1()
                .border_color(style.border_color);
        }

        if search_open {
            root = root.child(render_search_bar(
                &self.state,
                &search_query,
                search_match_count,
                active_match_index,
                &theme,
            ));
        }

        root = root
            .child(EditorInputHandlerElement {
                state: self.state.clone(),
                focus_handle,
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .py(px(4.0))
                    .child(list)
                    .child(Scrollbar::vertical(&scroll_handle)),
            );

        root
    }
}

/// Multi-line plain-text input built directly on [`CodeEditor`] with line numbers and search off.
#[derive(IntoElement)]
pub struct Textarea {
    inner: CodeEditor,
}

impl Textarea {
    /// Creates a [`Textarea`] view bound to `state`.
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            inner: CodeEditor::new(state)
                .line_numbers(false)
                .monospace(false)
                .bordered(true)
                .h(px(88.0)),
        }
    }

    /// Sets an explicit height in pixels.
    pub fn h(mut self, height: Pixels) -> Self {
        self.inner = self.inner.h(height);
        self
    }

    /// Uses compact typography.
    pub fn small(mut self) -> Self {
        self.inner = self.inner.small();
        self
    }

    /// Disables user edits and dims typography.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.inner = self.inner.disabled(disabled);
        self
    }

    /// Overrides the font family (e.g. monospace for PEM keys or bearer tokens).
    pub fn font_family(mut self, family: impl Into<SharedString>) -> Self {
        self.inner = self.inner.font_family(family);
        self
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.inner.render(window, cx)
    }
}
