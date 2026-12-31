use std::ops::Range;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId,
    ElementInputHandler, Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable,
    FontWeight, GlobalElementId, IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point, RenderOnce, Rgba, ShapedLine,
    SharedString, Style, Subscription, TextRun, UTF16Selection, UnderlineStyle, Window, div, fill,
    point, prelude::*, px, relative, size,
};

use crate::components::{TRANSPARENT_RGBA, render_shortcut_chip};
use crate::theme::{OrbitTheme, apply_text_step, rgba_hex};

/// Callback invoked when an [`Input`] or [`SearchInput`] clear button is triggered.
pub type InputClearHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Events emitted by [`InputState`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputEvent {
    Focus,
    Blur,
    Change,
    PressEnter { secondary: bool, shift: bool },
}

/// Step direction emitted by [`NumberInput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepAction {
    Increment,
    Decrement,
}

/// Events emitted by [`InputState`] when stepped through a [`NumberInput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberInputEvent {
    Step(StepAction),
}

/// Density and padding variants for [`Input`], [`SearchInput`], and [`NumberInput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum InputSize {
    Xs,
    Sm,
    #[default]
    Md,
}

/// Resolved token colors and border width for rendering an [`Input`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InputStyle {
    pub bg: Rgba,
    pub border_color: Rgba,
    pub border_width: Pixels,
    pub text_color: Rgba,
}

/// Resolves background, border color, focus ring width, and text color for an [`Input`].
pub fn resolve_input_style(focused: bool, disabled: bool, theme: &OrbitTheme) -> InputStyle {
    let bg = if theme.is_dark {
        rgba_hex(0xffffff, 0.08)
    } else {
        rgba_hex(0xffffff, 0.65)
    };

    if disabled {
        return InputStyle {
            bg: if theme.is_dark {
                rgba_hex(0xffffff, 0.04)
            } else {
                rgba_hex(0x0f172a, 0.04)
            },
            border_color: theme.control_border(),
            border_width: theme.border_width.hairline,
            text_color: theme.text.disabled,
        };
    }

    if focused {
        InputStyle {
            bg,
            border_color: theme.accent.accent,
            border_width: theme.border_width.focus,
            text_color: theme.text.primary,
        }
    } else {
        InputStyle {
            bg,
            border_color: theme.control_border(),
            border_width: theme.border_width.hairline,
            text_color: theme.text.primary,
        }
    }
}

const MAX_UNDO_HISTORY: usize = 100;
const MASK_BULLET: char = '•';

#[derive(Clone, Debug, PartialEq, Eq)]
struct InputSnapshot {
    value: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
}

/// Alias matching Orbit's text input terminology.
pub type TextInputState = InputState;

/// Native GPUI state entity backing [`Input`], [`SearchInput`], and [`NumberInput`].
///
/// Implements [`EntityInputHandler`] for full IME, cursor/selection, clipboard, and undo/redo support.
pub struct InputState {
    focus_handle: FocusHandle,
    value: SharedString,
    placeholder: SharedString,
    masked: bool,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    undo_stack: Vec<InputSnapshot>,
    redo_stack: Vec<InputSnapshot>,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    scroll_offset_x: Pixels,
    is_selecting: bool,
    _focus_subscriptions: [Subscription; 2],
}

impl InputState {
    /// Creates an empty input state with its own GPUI [`FocusHandle`] and focus/blur events.
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        let on_focus = cx.on_focus(&focus_handle, window, |_this, _window, cx| {
            cx.emit(InputEvent::Focus);
            cx.notify();
        });
        let on_blur = cx.on_blur(&focus_handle, window, |this, _window, cx| {
            this.is_selecting = false;
            this.marked_range = None;
            cx.emit(InputEvent::Blur);
            cx.notify();
        });

