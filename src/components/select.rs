use gpui::{
    Anchor, App, Bounds, Context, ElementId, Entity, EventEmitter, FocusHandle, Focusable,
    FontWeight, IntoElement, KeyDownEvent, MouseButton, Pixels, RenderOnce, SharedString,
    Subscription, Window, anchored, canvas, deferred, div, point, prelude::*, px,
};

use crate::components::glass::GlassSurface;
use crate::components::hover_highlight::{HoverHighlightGroup, HoverHighlightGroupState};
use crate::components::input::{
    Input, InputEvent, InputSize, InputState, clear_input, create_input_state, focus_input,
    resolve_input_style,
};
use crate::components::popover::resolve_popover_anchor_position;
use crate::theme::{GlassTier, OrbitTheme, apply_text_step};

const SELECT_OVERLAY_PRIORITY: usize = 11;
const SELECT_MAX_LIST_HEIGHT_PX: f32 = 240.0;

/// Event emitted by [`SelectState`] when the user confirms an option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectEvent {
    Confirm(Option<SharedString>),
}

/// Interactive state entity backing a searchable [`Select`] dropdown.
pub struct SelectState {
    items: Vec<SharedString>,
    selected_index: Option<usize>,
    searchable: bool,
    open: bool,
    highlighted_filtered: Option<usize>,
    search_input: Entity<InputState>,
    focus_handle: FocusHandle,
    anchor_bounds: Option<Bounds<Pixels>>,
    hover_highlight: Entity<HoverHighlightGroupState>,
    _search_sub: Subscription,
}

