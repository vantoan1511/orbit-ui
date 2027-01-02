use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, DismissEvent, Entity, EventEmitter, FocusHandle, Focusable,
    FontWeight, IntoElement, KeyDownEvent, MouseButton, Pixels, Render, SharedString, Window, div,
    prelude::*, px,
};

use crate::components::glass::GlassSurface;
use crate::components::hover_highlight::{HoverHighlightGroup, HoverHighlightGroupState};
use crate::theme::{GlassTier, OrbitTheme, apply_text_step};

/// Callback invoked when a [`MenuItem`] is activated via click or keyboard Enter.
pub type MenuClickHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Builder producing an arbitrary element for a [`MenuItem`] icon or custom row body.
pub type MenuElementBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Single interactive row inside a [`PopupMenu`].
#[derive(Clone)]
pub struct MenuItem {
    label: SharedString,
    icon: Option<MenuElementBuilder>,
    custom_element: Option<MenuElementBuilder>,
    shortcut: Option<SharedString>,
    checked: bool,
    disabled: bool,
    danger: bool,
    on_click: Option<MenuClickHandler>,
}

impl MenuItem {
    /// Creates a standard text menu item.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            custom_element: None,
            shortcut: None,
            checked: false,
            disabled: false,
            danger: false,
            on_click: None,
        }
    }

    /// Creates a menu item whose inner row content is rendered by `builder`.
    pub fn element(builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        Self {
            label: SharedString::default(),
            icon: None,
            custom_element: Some(Rc::new(builder)),
            shortcut: None,
            checked: false,
            disabled: false,
            danger: false,
            on_click: None,
        }
    }

    /// Attaches a leading icon renderer to a standard menu item.
    pub fn icon(mut self, builder: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.icon = Some(Rc::new(builder));
        self
    }

    /// Displays a monospace keyboard shortcut hint on the trailing edge.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Marks the item as checked (`✓`).
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Disables mouse and keyboard activation for this item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Styles the item label with danger semantics.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// Registers a click / keyboard Enter activation callback.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Returns whether this item can be focused and activated.
    pub fn is_enabled(&self) -> bool {
        !self.disabled
    }
}

/// Entry inside a [`PopupMenu`]: an interactive item, a section header label, or a divider.
#[derive(Clone)]
pub enum MenuEntry {
    Item(MenuItem),
    Label(SharedString),
    Separator,
}

impl MenuEntry {
    fn is_selectable(&self) -> bool {
        matches!(self, Self::Item(item) if !item.disabled)
    }
}

/// Glass-styled, keyboard-navigable popup menu entity suitable for context and dropdown menus.
pub struct PopupMenu {
    entries: Vec<MenuEntry>,
    selected_index: Option<usize>,
    pointer_driven_selection: bool,
    min_width: Pixels,
    max_height: Option<Pixels>,
    focus_handle: FocusHandle,
    action_context: Option<FocusHandle>,
    hover_highlight: Entity<HoverHighlightGroupState>,
}