        Self {
            focus_handle,
            value: SharedString::default(),
            placeholder: SharedString::default(),
            masked: false,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_layout: None,
            last_bounds: None,
            scroll_offset_x: px(0.0),
            is_selecting: false,
            _focus_subscriptions: [on_focus, on_blur],
        }
    }

    /// Sets the placeholder text displayed when the input is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Updates the placeholder text dynamically without resetting focus or value.
    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        let next = placeholder.into();
        if self.placeholder != next {
            self.placeholder = next;
            cx.notify();
        }
    }

    /// Sets an initial default value without emitting a change event.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        let value = sanitize_single_line(&value.into());
        let len = value.len();
        self.value = SharedString::from(value);
        self.selected_range = len..len;
        self.selection_reversed = false;
        self
    }

    /// Enables or disables password masking (`•` bullets).
    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// Returns whether the input text is currently masked.
    pub fn is_masked(&self) -> bool {
        self.masked
    }

    /// Updates password masking dynamically and triggers a repaint.
    pub fn set_masked(&mut self, masked: bool, cx: &mut Context<Self>) {
        if self.masked != masked {
            self.masked = masked;
            self.last_layout = None;
            cx.notify();
        }
    }

    /// Returns the current text value.
    pub fn value(&self) -> &SharedString {
        &self.value
    }

    /// Returns the configured placeholder text.
    pub fn placeholder_text(&self) -> &SharedString {
        &self.placeholder
    }

    /// Returns the active UTF-8 byte selection range inside [`Self::value`].
    pub fn selected_range(&self) -> Range<usize> {
        self.selected_range.clone()
    }

    /// Moves keyboard focus to this input's [`FocusHandle`].
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus_handle.focus(window, cx);
    }

    /// Replaces the text value, places the caret at the end, and emits [`InputEvent::Change`].
    pub fn set_value(
        &mut self,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = sanitize_single_line(&value.into());
        let len = next.len();
        self.value = SharedString::from(next);
        self.selected_range = len..len;
        self.selection_reversed = false;
        self.marked_range = None;
        self.scroll_offset_x = px(0.0);
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change);
        cx.notify();
    }

    /// Selects the entire current text value.
    pub fn select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = 0..self.value.len();
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    /// Emits a [`NumberInputEvent::Step`] event for subscribers attached to this input state.
    pub fn emit_step(&mut self, action: StepAction, cx: &mut Context<Self>) {
        cx.emit(NumberInputEvent::Step(action));
    }

    /// Reverts the most recent edit, if any.
    pub fn undo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(prev) = self.undo_stack.pop() else {
            return;
        };
        self.redo_stack.push(self.snapshot());
        self.apply_snapshot(prev, window, cx);
    }

    /// Reapplies the most recently undone edit, if any.
    pub fn redo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(next) = self.redo_stack.pop() else {
            return;
        };
        self.undo_stack.push(self.snapshot());
        self.apply_snapshot(next, window, cx);
    }

    fn snapshot(&self) -> InputSnapshot {
        InputSnapshot {
            value: self.value.clone(),
            selected_range: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
        }
    }

    fn push_undo_snapshot(&mut self) {
        if self.undo_stack.len() >= MAX_UNDO_HISTORY {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(self.snapshot());
        self.redo_stack.clear();
    }

    fn apply_snapshot(
        &mut self,
        snapshot: InputSnapshot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.value = snapshot.value;
        let len = self.value.len();
        self.selected_range = snapshot.selected_range.start.min(len)..snapshot.selected_range.end.min(len);
        self.selection_reversed = snapshot.selection_reversed;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change);
        cx.notify();
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        let clamped = self.clamp_char_boundary(offset);
        self.selected_range = clamped..clamped;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        let clamped = self.clamp_char_boundary(offset);
        if self.selection_reversed {
            self.selected_range.start = clamped;
        } else {
            self.selected_range.end = clamped;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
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

    fn previous_word_boundary(&self, offset: usize) -> usize {
        let clamped = self.clamp_char_boundary(offset);
        let mut iter = self.value[..clamped].char_indices().rev().peekable();
        while let Some(&(_, ch)) = iter.peek() {
            if !is_word_char(ch) {
                iter.next();
            } else {
                break;
            }
        }
        let mut result = 0;
        for (idx, ch) in iter {
            if !is_word_char(ch) {
                break;
            }
            result = idx;
        }
        result
    }

    fn next_word_boundary(&self, offset: usize) -> usize {
        let clamped = self.clamp_char_boundary(offset);
        let mut iter = self.value[clamped..].char_indices().peekable();
        while let Some(&(_, ch)) = iter.peek() {
            if !is_word_char(ch) {
                iter.next();
            } else {
                break;
            }
        }
        for (rel_idx, ch) in iter {
            if !is_word_char(ch) {
                return clamped + rel_idx;
            }
        }
        self.value.len()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for ch in self.value.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }
        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let clamped = self.clamp_char_boundary(offset);
        self.value[..clamped].encode_utf16().count()
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn display_text(&self) -> SharedString {
        if self.masked {
            let bullet_str: String = self.value.chars().map(|_| MASK_BULLET).collect();
            SharedString::from(bullet_str)
        } else {
            self.value.clone()
        }
    }

    fn value_offset_to_display_offset(&self, value_offset: usize) -> usize {
        let clamped = self.clamp_char_boundary(value_offset);
        if !self.masked {
            return clamped;
        }
        let char_count = self.value[..clamped].chars().count();
        char_count * MASK_BULLET.len_utf8()
    }

    fn display_offset_to_value_offset(&self, display_offset: usize) -> usize {
        if !self.masked {
            return self.clamp_char_boundary(display_offset);
        }
        let bullet_len = MASK_BULLET.len_utf8();
        let char_index = display_offset / bullet_len;
        self.value
            .char_indices()
            .nth(char_index)
            .map(|(idx, _)| idx)
            .unwrap_or(self.value.len())
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.value.is_empty() {
            return 0;
        }
        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return self.value.len();
        };
        let x = position.x - bounds.left() + self.scroll_offset_x;
        let display_index = line.closest_index_for_x(x.max(px(0.0)));
        self.display_offset_to_value_offset(display_index)
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus_handle.focus(window, cx);
        self.is_selecting = true;
        if event.click_count >= 2 {
            self.select_all(window, cx);
            return;
        }
        let offset = self.index_for_mouse_position(event.position);
        if event.modifiers.shift {
            self.select_to(offset, window, cx);
        } else {
            self.move_to(offset, window, cx);
        }
    }

    fn on_mouse_up(&mut self, _event: &MouseUpEvent) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            let offset = self.index_for_mouse_position(event.position);
            self.select_to(offset, window, cx);
        }
    }

    fn replace_utf8_range(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        record_undo: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start = self.clamp_char_boundary(range.start);
        let end = self.clamp_char_boundary(range.end.max(start));
        let clean = sanitize_single_line(new_text);

        if record_undo {
            self.push_undo_snapshot();
        }

        let mut next = String::with_capacity(self.value.len() - (end - start) + clean.len());
        next.push_str(&self.value[..start]);
        next.push_str(&clean);
        next.push_str(&self.value[end..]);

        let caret = start + clean.len();
        self.value = SharedString::from(next);
        self.selected_range = caret..caret;
        self.selection_reversed = false;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change);
        cx.notify();
    }

    fn copy_selection(&self, cx: &mut Context<Self>) {
        if self.masked || self.selected_range.is_empty() {
            return;
        }
        cx.write_to_clipboard(ClipboardItem::new_string(
            self.value[self.selected_range.clone()].to_string(),
        ));
    }

    fn cut_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            return;
        }
        if !self.masked {
            self.copy_selection(cx);
        }
        self.replace_utf8_range(self.selected_range.clone(), "", true, window, cx);
    }

    fn paste_clipboard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let range = self
                .marked_range
                .clone()
                .unwrap_or_else(|| self.selected_range.clone());
            self.replace_utf8_range(range, &text, true, window, cx);
        }
    }

    fn backspace(&mut self, word: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            self.replace_utf8_range(self.selected_range.clone(), "", true, window, cx);
            return;
        }
        let cursor = self.cursor_offset();
        let prev = if word {
            self.previous_word_boundary(cursor)
        } else {
            self.previous_char_boundary(cursor)
        };
        if prev < cursor {
            self.replace_utf8_range(prev..cursor, "", true, window, cx);
        }
    }

    fn delete(&mut self, word: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            self.replace_utf8_range(self.selected_range.clone(), "", true, window, cx);
            return;
        }
        let cursor = self.cursor_offset();
        let next = if word {
            self.next_word_boundary(cursor)
        } else {
            self.next_char_boundary(cursor)
        };
        if next > cursor {
            self.replace_utf8_range(cursor..next, "", true, window, cx);
        }
    }

    /// Handles navigation, editing, clipboard, undo/redo, and enter keys.
    ///
    /// Returns `true` when the keystroke was consumed and should not propagate.
    /// Printable characters are left unconsumed so GPUI routes them through
    /// [`EntityInputHandler::replace_text_in_range`] without double-inserting.
    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        is_number: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let keystroke = &event.keystroke;
        let mods = keystroke.modifiers;
        let primary_cmd = if cfg!(target_os = "macos") {
            mods.platform
        } else {
            mods.control
        };
        let word_mod = if cfg!(target_os = "macos") {
            mods.alt
        } else {
            mods.control
        };

        if primary_cmd && !mods.alt {
            match keystroke.key.as_str() {
                "a" => {
                    self.select_all(window, cx);
                    return true;
                }
                "c" => {
                    self.copy_selection(cx);
                    return true;
                }
                "x" => {
                    self.cut_selection(window, cx);
                    return true;
                }
                "v" => {
                    self.paste_clipboard(window, cx);
                    return true;
                }
                "z" if mods.shift => {
                    self.redo(window, cx);
                    return true;
                }
                "z" => {
                    self.undo(window, cx);
                    return true;
                }
                "y" if !cfg!(target_os = "macos") => {
                    self.redo(window, cx);
                    return true;
                }
                _ => {}
            }
        }

        match keystroke.key.as_str() {
            "backspace" => {
                self.backspace(word_mod, window, cx);
                true
            }
            "delete" => {
                self.delete(word_mod, window, cx);
                true
            }
            "left" => {
                let target = if word_mod {
                    self.previous_word_boundary(self.cursor_offset())
                } else if !mods.shift && !self.selected_range.is_empty() {
                    self.selected_range.start
                } else {
                    self.previous_char_boundary(self.cursor_offset())
                };
                if mods.shift {
                    self.select_to(target, window, cx);
                } else {
                    self.move_to(target, window, cx);
                }
                true
            }
            "right" => {
                let target = if word_mod {
                    self.next_word_boundary(self.cursor_offset())
                } else if !mods.shift && !self.selected_range.is_empty() {
                    self.selected_range.end
                } else {
                    self.next_char_boundary(self.cursor_offset())
                };
                if mods.shift {
                    self.select_to(target, window, cx);
                } else {
                    self.move_to(target, window, cx);
                }
                true
            }
            "home" => {
                if mods.shift {
                    self.select_to(0, window, cx);
                } else {
                    self.move_to(0, window, cx);
                }
                true
            }
            "end" => {
                let len = self.value.len();
                if mods.shift {
                    self.select_to(len, window, cx);
                } else {
                    self.move_to(len, window, cx);
                }
                true
            }
            "up" if is_number => {
                self.emit_step(StepAction::Increment, cx);
                true
            }
            "down" if is_number => {
                self.emit_step(StepAction::Decrement, cx);
                true
            }
            "enter" => {
                cx.emit(InputEvent::PressEnter {
                    secondary: mods.secondary(cx),
                    shift: mods.shift,
                });
                true
            }
            _ => false,
        }
    }
}