impl SelectState {
    /// Creates a select state populated with `items` and an optional initial selection.
    pub fn new(
        items: Vec<SharedString>,
        selected_index: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search_input = create_input_state("Search...", window, cx);
        let search_sub = cx.subscribe_in(
            &search_input,
            window,
            |this, _input, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    let filtered = this.filtered_indices(cx);
                    this.highlighted_filtered = (!filtered.is_empty()).then_some(0);
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    this.confirm_highlighted(window, cx);
                }
                InputEvent::Focus | InputEvent::Blur => {}
            },
        );
        let clamped_selection = selected_index.filter(|&ix| ix < items.len());

        Self {
            items,
            selected_index: clamped_selection,
            searchable: false,
            open: false,
            highlighted_filtered: None,
            search_input,
            focus_handle: cx.focus_handle(),
            anchor_bounds: None,
            hover_highlight: cx.new(|cx| HoverHighlightGroupState::new(cx)),
            _search_sub: search_sub,
        }
    }

    #[cfg(test)]
    pub(crate) fn hover_highlight_state(&self) -> &Entity<HoverHighlightGroupState> {
        &self.hover_highlight
    }

    /// Enables or disables the inline search filter box inside the dropdown.
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// Returns all options in insertion order.
    pub fn items(&self) -> &[SharedString] {
        &self.items
    }

    /// Returns the currently selected item index, if any.
    pub fn selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    /// Returns the currently selected item value, if any.
    pub fn selected_value(&self) -> Option<&SharedString> {
        self.selected_index.and_then(|ix| self.items.get(ix))
    }

    /// Returns whether the dropdown popup is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Replaces the available options while preserving the current selected value if still present.
    pub fn set_items(
        &mut self,
        items: Vec<SharedString>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prev_value = self.selected_value().cloned();
        self.items = items;
        self.selected_index = prev_value
            .as_ref()
            .and_then(|val| self.items.iter().position(|item| item == val));
        cx.notify();
    }

    /// Sets the selected item by index without emitting [`SelectEvent::Confirm`].
    pub fn set_selected_index(
        &mut self,
        index: Option<usize>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_index = index.filter(|&ix| ix < self.items.len());
        cx.notify();
    }

    /// Sets the selected item by matching value without emitting [`SelectEvent::Confirm`].
    pub fn set_selected_value(
        &mut self,
        value: &SharedString,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_index = self.items.iter().position(|item| item == value);
        cx.notify();
    }

    /// Returns item indices matching the current search query (case-insensitive substring).
    pub fn filtered_indices(&self, cx: &App) -> Vec<usize> {
        if !self.searchable {
            return (0..self.items.len()).collect();
        }
        let query = self.search_input.read(cx).value().trim().to_lowercase();
        if query.is_empty() {
            return (0..self.items.len()).collect();
        }
        self.items
            .iter()
            .enumerate()
            .filter_map(|(idx, item)| item.to_lowercase().contains(&query).then_some(idx))
            .collect()
    }

    /// Opens the dropdown menu and focuses the search box (if searchable) or menu container.
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            return;
        }
        self.open = true;
        if self.searchable {
            if !self.search_input.read(cx).value().is_empty() {
                clear_input(&self.search_input, window, cx);
            }
            focus_input(&self.search_input, window, cx);
        } else {
            self.focus_handle.focus(window, cx);
        }
        let filtered = self.filtered_indices(cx);
        self.highlighted_filtered = self
            .selected_index
            .and_then(|sel| filtered.iter().position(|&idx| idx == sel))
            .or_else(|| (!filtered.is_empty()).then_some(0));
        cx.notify();
    }

    /// Closes the dropdown menu and clears any active search query.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.open {
            return;
        }
        self.open = false;
        self.highlighted_filtered = None;
        self.hover_highlight.update(cx, |s, _cx| s.reset());
        if self.searchable && !self.search_input.read(cx).value().is_empty() {
            clear_input(&self.search_input, window, cx);
        }
        cx.notify();
    }

    /// Toggles the dropdown menu open or closed.
    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open {
            self.close(window, cx);
        } else {
            self.open(window, cx);
        }
    }

    /// Selects `item_index`, closes the dropdown, and emits [`SelectEvent::Confirm`].
    pub fn confirm_index(&mut self, item_index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(value) = self.items.get(item_index).cloned() else {
            return;
        };
        self.selected_index = Some(item_index);
        self.close(window, cx);
        cx.emit(SelectEvent::Confirm(Some(value)));
        cx.notify();
    }

    fn confirm_highlighted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let filtered = self.filtered_indices(cx);
        if let Some(pos) = self.highlighted_filtered
            && let Some(&item_idx) = filtered.get(pos)
        {
            self.confirm_index(item_idx, window, cx);
        }
    }

    fn move_highlight(&mut self, delta: isize, cx: &mut Context<Self>) {
        let filtered = self.filtered_indices(cx);
        if filtered.is_empty() {
            self.highlighted_filtered = None;
            return;
        }
        let len = filtered.len() as isize;
        let next = match self.highlighted_filtered {
            None => {
                if delta >= 0 {
                    0
                } else {
                    filtered.len() - 1
                }
            }
            Some(cur) => ((cur as isize + delta).rem_euclid(len)) as usize,
        };
        self.highlighted_filtered = Some(next);
        cx.notify();
    }

    fn handle_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "down" => {
                cx.stop_propagation();
                self.move_highlight(1, cx);
            }
            "up" => {
                cx.stop_propagation();
                self.move_highlight(-1, cx);
            }
            "enter" => {
                cx.stop_propagation();
                self.confirm_highlighted(window, cx);
            }
            "escape" => {
                cx.stop_propagation();
                self.close(window, cx);
            }
            _ => {}
        }
    }
}

impl Focusable for SelectState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EventEmitter<SelectEvent> for SelectState {}

/// Glass-styled dropdown selector supporting optional inline search filtering.
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    state: Entity<SelectState>,
    placeholder: SharedString,
    empty_text: SharedString,
    size: InputSize,
    disabled: bool,
}

impl Select {
    /// Creates a select control bound to `state`.
    pub fn new(state: &Entity<SelectState>) -> Self {
        Self {
            id: ElementId::NamedInteger(
                SharedString::new_static("orbit-select"),
                state.entity_id().as_u64(),
            ),
            state: state.clone(),
            placeholder: SharedString::new_static("Select..."),
            empty_text: SharedString::new_static("No matching options"),
            size: InputSize::Md,
            disabled: false,
        }
    }

