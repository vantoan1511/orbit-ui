use std::rc::Rc;

use gpui::{
    App, Context, ElementId, Entity, FocusHandle, Focusable, FontWeight, IntoElement,
    KeyDownEvent, MouseButton, Pixels, RenderOnce, Rgba, SharedString, Window, div, prelude::*, px,
};

use crate::components::render_shortcut_chip;
use crate::theme::{OrbitTheme, apply_text_step, rgba_hex};

/// Callback invoked when an [`Input`] or [`SearchInput`] clear button is triggered.
pub type InputClearHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Density and padding variants for [`Input`] and [`SearchInput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum InputSize {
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

/// Native GPUI state entity backing a single-line [`Input`] or [`SearchInput`].
pub struct InputState {
    focus_handle: FocusHandle,
    value: SharedString,
    placeholder: SharedString,
}

impl InputState {
    /// Creates an empty input state with its own GPUI [`FocusHandle`].
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            value: SharedString::default(),
            placeholder: SharedString::default(),
        }
    }

    /// Sets the placeholder text displayed when the input is empty.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Returns the current text value.
    pub fn value(&self) -> &SharedString {
        &self.value
    }

    /// Returns the configured placeholder text.
    pub fn placeholder_text(&self) -> &SharedString {
        &self.placeholder
    }

    /// Replaces the text value and notifies observers.
    pub fn set_value(
        &mut self,
        value: impl Into<SharedString>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.value = value.into();
        cx.notify();
    }

    fn apply_key_down(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if keystroke.modifiers.control || keystroke.modifiers.platform || keystroke.modifiers.alt {
            return;
        }

        if keystroke.key == "backspace" {
            let mut next = self.value.to_string();
            if next.pop().is_some() {
                self.value = SharedString::from(next);
                cx.notify();
            }
            return;
        }

        let inserted = if let Some(ch) = keystroke.key_char.as_deref() {
            Some(ch)
        } else if keystroke.key == "space" {
            Some(" ")
        } else if keystroke.key.chars().count() == 1 {
            Some(keystroke.key.as_str())
        } else {
            None
        };

        if let Some(text) = inserted.filter(|s| !s.chars().any(char::is_control)) {
            let mut next = self.value.to_string();
            next.push_str(text);
            self.value = SharedString::from(next);
            cx.notify();
        }
    }
}

impl Focusable for InputState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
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

/// Orbit-themed single-line text input backed directly by GPUI.
#[derive(IntoElement)]
pub struct Input {
    id: ElementId,
    state: Entity<InputState>,
    size: InputSize,
    disabled: bool,
    clearable: bool,
    prefix_text: Option<SharedString>,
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
            prefix_text: None,
            shortcut_hint: None,
            on_clear: None,
        }
    }

    /// Sets the input height and horizontal padding (`Sm` or `Md`).
    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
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

    /// Renders a muted prefix label inside the leading edge of the input frame.
    pub fn prefix_text(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix_text = Some(prefix.into());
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

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let focus_handle = input_focus_handle(&self.state, cx);
        let focused = !self.disabled && focus_handle.is_focused(window);
        let style = resolve_input_style(focused, self.disabled, &theme);

        let (value, placeholder) = {
            let state = self.state.read(cx);
            (state.value.clone(), state.placeholder.clone())
        };
        let has_value = !value.is_empty();

        let (height, padding_x, text_step) = match self.size {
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

        let mut frame = div()
            .id(self.id.clone())
            .w_full()
            .h(height)
            .px(padding_x)
            .bg(style.bg)
            .border(style.border_width)
            .border_color(style.border_color)
            .rounded(theme.control_radius())
            .flex()
            .flex_row()
            .items_center()
            .gap(theme.spacing.xs);

        if self.disabled {
            frame = frame.cursor_default();
        } else {
            let click_focus = focus_handle.clone();
            let key_state = self.state.clone();
            frame = frame
                .track_focus(&focus_handle)
                .cursor_text()
                .on_mouse_down(MouseButton::Left, move |_event, window, cx| {
                    click_focus.focus(window, cx);
                })
                .on_key_down(move |event, _window, cx| {
                    key_state.update(cx, |input, cx| input.apply_key_down(event, cx));
                });
        }

        if let Some(prefix) = self.prefix_text {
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

        let display_color = if has_value {
            style.text_color
        } else if self.disabled {
            theme.text.disabled
        } else {
            theme.text.muted
        };

        let mut text_row = apply_text_step(div(), text_step)
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .font(theme.typography.ui_font(FontWeight::NORMAL))
            .text_color(display_color)
            .flex()
            .flex_row()
            .items_center();

        if has_value {
            text_row = text_row.child(value);
        }
        if focused {
            text_row = text_row.child(
                div()
                    .w(px(1.5))
                    .h(px(14.0))
                    .bg(theme.accent.accent)
                    .flex_shrink_0(),
            );
        }
        if !has_value {
            text_row = text_row.child(placeholder);
        }

        frame = frame.child(text_row);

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

        frame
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

    /// Sets the search input density (`Sm` or `Md`).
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