impl EventEmitter<InputEvent> for InputState {}
impl EventEmitter<NumberInputEvent> for InputState {}

impl Focusable for InputState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for InputState {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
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

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.value.encode_utf16().count())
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

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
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
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());
        let start = self.clamp_char_boundary(range.start);
        let end = self.clamp_char_boundary(range.end.max(start));
        let clean = sanitize_single_line(new_text);

        let mut next = String::with_capacity(self.value.len() - (end - start) + clean.len());
        next.push_str(&self.value[..start]);
        next.push_str(&clean);
        next.push_str(&self.value[end..]);
        self.value = SharedString::from(next);

        if !clean.is_empty() {
            self.marked_range = Some(start..start + clean.len());
        } else {
            self.marked_range = None;
        }

        let insertion_start_utf16 = self.offset_to_utf16(start);
        let inserted_len_utf16 = clean.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|selected| {
                self.range_from_utf16(
                    &(insertion_start_utf16 + selected.start.min(inserted_len_utf16)
                        ..insertion_start_utf16 + selected.end.min(inserted_len_utf16)),
                )
            })
            .unwrap_or_else(|| start + clean.len()..start + clean.len());
        self.selection_reversed = false;

        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let last_layout = self.last_layout.as_ref()?;
        let range = self.range_from_utf16(&range_utf16);
        let start_x = last_layout.x_for_index(self.value_offset_to_display_offset(range.start))
            - self.scroll_offset_x;
        let end_x = last_layout.x_for_index(self.value_offset_to_display_offset(range.end))
            - self.scroll_offset_x;
        Some(Bounds::from_corners(
            point(bounds.left() + start_x, bounds.top()),
            point(bounds.left() + end_x, bounds.bottom()),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let line_point = self.last_bounds?.localize(&point)?;
        let last_layout = self.last_layout.as_ref()?;
        let display_idx =
            last_layout.closest_index_for_x((line_point.x + self.scroll_offset_x).max(px(0.0)));
        let utf8_idx = self.display_offset_to_value_offset(display_idx);
        Some(self.offset_to_utf16(utf8_idx))
    }
}

