use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, ElementId, Entity, FocusHandle, Focusable, FontWeight, IntoElement,
    MouseButton, Pixels, RenderOnce, SharedString, Subscription, Window, div, prelude::*, px,
};

use crate::components::glass::GlassSurface;
use crate::components::hover_highlight::{HoverHighlightGroup, HoverHighlightGroupState};
use crate::components::input::{
    Input, InputEvent, InputSize, InputState, create_input_state, focus_input,
};
use crate::theme::{GlassTier, OrbitTheme, apply_text_step};

/// Callback invoked when a [`CommandList`] item is confirmed via Enter or click.
pub type CommandConfirmHandler = Rc<dyn Fn(CommandIndexPath, &mut Window, &mut App)>;

/// Callback invoked when a [`CommandList`] is cancelled via Escape.
pub type CommandCancelHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Builder rendering a custom row inside a [`CommandItem`].
pub type CommandItemRenderer = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Deterministic `(section, row)` address of a [`CommandItem`] across unfiltered groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct CommandIndexPath {
    pub section: usize,
    pub row: usize,
}

impl CommandIndexPath {
    pub const fn new(section: usize, row: usize) -> Self {
        Self { section, row }
    }

    const fn highlight_key(self) -> u64 {
        ((self.section as u64) << 32) | (self.row as u64)
    }
}

/// Single searchable entry inside a [`CommandGroup`].
pub struct CommandItem {
    label: SharedString,
    keywords: Vec<SharedString>,
    disabled: bool,
    renderer: Option<CommandItemRenderer>,
}

impl Default for CommandItem {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandItem {
    /// Creates an empty command item.
    pub fn new() -> Self {
        Self {
            label: SharedString::default(),
            keywords: Vec::new(),
            disabled: false,
            renderer: None,
        }
    }

    /// Sets the primary display and searchable label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Adds extra search keywords matched alongside [`Self::label`].
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords.extend(keywords.into_iter().map(Into::into));
        self
    }

    /// Disables keyboard and mouse selection of this item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Supplies a custom row renderer invoked during [`CommandList`] rendering.
    pub fn child(
        mut self,
        renderer: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.renderer = Some(Rc::new(renderer));
        self
    }
}

/// Named section grouping related [`CommandItem`] entries inside a [`CommandList`].
pub struct CommandGroup {
    label: Option<SharedString>,
    items: Vec<CommandItem>,
}

impl Default for CommandGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandGroup {
    /// Creates an unlabeled command group.
    pub fn new() -> Self {
        Self {
            label: None,
            items: Vec::new(),
        }
    }

    /// Sets the section header label displayed above the group's items.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Appends a single [`CommandItem`] to this group.
    pub fn item(mut self, item: CommandItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`CommandItem`] entries to this group.
    pub fn items(mut self, items: impl IntoIterator<Item = CommandItem>) -> Self {
        self.items.extend(items);
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandSearchMeta {
    label_lower: String,
    keywords_lower: Vec<String>,
    disabled: bool,
}

impl CommandSearchMeta {
    fn matches(&self, query_lower: &str) -> bool {
        if query_lower.is_empty() {
            return true;
        }
        self.label_lower.contains(query_lower)
            || self
                .keywords_lower
                .iter()
                .any(|kw| kw.contains(query_lower))
    }
}

/// Persistent filter, focus, and highlight state backing a [`CommandList`].
pub struct CommandState {
    search_input: Entity<InputState>,
    focus_handle: FocusHandle,
    catalog: Vec<Vec<CommandSearchMeta>>,
    matched: Vec<CommandIndexPath>,
    selected_match: usize,
    on_confirm: Option<CommandConfirmHandler>,
    hover_highlight: Entity<HoverHighlightGroupState>,
    _search_sub: Subscription,
}

impl CommandState {
    /// Creates a command state with its own search [`InputState`].
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search_input = create_input_state("Filter...", window, cx);
        let search_sub = cx.subscribe_in(
            &search_input,
            window,
            |this, _input, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    this.recompute_matches(cx);
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    if let Some(path) = this.selected_path()
                        && let Some(cb) = this.on_confirm.clone()
                    {
                        cb(path, window, cx);
                    }
                }
                InputEvent::Focus | InputEvent::Blur => {}
            },
        );
        Self {
            search_input,
            focus_handle: cx.focus_handle(),
            catalog: Vec::new(),
            matched: Vec::new(),
            selected_match: 0,
            on_confirm: None,
            hover_highlight: cx.new(|cx| HoverHighlightGroupState::new(cx)),
            _search_sub: search_sub,
        }
    }

    #[cfg(test)]
    pub(crate) fn hover_highlight_state(&self) -> &Entity<HoverHighlightGroupState> {
        &self.hover_highlight
    }

    /// Moves keyboard focus to the command list's embedded search input.
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        focus_input(&self.search_input, window, cx);
    }

    /// Returns the current search query string.
    pub fn query(&self, cx: &App) -> SharedString {
        self.search_input.read(cx).value().clone()
    }

    /// Updates the search query and recomputes matching item paths immediately.
    pub fn set_query(
        &mut self,
        query: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next: SharedString = query.into();
        self.search_input.update(cx, |input, cx| {
            input.set_value(next, window, cx);
        });
        self.recompute_matches(cx);
        cx.notify();
    }

    /// Returns the number of currently matching non-disabled items.
    pub fn matched_count(&self) -> usize {
        self.matched.len()
    }

    /// Returns the currently highlighted [`CommandIndexPath`], if any.
    pub fn selected_path(&self) -> Option<CommandIndexPath> {
        self.matched.get(self.selected_match).copied()
    }

    fn sync_catalog(&mut self, next_catalog: Vec<Vec<CommandSearchMeta>>, cx: &App) {
        if self.catalog != next_catalog {
            self.catalog = next_catalog;
        }
        self.recompute_matches(cx);
    }

    fn recompute_matches(&mut self, cx: &App) {
        let query_lower = self.search_input.read(cx).value().trim().to_lowercase();
        let mut next = Vec::new();
        for (section, group) in self.catalog.iter().enumerate() {
            for (row, meta) in group.iter().enumerate() {
                if !meta.disabled && meta.matches(&query_lower) {
                    next.push(CommandIndexPath::new(section, row));
                }
            }
        }
        self.matched = next;
        if self.matched.is_empty() || self.selected_match >= self.matched.len() {
            self.selected_match = 0;
        }
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.matched.is_empty() {
            self.selected_match = 0;
            return;
        }
        let len = self.matched.len() as isize;
        self.selected_match = ((self.selected_match as isize + delta).rem_euclid(len)) as usize;
        cx.notify();
    }

    fn set_selected_path(&mut self, path: CommandIndexPath, cx: &mut Context<Self>) {
        if let Some(pos) = self.matched.iter().position(|&p| p == path)
            && self.selected_match != pos
        {
            self.selected_match = pos;
            cx.notify();
        }
    }
}