impl PopupMenu {
    /// Creates an empty popup menu with its own [`FocusHandle`].
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            entries: Vec::new(),
            selected_index: None,
            pointer_driven_selection: false,
            min_width: px(180.0),
            max_height: None,
            focus_handle: cx.focus_handle(),
            action_context: None,
            hover_highlight: cx.new(|cx| HoverHighlightGroupState::new(cx)),
        }
    }

    #[cfg(test)]
    pub(crate) fn hover_highlight_state(&self) -> &Entity<HoverHighlightGroupState> {
        &self.hover_highlight
    }

    /// Builds a [`PopupMenu`] entity using a fluent configuration closure.
    pub fn build(
        window: &mut Window,
        cx: &mut App,
        builder: impl FnOnce(Self, &mut Window, &mut App) -> Self,
    ) -> Entity<Self> {
        cx.new(|cx| {
            let menu = Self::new(cx);
            builder(menu, window, cx)
        })
    }

    /// Sets the minimum menu width.
    pub fn min_w(mut self, width: Pixels) -> Self {
        self.min_width = width;
        self
    }

    /// Sets an optional maximum height with vertical scrolling.
    pub fn max_h(mut self, height: Pixels) -> Self {
        self.max_height = Some(height);
        self
    }

    /// Records the focus handle to restore when the menu closes via keyboard.
    pub fn action_context(mut self, focus: FocusHandle) -> Self {
        self.action_context = Some(focus);
        self
    }

    /// Appends an interactive [`MenuItem`].
    pub fn item(mut self, item: MenuItem) -> Self {
        self.entries.push(MenuEntry::Item(item));
        self
    }

    /// Appends a non-interactive section label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.entries.push(MenuEntry::Label(label.into()));
        self
    }

    /// Appends a hairline horizontal separator.
    pub fn separator(mut self) -> Self {
        self.entries.push(MenuEntry::Separator);
        self
    }

    /// Appends a [`MenuEntry`] directly.
    pub fn entry(mut self, entry: MenuEntry) -> Self {
        self.entries.push(entry);
        self
    }

    /// Returns the currently highlighted entry index, if any.
    pub fn selected_index(&self) -> Option<usize> {
        self.selected_index
    }

    fn selectable_indices(&self) -> Vec<usize> {
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(idx, entry)| entry.is_selectable().then_some(idx))
            .collect()
    }

    fn select_next(&mut self, cx: &mut Context<Self>) {
        let indices = self.selectable_indices();
        if indices.is_empty() {
            self.selected_index = None;
            return;
        }
        self.pointer_driven_selection = false;
        self.selected_index = match self.selected_index {
            None => indices.first().copied(),
            Some(current) => {
                let pos = indices.iter().position(|&idx| idx == current);
                match pos {
                    Some(p) => Some(indices[(p + 1) % indices.len()]),
                    None => indices.first().copied(),
                }
            }
        };
        cx.notify();
    }

    fn select_prev(&mut self, cx: &mut Context<Self>) {
        let indices = self.selectable_indices();
        if indices.is_empty() {
            self.selected_index = None;
            return;
        }
        self.pointer_driven_selection = false;
        self.selected_index = match self.selected_index {
            None => indices.last().copied(),
            Some(current) => {
                let pos = indices.iter().position(|&idx| idx == current);
                match pos {
                    Some(p) => Some(indices[(p + indices.len() - 1) % indices.len()]),
                    None => indices.last().copied(),
                }
            }
        };
        cx.notify();
    }

    fn dismiss(&mut self, restore_focus: bool, window: &mut Window, cx: &mut Context<Self>) {
        if restore_focus
            && let Some(prev) = self.action_context.clone()
            && (self.focus_handle.is_focused(window) || window.focused(cx).is_none())
        {
            prev.focus(window, cx);
        }
        cx.emit(DismissEvent);
    }

    fn activate_index(&mut self, idx: usize, window: &mut Window, cx: &mut Context<Self>) {
        let callback = match self.entries.get(idx) {
            Some(MenuEntry::Item(item)) if !item.disabled => item.on_click.clone(),
            _ => return,
        };
        if let Some(cb) = callback {
            cb(window, cx);
        }
        self.dismiss(false, window, cx);
    }

    fn handle_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "down" => {
                cx.stop_propagation();
                self.select_next(cx);
            }
            "up" => {
                cx.stop_propagation();
                self.select_prev(cx);
            }
            "enter" | "space" => {
                cx.stop_propagation();
                if let Some(idx) = self.selected_index {
                    self.activate_index(idx, window, cx);
                }
            }
            "escape" => {
                cx.stop_propagation();
                self.dismiss(true, window, cx);
            }
            _ => {}
        }
    }
}

impl Focusable for PopupMenu {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EventEmitter<DismissEvent> for PopupMenu {}

impl Render for PopupMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let has_any_checked = self
            .entries
            .iter()
            .any(|e| matches!(e, MenuEntry::Item(item) if item.checked));
        let selected_index = self.selected_index;
        let entries = self.entries.clone();

        let highlight = HoverHighlightGroup::from_state(self.hover_highlight.clone(), window)
            .color(theme.accent.selection)
            .radius(theme.radius.control)
            .clear_on_leave(false);
        highlight.sync_target(selected_index.map(|idx| idx as u64), cx);