fn sanitize_single_line(raw: &str) -> String {
    raw.chars()
        .filter(|&ch| ch != '\r' && ch != '\n')
        .collect()
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_' || ch == '-'
}

/// Creates a GPUI `InputState` entity with an optional placeholder string.
pub fn create_input_state(
    placeholder: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    let placeholder: SharedString = placeholder.into();
    cx.new(|cx| {
        let state = InputState::new(window, cx);
        if placeholder.is_empty() {
            state
        } else {
            state.placeholder(placeholder)
        }
    })
}

/// Clears the text inside `state`.
pub fn clear_input(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    state.update(cx, |input, cx| {
        input.set_value("", window, cx);
    });
}

/// Moves keyboard focus to `state`.
pub fn focus_input(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    input_focus_handle(state, cx).focus(window, cx);
}

/// Returns the `FocusHandle` associated with `state`.
pub fn input_focus_handle(state: &Entity<InputState>, cx: &App) -> FocusHandle {
    state.read(cx).focus_handle(cx)
}

struct InputTextElement {
    state: Entity<InputState>,
    disabled: bool,
    text_color: Rgba,
    placeholder_color: Rgba,
    selection_bg: Rgba,
    caret_color: Rgba,
}

struct InputTextPrepaint {
    line: Option<ShapedLine>,
    scroll_offset_x: Pixels,
    selection: Option<PaintQuad>,
    cursor: Option<PaintQuad>,
}