    /// Overrides the element ID of the select trigger.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the placeholder text displayed when no item is selected.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the message shown when filtering yields zero options.
    pub fn empty_text(mut self, empty_text: impl Into<SharedString>) -> Self {
        self.empty_text = empty_text.into();
        self
    }

    /// Sets the control density (`Xs`, `Sm`, or `Md`).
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

    /// Disables opening the dropdown and interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let (
            is_open,
            searchable,
            selected_index,
            selected_value,
            anchor_bounds,
            focus_handle,
            search_input,
            filtered,
            highlighted,
            items,
            hover_highlight,
        ) = {
            let s = self.state.read(cx);
            (
                s.open,
                s.searchable,
                s.selected_index,
                s.selected_value().cloned(),
                s.anchor_bounds,
                s.focus_handle.clone(),
                s.search_input.clone(),
                s.filtered_indices(cx),
                s.highlighted_filtered,
                s.items.clone(),
                s.hover_highlight.clone(),
            )
        };

        let focused = !self.disabled && (is_open || focus_handle.is_focused(window));
        let style = resolve_input_style(focused, self.disabled, &theme);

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

        let bounds_state = self.state.clone();
        let bounds_tracker = canvas(
            move |bounds, _window, cx| {
                bounds_state.update(cx, |s, _cx| {
                    s.anchor_bounds = Some(bounds);
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();

        let label_text = selected_value
            .clone()
            .unwrap_or_else(|| self.placeholder.clone());
        let label_color = if self.disabled {
            theme.text.disabled
        } else if selected_value.is_some() {
            style.text_color
        } else {
            theme.text.muted
        };

        let mut trigger = div()
            .id((self.id.clone(), "trigger"))
            .relative()
            .w_full()
            .h(height)
            .px(padding_x)
            .bg(style.bg)
            .border(style.border_width)
            .border_color(style.border_color)
            .rounded(theme.control_radius())
            .flex()
            .items_center()
            .justify_between()
            .gap(theme.spacing.xs)
            .child(bounds_tracker)
            .child(
                apply_text_step(div(), text_step)
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font(theme.typography.ui_font(FontWeight::NORMAL))
                    .text_color(label_color)
                    .child(label_text),
            )
            .child(
                apply_text_step(div(), theme.typography.size_2xs)
                    .text_color(if self.disabled {
                        theme.text.disabled
                    } else {
                        theme.text.muted
                    })
                    .flex_shrink_0()
                    .child(if is_open { "▴" } else { "▾" }),
            );

        if !self.disabled {
            let toggle_state = self.state.clone();
            let key_state = self.state.clone();
            trigger = trigger
                .track_focus(&focus_handle)
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    toggle_state.update(cx, |s, cx| s.toggle(window, cx));
                })
                .on_key_down(move |event, window, cx| {
                    let is_open = key_state.read(cx).open;
                    if !is_open && matches!(event.keystroke.key.as_str(), "enter" | "space" | "down")
                    {
                        cx.stop_propagation();
                        key_state.update(cx, |s, cx| s.open(window, cx));
                    }
                });
        } else {
            trigger = trigger.cursor_default();
        }

        let overlay = if is_open && !self.disabled {
            let viewport = window.viewport_size();
            let pos = anchor_bounds
                .map(|b| resolve_popover_anchor_position(b, Anchor::TopLeft))
                .unwrap_or_else(|| point(px(16.0), px(48.0)));
            let menu_width = anchor_bounds
                .map(|b| b.size.width.max(px(180.0)))
                .unwrap_or(px(220.0));

            let active_highlight_key = highlighted
                .and_then(|pos| filtered.get(pos).copied())
                .map(|item_idx| item_idx as u64);
            let highlight = HoverHighlightGroup::from_state(hover_highlight, window)
                .color(theme.accent.selection)
                .radius(theme.radius.control)
                .clear_on_leave(false);
            highlight.sync_target(active_highlight_key, cx);

            let mut inner_list = highlight.container(
                div()
                    .id((self.id.clone(), "list-inner"))
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(2.0)),
            );

            if filtered.is_empty() {
                inner_list = inner_list.child(
                    apply_text_step(div(), theme.typography.size_xs)
                        .px(px(8.0))
                        .py(px(10.0))
                        .text_color(theme.text.muted)
                        .child(self.empty_text),
                );
            } else {
                for (filtered_pos, item_idx) in filtered.into_iter().enumerate() {
                    let Some(label) = items.get(item_idx).cloned() else {
                        continue;
                    };
                    let is_selected = selected_index == Some(item_idx);
                    let select_state = self.state.clone();
                    let hover_state = self.state.clone();

                    let row = div()
                        .id(("orbit-select-option", item_idx))
                        .w_full()
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(theme.radius.control)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(6.0))
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            select_state.update(cx, |s, cx| {
                                s.confirm_index(item_idx, window, cx);
                            });
                        })
                        .child(
                            apply_text_step(div(), theme.typography.size_xs)
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .font(theme.typography.ui_font(if is_selected {
                                    FontWeight::MEDIUM
                                } else {
                                    FontWeight::NORMAL
                                }))
                                .text_color(theme.text.primary)
                                .child(label),
                        )
                        .when(is_selected, |el| {
                            el.child(
                                apply_text_step(div(), theme.typography.size_xs)
                                    .text_color(theme.accent.accent)
                                    .flex_shrink_0()
                                    .child("✓"),
                            )
                        });

                    inner_list = inner_list.child(highlight.track_item_with_hover(
                        item_idx as u64,
                        row,
                        move |hovered, _window, cx| {
                            if *hovered {
                                hover_state.update(cx, |s, cx| {
                                    if s.highlighted_filtered != Some(filtered_pos) {
                                        s.highlighted_filtered = Some(filtered_pos);
                                        cx.notify();
                                    }
                                });
                            }
                        },
                    ));
                }
            }

            let list = div()
                .id((self.id.clone(), "list"))
                .w_full()
                .max_h(px(SELECT_MAX_LIST_HEIGHT_PX))
                .overflow_y_scroll()
                .child(inner_list);

            let panel_key_state = self.state.clone();
            let mut panel_content = div()
                .id((self.id.clone(), "panel"))
                .w(menu_width)
                .flex()
                .flex_col()
                .gap(px(4.0))
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_key_down(move |event, window, cx| {
                    panel_key_state.update(cx, |s, cx| s.handle_key_down(event, window, cx));
                });

            if searchable {
                panel_content = panel_content.child(
                    Input::new((self.id.clone(), "search"), &search_input)
                        .size(InputSize::Sm)
                        .clearable(true),
                );
            }
            panel_content = panel_content.child(list);

            let dismiss_left = self.state.clone();
            let dismiss_right = self.state.clone();
            Some(
                deferred(
                    div()
                        .id((self.id.clone(), "overlay"))
                        .absolute()
                        .inset_0()
                        .w(viewport.width)
                        .h(viewport.height)
                        .child(
                            div()
                                .id((self.id.clone(), "backdrop"))
                                .absolute()
                                .inset_0()
                                .occlude()
                                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                    cx.stop_propagation();
                                    dismiss_left.update(cx, |s, cx| s.close(window, cx));
                                })
                                .on_mouse_down(MouseButton::Right, move |_, window, cx| {
                                    cx.stop_propagation();
                                    dismiss_right.update(cx, |s, cx| s.close(window, cx));
                                }),
                        )
                        .child(
                            anchored()
                                .position(pos)
                                .anchor(Anchor::TopLeft)
                                .snap_to_window_with_margin(px(8.0))
                                .child(
                                    GlassSurface::with_tier(GlassTier::Elevated)
                                        .p(px(4.0))
                                        .child(panel_content),
                                ),
                        ),
                )
                .with_priority(SELECT_OVERLAY_PRIORITY),
            )
        } else {
            None
        };

        div()
            .id(self.id)
            .relative()
            .w_full()
            .child(trigger)
            .when_some(overlay, |el, ov| el.child(ov))
    }
}