impl Focusable for CommandState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

/// Filterable, keyboard-navigable grouped command picker list.
#[derive(IntoElement)]
pub struct CommandList {
    id: ElementId,
    state: Entity<CommandState>,
    placeholder: SharedString,
    empty_text: SharedString,
    width: Option<Pixels>,
    max_height: Pixels,
    bordered: bool,
    groups: Vec<CommandGroup>,
    on_confirm: Option<CommandConfirmHandler>,
    on_cancel: Option<CommandCancelHandler>,
}

impl CommandList {
    /// Creates a command list bound to `state`.
    pub fn new(state: &Entity<CommandState>) -> Self {
        Self {
            id: ElementId::NamedInteger(
                SharedString::new_static("orbit-command-list"),
                state.entity_id().as_u64(),
            ),
            state: state.clone(),
            placeholder: SharedString::new_static("Type to filter..."),
            empty_text: SharedString::new_static("No matching items"),
            width: None,
            max_height: px(320.0),
            bordered: true,
            groups: Vec::new(),
            on_confirm: None,
            on_cancel: None,
        }
    }

    /// Overrides the element ID of the command list container.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets the placeholder text displayed in the search input.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Sets the empty-state message shown when no items match the filter query.
    pub fn empty_text(mut self, empty_text: impl Into<SharedString>) -> Self {
        self.empty_text = empty_text.into();
        self
    }