impl Element for InputTextElement {
    type RequestLayoutState = ();
    type PrepaintState = InputTextPrepaint;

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
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let style = window.text_style();
        let (
            display_text,
            placeholder,
            is_empty,
            selected_display_range,
            cursor_display_offset,
            marked_display_range,
            prev_scroll,
        ) = {
            let input = self.state.read(cx);
            let is_empty = input.value.is_empty();
            let display = input.display_text();
            let sel = input.value_offset_to_display_offset(input.selected_range.start)
                ..input.value_offset_to_display_offset(input.selected_range.end);
            let cursor = input.value_offset_to_display_offset(input.cursor_offset());
            let marked = input.marked_range.as_ref().map(|r| {
                input.value_offset_to_display_offset(r.start)
                    ..input.value_offset_to_display_offset(r.end)
            });
            (
                display,
                input.placeholder.clone(),
                is_empty,
                sel,
                cursor,
                marked,
                input.scroll_offset_x,
            )
        };

        let (shown_text, color) = if is_empty {
            (placeholder, self.placeholder_color.into())
        } else {
            (display_text, self.text_color.into())
        };

        let base_run = TextRun {
            len: shown_text.len(),
            font: style.font(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };

        let runs = if !is_empty
            && let Some(marked) = marked_display_range
            && marked.end <= shown_text.len()
        {
            vec![
                TextRun {
                    len: marked.start,
                    ..base_run.clone()
                },
                TextRun {
                    len: marked.end - marked.start,
                    underline: Some(UnderlineStyle {
                        color: Some(color),
                        thickness: px(1.0),
                        wavy: false,
                    }),
                    ..base_run.clone()
                },
                TextRun {
                    len: shown_text.len() - marked.end,
                    ..base_run
                },
            ]
            .into_iter()
            .filter(|run| run.len > 0)
            .collect()
        } else if shown_text.is_empty() {
            Vec::new()
        } else {
            vec![base_run]
        };

        let font_size = style.font_size.to_pixels(window.rem_size());
        let line = window
            .text_system()
            .shape_line(shown_text, font_size, &runs, None);

        let cursor_x = if is_empty {
            px(0.0)
        } else {
            line.x_for_index(cursor_display_offset)
        };
        let viewport_w = bounds.size.width.max(px(1.0));
        let mut scroll_offset_x = prev_scroll;
        if cursor_x - scroll_offset_x > viewport_w - px(2.0) {
            scroll_offset_x = (cursor_x - viewport_w + px(8.0)).max(px(0.0));
        } else if cursor_x < scroll_offset_x {
            scroll_offset_x = cursor_x.max(px(0.0));
        }
        if line.width <= viewport_w {
            scroll_offset_x = px(0.0);
        }

        let (selection, cursor) = if is_empty || selected_display_range.is_empty() {
            let caret_x = (bounds.left() + cursor_x - scroll_offset_x).max(bounds.left());
            (
                None,
                Some(fill(
                    Bounds::new(
                        point(caret_x, bounds.top() + px(1.0)),
                        size(px(1.5), (bounds.size.height - px(2.0)).max(px(10.0))),
                    ),
                    self.caret_color,
                )),
            )
        } else {
            let sel_start = (bounds.left()
                + line.x_for_index(selected_display_range.start)
                - scroll_offset_x)
                .clamp(bounds.left(), bounds.right());
            let sel_end = (bounds.left()
                + line.x_for_index(selected_display_range.end)
                - scroll_offset_x)
                .clamp(bounds.left(), bounds.right());
            (
                Some(fill(
                    Bounds::from_corners(
                        point(sel_start, bounds.top()),
                        point(sel_end, bounds.bottom()),
                    ),
                    self.selection_bg,
                )),
                None,
            )
        };

        InputTextPrepaint {
            line: Some(line),
            scroll_offset_x,
            selection,
            cursor,
        }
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
        let focus_handle = self.state.read(cx).focus_handle.clone();
        if !self.disabled {
            window.handle_input(
                &focus_handle,
                ElementInputHandler::new(bounds, self.state.clone()),
                cx,
            );
        }

        if let Some(selection) = prepaint.selection.take() {
            window.paint_quad(selection);
        }

        if let Some(line) = prepaint.line.take() {
            let origin = point(bounds.left() - prepaint.scroll_offset_x, bounds.top());
            let _ = line.paint(
                origin,
                window.line_height(),
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            );

            self.state.update(cx, |input, _cx| {
                input.last_layout = Some(line);
                input.last_bounds = Some(bounds);
                input.scroll_offset_x = prepaint.scroll_offset_x;
            });
        }

        if !self.disabled
            && focus_handle.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }
    }
}