        let leave_menu = cx.entity().downgrade();
        let mut inner_list = highlight.container_with_leave(
            div()
                .id("orbit-popup-menu-items")
                .w_full()
                .flex()
                .flex_col()
                .gap(px(2.0)),
            move |_window, cx| {
                let _ = leave_menu.update(cx, |this, cx| {
                    if this.pointer_driven_selection {
                        this.selected_index = None;
                        this.pointer_driven_selection = false;
                        this.hover_highlight.update(cx, |s, cx| s.clear(cx));
                        cx.notify();
                    }
                });
            },
        );

        for (idx, entry) in entries.into_iter().enumerate() {
            match entry {
                MenuEntry::Separator => {
                    inner_list = inner_list.child(
                        div()
                            .my(px(3.0))
                            .mx(px(4.0))
                            .h(px(1.0))
                            .bg(theme.border.subtle),
                    );
                }
                MenuEntry::Label(label) => {
                    inner_list = inner_list.child(
                        apply_text_step(div(), theme.typography.size_3xs)
                            .px(px(8.0))
                            .pt(px(4.0))
                            .pb(px(2.0))
                            .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                            .text_color(theme.text.muted)
                            .child(label),
                    );
                }
                MenuEntry::Item(item) => {
                    let disabled = item.disabled;
                    let danger = item.danger;

                    let body: AnyElement = if let Some(custom) = item.custom_element {
                        custom(window, cx)
                    } else {
                        let label_color = if disabled {
                            theme.text.disabled
                        } else if danger {
                            theme.semantic.danger.solid
                        } else {
                            theme.text.primary
                        };

                        let mut left = div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .min_w_0()
                            .flex_1();

                        if let Some(icon_fn) = item.icon {
                            left = left.child(icon_fn(window, cx));
                        } else if has_any_checked {
                            let check = if item.checked { "✓" } else { "" };
                            left = left.child(
                                apply_text_step(div(), theme.typography.size_xs)
                                    .w(px(12.0))
                                    .flex_shrink_0()
                                    .text_color(theme.accent.accent)
                                    .child(check),
                            );
                        }

                        left = left.child(
                            apply_text_step(div(), theme.typography.size_xs)
                                .font(theme.typography.ui_font(FontWeight::MEDIUM))
                                .text_color(label_color)
                                .truncate()
                                .child(item.label),
                        );

                        let mut row_inner = div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(left);

                        if let Some(shortcut) = item.shortcut {
                            row_inner = row_inner.child(
                                apply_text_step(div(), theme.typography.size_2xs)
                                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                                    .text_color(if disabled {
                                        theme.text.disabled
                                    } else {
                                        theme.text.muted
                                    })
                                    .flex_shrink_0()
                                    .child(shortcut),
                            );
                        }

                        row_inner.into_any_element()
                    };

                    let mut row = div()
                        .id(("orbit-menu-item", idx))
                        .w_full()
                        .px(px(8.0))
                        .py(px(5.0))
                        .rounded(theme.radius.control)
                        .flex()
                        .items_center()
                        .child(body);

                    if !disabled {
                        let hover_menu = cx.entity().downgrade();
                        row = highlight.track_item_with_hover(
                            idx as u64,
                            row.cursor_pointer()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .on_click(cx.listener(move |this, _event, window, cx| {
                                    cx.stop_propagation();
                                    this.activate_index(idx, window, cx);
                                })),
                            move |hovered, _window, cx| {
                                if *hovered {
                                    let _ = hover_menu.update(cx, |this, cx| {
                                        this.pointer_driven_selection = true;
                                        if this.selected_index != Some(idx) {
                                            this.selected_index = Some(idx);
                                            cx.notify();
                                        }
                                    });
                                }
                            },
                        );
                    } else {
                        row = row.cursor_default();
                    }

                    inner_list = inner_list.child(row);
                }
            }
        }

        let mut list = div().id("orbit-popup-menu-list");
        if let Some(max_h) = self.max_height {
            list = list.max_h(max_h).overflow_y_scroll();
        }
        let list = list.child(inner_list);

        GlassSurface::with_tier(GlassTier::Elevated)
            .min_w(self.min_width)
            .p(px(4.0))
            .child(
                div()
                    .id("orbit-popup-menu-root")
                    .track_focus(&self.focus_handle)
                    .on_key_down(cx.listener(Self::handle_key_down))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(list),
            )
    }
}