    /// Sets a fixed width on the command list container.
    pub fn w(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// Sets the maximum height of the scrollable results region.
    pub fn max_h(mut self, max_height: Pixels) -> Self {
        self.max_height = max_height;
        self
    }

    /// Controls whether the outer glass container draws a border.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Appends a [`CommandGroup`] to the picker catalog.
    pub fn group(mut self, group: CommandGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// Registers a callback invoked when an item is selected via Enter or click.
    pub fn on_confirm(
        mut self,
        handler: impl Fn(CommandIndexPath, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    /// Registers a callback invoked when the user presses Escape.
    pub fn on_cancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for CommandList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();

        let catalog: Vec<Vec<CommandSearchMeta>> = self
            .groups
            .iter()
            .map(|group| {
                group
                    .items
                    .iter()
                    .map(|item| CommandSearchMeta {
                        label_lower: item.label.to_lowercase(),
                        keywords_lower: item.keywords.iter().map(|k| k.to_lowercase()).collect(),
                        disabled: item.disabled,
                    })
                    .collect()
            })
            .collect();

        let placeholder = self.placeholder.clone();
        let search_input = self.state.read(cx).search_input.clone();
        if search_input.read(cx).placeholder_text() != &placeholder {
            search_input.update(cx, |input, cx| {
                input.set_placeholder(placeholder, cx);
            });
        }

        let on_confirm_for_state = self.on_confirm.clone();
        let (matched, selected_path, hover_highlight) = self.state.update(cx, |state, cx| {
            state.on_confirm = on_confirm_for_state;
            state.sync_catalog(catalog, cx);
            (
                state.matched.clone(),
                state.selected_path(),
                state.hover_highlight.clone(),
            )
        });

        let highlight = HoverHighlightGroup::from_state(hover_highlight, window)
            .color(theme.accent.selection)
            .radius(theme.radius.control)
            .clear_on_leave(false);
        highlight.sync_target(selected_path.map(CommandIndexPath::highlight_key), cx);

        let mut inner_list = highlight.container(
            div()
                .id((self.id.clone(), "results-inner"))
                .w_full()
                .flex()
                .flex_col()
                .gap(px(2.0)),
        );

        if matched.is_empty() {
            inner_list = inner_list.child(
                apply_text_step(div(), theme.typography.size_xs)
                    .px(px(10.0))
                    .py(px(16.0))
                    .text_color(theme.text.muted)
                    .child(self.empty_text),
            );
        } else {
            for (section_idx, group) in self.groups.into_iter().enumerate() {
                let matching_rows: Vec<(usize, CommandItem)> = group
                    .items
                    .into_iter()
                    .enumerate()
                    .filter(|(row_idx, _)| {
                        matched.contains(&CommandIndexPath::new(section_idx, *row_idx))
                    })
                    .collect();

                if matching_rows.is_empty() {
                    continue;
                }

                if let Some(group_label) = group.label {
                    inner_list = inner_list.child(
                        apply_text_step(div(), theme.typography.size_3xs)
                            .px(px(8.0))
                            .pt(px(6.0))
                            .pb(px(2.0))
                            .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                            .text_color(theme.text.muted)
                            .child(group_label),
                    );
                }

                for (row_idx, item) in matching_rows {
                    let path = CommandIndexPath::new(section_idx, row_idx);
                    let hover_state = self.state.clone();
                    let on_confirm = self.on_confirm.clone();

                    let row_body: AnyElement = if let Some(renderer) = item.renderer {
                        renderer(window, cx)
                    } else {
                        apply_text_step(div(), theme.typography.size_xs)
                            .font(theme.typography.ui_font(FontWeight::MEDIUM))
                            .text_color(theme.text.primary)
                            .truncate()
                            .child(item.label)
                            .into_any_element()
                    };

                    let row = div()
                        .id(("orbit-command-item", section_idx * 10_000 + row_idx))
                        .w_full()
                        .px(px(8.0))
                        .py(px(6.0))
                        .rounded(theme.radius.control)
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            if let Some(cb) = &on_confirm {
                                cb(path, window, cx);
                            }
                        })
                        .child(row_body);

                    inner_list = inner_list.child(highlight.track_item_with_hover(
                        path.highlight_key(),
                        row,
                        move |hovered, _window, cx| {
                            if *hovered {
                                hover_state.update(cx, |s, cx| s.set_selected_path(path, cx));
                            }
                        },
                    ));
                }
            }
        }

        let list = div()
            .id((self.id.clone(), "results"))
            .w_full()
            .max_h(self.max_height)
            .overflow_y_scroll()
            .p(px(4.0))
            .child(inner_list);

        let key_state = self.state.clone();
        let on_confirm_key = self.on_confirm.clone();
        let on_cancel_key = self.on_cancel.clone();

        let mut container = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .on_key_down(move |event, window, cx| match event.keystroke.key.as_str() {
                "down" => {
                    cx.stop_propagation();
                    key_state.update(cx, |s, cx| s.move_selection(1, cx));
                }
                "up" => {
                    cx.stop_propagation();
                    key_state.update(cx, |s, cx| s.move_selection(-1, cx));
                }
                "enter" => {
                    cx.stop_propagation();
                    if let Some(path) = key_state.read(cx).selected_path()
                        && let Some(cb) = &on_confirm_key
                    {
                        cb(path, window, cx);
                    }
                }
                "escape" => {
                    cx.stop_propagation();
                    if let Some(cb) = &on_cancel_key {
                        cb(window, cx);
                    }
                }
                _ => {}
            })
            .child(
                div()
                    .w_full()
                    .px(px(6.0))
                    .py(px(4.0))
                    .border_b_1()
                    .border_color(theme.border.subtle)
                    .child(
                        Input::new((self.id.clone(), "search"), &search_input)
                            .size(InputSize::Sm)
                            .appearance(false)
                            .bordered(false)
                            .clearable(true),
                    ),
            )
            .child(list);

        if let Some(w) = self.width {
            container = container.w(w);
        }

        if self.bordered {
            GlassSurface::with_tier(GlassTier::Elevated)
                .overflow_hidden()
                .child(container)
                .into_any_element()
        } else {
            container.into_any_element()
        }
    }
}