/// Orbit-themed single-line text input backed directly by GPUI [`EntityInputHandler`].
#[derive(IntoElement)]
pub struct Input {
    id: ElementId,
    state: Entity<InputState>,
    size: InputSize,
    disabled: bool,
    clearable: bool,
    mask_toggle: bool,
    bordered: bool,
    appearance: bool,
    is_number: bool,
    prefix_text: Option<SharedString>,
    prefix_element: Option<AnyElement>,
    suffix_element: Option<AnyElement>,
    shortcut_hint: Option<SharedString>,
    on_clear: Option<InputClearHandler>,
}

impl Input {
    /// Creates a medium input bound to `state`.
    pub fn new(id: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            size: InputSize::Md,
            disabled: false,
            clearable: false,
            mask_toggle: false,
            bordered: true,
            appearance: true,
            is_number: false,
            prefix_text: None,
            prefix_element: None,
            suffix_element: None,
            shortcut_hint: None,
            on_clear: None,
        }
    }

    /// Sets the input height and horizontal padding (`Xs`, `Sm`, or `Md`).
    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    /// Convenience shorthand for [`InputSize::Sm`].
    pub fn small(mut self) -> Self {
        self.size = InputSize::Sm;
        self
    }

    /// Convenience shorthand for [`InputSize::Xs`].
    pub fn xsmall(mut self) -> Self {
        self.size = InputSize::Xs;
        self
    }

    /// Disables text editing and clear interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows an inline clear button whenever the field contains text.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Alias for [`Self::clearable`].
    pub fn cleanable(self, cleanable: bool) -> Self {
        self.clearable(cleanable)
    }

    /// Shows an inline button to toggle password masking on `state`.
    pub fn mask_toggle(mut self, enabled: bool) -> Self {
        self.mask_toggle = enabled;
        self
    }

    /// Controls whether the input draws its outer border.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Controls whether the input paints its translucent background chrome.
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    /// Renders a muted prefix label inside the leading edge of the input frame.
    pub fn prefix_text(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix_text = Some(prefix.into());
        self
    }

    /// Renders an arbitrary leading element (such as an icon) inside the input frame.
    pub fn prefix(mut self, prefix: impl IntoElement) -> Self {
        self.prefix_element = Some(prefix.into_any_element());
        self
    }

    /// Renders an arbitrary trailing element inside the input frame.
    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix_element = Some(suffix.into_any_element());
        self
    }

    /// Renders a monospace shortcut hint chip inside the trailing edge when empty.
    pub fn shortcut_hint(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut_hint = Some(shortcut.into());
        self
    }

    /// Registers an optional callback invoked after the clear button clears the field.
    pub fn on_clear(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_clear = Some(Rc::new(handler));
        self
    }
}

fn render_clear_button(
    input_id: ElementId,
    state: Entity<InputState>,
    on_clear: Option<InputClearHandler>,
    theme: &OrbitTheme,
) -> impl IntoElement {
    let hover_bg = theme.surface.bg_hover;
    let hover_fg = theme.text.primary;
    apply_text_step(div(), theme.typography.size_xs)
        .id((input_id, "clear"))
        .debug_selector(|| "orbit-input-clear".to_string())
        .font(theme.typography.ui_font(FontWeight::MEDIUM))
        .text_color(theme.text.muted)
        .px(theme.spacing.xs)
        .py(px(2.0))
        .rounded(theme.radius.control)
        .cursor_pointer()
        .flex_shrink_0()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .on_mouse_down(MouseButton::Left, |_event, _window, cx| {
            cx.stop_propagation();
        })
        .on_click(move |_event, window, cx| {
            clear_input(&state, window, cx);
            if let Some(handler) = &on_clear {
                handler(window, cx);
            }
        })
        .child("×")
}

fn render_mask_toggle_button(
    input_id: ElementId,
    state: Entity<InputState>,
    is_masked: bool,
    theme: &OrbitTheme,
) -> impl IntoElement {
    let hover_bg = theme.surface.bg_hover;
    let hover_fg = theme.text.primary;
    let label = if is_masked { "Show" } else { "Hide" };
    apply_text_step(div(), theme.typography.size_3xs)
        .id((input_id, "mask-toggle"))
        .font(theme.typography.ui_font(FontWeight::MEDIUM))
        .text_color(theme.text.muted)
        .px(theme.spacing.xs)
        .py(px(2.0))
        .rounded(theme.radius.control)
        .cursor_pointer()
        .flex_shrink_0()
        .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
        .on_mouse_down(MouseButton::Left, |_event, _window, cx| {
            cx.stop_propagation();
        })
        .on_click(move |_event, _window, cx| {
            state.update(cx, |input, cx| {
                input.set_masked(!input.is_masked(), cx);
            });
        })
        .child(label)
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let focus_handle = input_focus_handle(&self.state, cx);
        let focused = !self.disabled && focus_handle.is_focused(window);
        let style = resolve_input_style(focused, self.disabled, &theme);

        let (has_value, is_masked) = {
            let state = self.state.read(cx);
            (!state.value.is_empty(), state.masked)
        };

        let (height, padding_x, text_step) = match self.size {
            InputSize::Xs => (
                px(24.0),
                theme.typography.control_padding_x_sm,
                theme.typography.size_xs,
            ),
            InputSize::Sm => (
                theme.typography.control_height_sm,
                theme.typography.control_padding_x_sm,
                theme.typography.size_xs,
            ),
            InputSize::Md => (
                theme.typography.control_height_md,
                theme.typography.control_padding_x_md,
                theme.typography.size_sm,
            ),
        };

        let bg = if self.appearance {
            style.bg
        } else {
            TRANSPARENT_RGBA
        };

        let mut frame = div()
            .id(self.id.clone())
            .w_full()
            .h(height)
            .px(padding_x)
            .bg(bg)
            .rounded(theme.control_radius())
            .flex()
            .flex_row()
            .items_center()
            .gap(theme.spacing.xs);

        if self.bordered && self.appearance {
            frame = frame
                .border(style.border_width)
                .border_color(style.border_color);
        }

        if self.disabled {
            frame = frame.cursor_default();
        } else {
            let down_state = self.state.clone();
            let up_state = self.state.clone();
            let move_state = self.state.clone();
            let key_state = self.state.clone();
            let is_number = self.is_number;
            frame = frame
                .track_focus(&focus_handle)
                .cursor(CursorStyle::IBeam)
                .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                    cx.stop_propagation();
                    down_state.update(cx, |input, cx| input.on_mouse_down(event, window, cx));
                })
                .on_mouse_up(MouseButton::Left, move |event, _window, cx| {
                    up_state.update(cx, |input, _cx| input.on_mouse_up(event));
                })
                .on_mouse_move(move |event, window, cx| {
                    move_state.update(cx, |input, cx| input.on_mouse_move(event, window, cx));
                })
                .on_key_down(move |event, window, cx| {
                    let consumed = key_state.update(cx, |input, cx| {
                        input.handle_key_down(event, is_number, window, cx)
                    });
                    if consumed {
                        cx.stop_propagation();
                    }
                });
        }

        if let Some(prefix_el) = self.prefix_element {
            frame = frame.child(div().flex_shrink_0().flex().items_center().child(prefix_el));
        } else if let Some(prefix) = self.prefix_text {
            let prefix_color = if self.disabled {
                theme.text.disabled
            } else {
                theme.text.muted
            };
            frame = frame.child(
                apply_text_step(div(), theme.typography.size_xs)
                    .font(theme.typography.ui_font(FontWeight::MEDIUM))
                    .text_color(prefix_color)
                    .flex_shrink_0()
                    .child(prefix),
            );
        }

        let placeholder_color = if self.disabled {
            theme.text.disabled
        } else {
            theme.text.muted
        };

        let text_container = apply_text_step(div(), text_step)
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .font(theme.typography.ui_font(FontWeight::NORMAL))
            .text_color(style.text_color)
            .child(InputTextElement {
                state: self.state.clone(),
                disabled: self.disabled,
                text_color: style.text_color,
                placeholder_color,
                selection_bg: theme.accent.selection,
                caret_color: theme.accent.accent,
            });

        frame = frame.child(text_container);

        if self.mask_toggle && !self.disabled {
            frame = frame.child(render_mask_toggle_button(
                self.id.clone(),
                self.state.clone(),
                is_masked,
                &theme,
            ));
        }

        if self.clearable && !self.disabled && has_value {
            frame = frame.child(render_clear_button(
                self.id,
                self.state,
                self.on_clear,
                &theme,
            ));
        } else if let Some(shortcut) = self.shortcut_hint {
            let shortcut_fg = if self.disabled {
                theme.text.disabled
            } else {
                theme.text.muted
            };
            let shortcut_bg = if theme.is_dark {
                rgba_hex(0xffffff, 0.10)
            } else {
                rgba_hex(0x0f172a, 0.07)
            };
            frame = frame.child(render_shortcut_chip(
                shortcut,
                shortcut_fg,
                shortcut_bg,
                Some(theme.control_border()),
                &theme,
            ));
        }

        if let Some(suffix_el) = self.suffix_element {
            frame = frame.child(div().flex_shrink_0().flex().items_center().child(suffix_el));
        }

        frame
    }
}

/// Numeric text input with integrated `-` / `+` stepper buttons and Up/Down arrow stepping.
#[derive(IntoElement)]
pub struct NumberInput {
    id: ElementId,
    state: Entity<InputState>,
    size: InputSize,
    disabled: bool,
    bordered: bool,
}

impl NumberInput {
    /// Creates a numeric input bound to `state`.
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            id: ElementId::NamedInteger(
                SharedString::new_static("orbit-number-input"),
                state.entity_id().as_u64(),
            ),
            state: state.clone(),
            size: InputSize::Md,
            disabled: false,
            bordered: true,
        }
    }

    /// Overrides the element ID of the numeric input.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the input density (`Xs`, `Sm`, or `Md`).
    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    /// Convenience shorthand for [`InputSize::Sm`].
    pub fn small(mut self) -> Self {
        self.size = InputSize::Sm;
        self
    }

    /// Disables text editing and stepper buttons.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether the outer border is painted.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
}

fn render_step_button(
    id: ElementId,
    label: &'static str,
    disabled: bool,
    state: Entity<InputState>,
    action: StepAction,
    theme: &OrbitTheme,
) -> impl IntoElement {
    let hover_bg = theme.surface.bg_hover;
    let fg = if disabled {
        theme.text.disabled
    } else {
        theme.text.secondary
    };
    let hover_fg = theme.text.primary;

    let mut btn = apply_text_step(div(), theme.typography.size_xs)
        .id(id)
        .w(px(18.0))
        .h(px(18.0))
        .rounded(theme.radius.control)
        .flex()
        .items_center()
        .justify_center()
        .font(theme.typography.mono_font(FontWeight::SEMIBOLD))
        .text_color(fg)
        .child(label);

    if !disabled {
        btn = btn
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                state.update(cx, |input, cx| input.emit_step(action, cx));
            });
    }

    btn
}

impl RenderOnce for NumberInput {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let stepper = div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .child(render_step_button(
                (self.id.clone(), "dec").into(),
                "−",
                self.disabled,
                self.state.clone(),
                StepAction::Decrement,
                &theme,
            ))
            .child(render_step_button(
                (self.id.clone(), "inc").into(),
                "+",
                self.disabled,
                self.state.clone(),
                StepAction::Increment,
                &theme,
            ));

        let mut input = Input::new(self.id, &self.state)
            .size(self.size)
            .disabled(self.disabled)
            .bordered(self.bordered)
            .suffix(stepper);
        input.is_number = true;
        input
    }
}

/// Search-oriented wrapper around [`Input`] with a search prefix and clearable default.
#[derive(IntoElement)]
pub struct SearchInput {
    inner: Input,
}

impl SearchInput {
    /// Creates a clearable search input with a leading `"Search"` prefix.
    pub fn new(id: impl Into<ElementId>, state: &Entity<InputState>) -> Self {
        Self {
            inner: Input::new(id, state).prefix_text("Search").clearable(true),
        }
    }

    /// Sets the search input density (`Xs`, `Sm`, or `Md`).
    pub fn size(mut self, size: InputSize) -> Self {
        self.inner = self.inner.size(size);
        self
    }

    /// Disables editing and clear interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.inner = self.inner.disabled(disabled);
        self
    }

    /// Overrides whether the inline clear button is shown when non-empty.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.inner = self.inner.clearable(clearable);
        self
    }

    /// Displays an optional keyboard shortcut hint chip when empty (e.g. `"/"` or `"⌘K"`).
    pub fn shortcut_hint(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.inner = self.inner.shortcut_hint(shortcut);
        self
    }

    /// Registers a callback invoked after clearing the search input.
    pub fn on_clear(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.inner = self.inner.on_clear(handler);
        self
    }

    /// Returns whether the clear button is enabled.
    pub fn is_clearable(&self) -> bool {
        self.inner.clearable
    }

    /// Returns the configured shortcut hint, if any.
    pub fn shortcut(&self) -> Option<&str> {
        self.inner.shortcut_hint.as_deref()
    }
}

impl RenderOnce for SearchInput {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.inner
    }
}

#[cfg(test)]
#[path = "../tests/input.rs"]
mod tests;
