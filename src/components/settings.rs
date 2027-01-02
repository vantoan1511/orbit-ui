use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Axis, ElementId, Entity, Focusable, FontWeight, IntoElement, KeyDownEvent,
    MouseButton, Pixels, Refineable, RenderOnce, ScrollHandle, SharedString, StyleRefinement,
    Subscription, Window, div, prelude::*, px,
};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::glass::GlassSurface;
use crate::components::hover_highlight::HoverHighlightGroup;
use crate::components::input::{
    Input, InputEvent, InputSize, InputState, NumberInput, NumberInputEvent, SearchInput,
    StepAction,
};
use crate::components::switch::Switch;
use crate::theme::{GlassBorderStyle, GlassTier, OrbitTheme, apply_text_step, rgba_hex};

/// Numeric range and step configuration for [`SettingsField::number_input`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumberFieldOptions {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

impl Default for NumberFieldOptions {
    fn default() -> Self {
        Self {
            min: f64::MIN,
            max: f64::MAX,
            step: 1.0,
        }
    }
}

/// Layout and state context passed to custom [`SettingsField::render`] builders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsRenderOptions {
    layout: Axis,
    disabled: bool,
}

impl SettingsRenderOptions {
    /// Returns the enclosing item's layout axis (`Horizontal` or `Vertical`).
    pub const fn layout(&self) -> Axis {
        self.layout
    }

    /// Returns whether the enclosing setting is currently disabled.
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }
}

type BoolGetter = Rc<dyn Fn(&App) -> bool>;
type BoolSetter = Rc<dyn Fn(bool, &mut App)>;
type StringGetter = Rc<dyn Fn(&App) -> SharedString>;
type StringSetter = Rc<dyn Fn(SharedString, &mut App)>;
type NumberGetter = Rc<dyn Fn(&App) -> f64>;
type NumberSetter = Rc<dyn Fn(f64, &mut App)>;
type ResetCheck = Rc<dyn Fn(&App) -> bool>;
type ResetHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type CustomFieldRenderer =
    Rc<dyn Fn(&SettingsRenderOptions, &mut Window, &mut App) -> AnyElement>;

enum SettingsFieldKind {
    Switch {
        get: BoolGetter,
        set: BoolSetter,
        default_value: Option<bool>,
    },
    Input {
        get: StringGetter,
        set: StringSetter,
        default_value: Option<SharedString>,
        placeholder: Option<SharedString>,
    },
    NumberInput {
        options: NumberFieldOptions,
        get: NumberGetter,
        set: NumberSetter,
        default_value: Option<f64>,
    },
    Custom {
        render: CustomFieldRenderer,
    },
}

/// Interactive control bound to a [`SettingsItem`].
pub struct SettingsField {
    kind: SettingsFieldKind,
    disabled: bool,
    on_reset_check: Option<ResetCheck>,
    on_reset_action: Option<ResetHandler>,
}

impl SettingsField {
    /// Creates a boolean toggle switch field backed by `get` and `set`.
    pub fn switch(
        get: impl Fn(&App) -> bool + 'static,
        set: impl Fn(bool, &mut App) + 'static,
    ) -> Self {
        Self {
            kind: SettingsFieldKind::Switch {
                get: Rc::new(get),
                set: Rc::new(set),
                default_value: None,
            },
            disabled: false,
            on_reset_check: None,
            on_reset_action: None,
        }
    }

    /// Creates a single-line text input field backed by `get` and `set`.
    pub fn input(
        get: impl Fn(&App) -> SharedString + 'static,
        set: impl Fn(SharedString, &mut App) + 'static,
    ) -> Self {
        Self {
            kind: SettingsFieldKind::Input {
                get: Rc::new(get),
                set: Rc::new(set),
                default_value: None,
                placeholder: None,
            },
            disabled: false,
            on_reset_check: None,
            on_reset_action: None,
        }
    }

    /// Creates a numeric stepper input field backed by `options`, `get`, and `set`.
    pub fn number_input(
        options: NumberFieldOptions,
        get: impl Fn(&App) -> f64 + 'static,
        set: impl Fn(f64, &mut App) + 'static,
    ) -> Self {
        Self {
            kind: SettingsFieldKind::NumberInput {
                options,
                get: Rc::new(get),
                set: Rc::new(set),
                default_value: None,
            },
            disabled: false,
            on_reset_check: None,
            on_reset_action: None,
        }
    }

    /// Creates a custom-rendered control receiving [`SettingsRenderOptions`].
    pub fn render<E: IntoElement>(
        render: impl Fn(&SettingsRenderOptions, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            kind: SettingsFieldKind::Custom {
                render: Rc::new(move |opts, window, cx| render(opts, window, cx).into_any_element()),
            },
            disabled: false,
            on_reset_check: None,
            on_reset_action: None,
        }
    }

    /// Marks the control as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets placeholder text for [`SettingsField::input`] fields.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        if let SettingsFieldKind::Input {
            placeholder: slot, ..
        } = &mut self.kind
        {
            *slot = Some(placeholder.into());
        }
        self
    }

    /// Sets the default value used for page-level reset detection and restoration.
    pub fn default_value<V: Into<SettingsDefaultValue>>(mut self, value: V) -> Self {
        match (&mut self.kind, value.into()) {
            (SettingsFieldKind::Switch { default_value, .. }, SettingsDefaultValue::Bool(v)) => {
                *default_value = Some(v);
            }
            (SettingsFieldKind::Input { default_value, .. }, SettingsDefaultValue::String(v)) => {
                *default_value = Some(v);
            }
            (
                SettingsFieldKind::NumberInput { default_value, .. },
                SettingsDefaultValue::Number(v),
            ) => {
                *default_value = Some(v);
            }
            _ => {}
        }
        self
    }

    /// Registers a custom modified-check and reset callback (for custom-rendered fields).
    pub fn on_reset(
        mut self,
        is_modified: impl Fn(&App) -> bool + 'static,
        reset: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reset_check = Some(Rc::new(is_modified));
        self.on_reset_action = Some(Rc::new(reset));
        self
    }

    fn is_modified(&self, cx: &App) -> bool {
        if let Some(check) = &self.on_reset_check {
            return check(cx);
        }
        match &self.kind {
            SettingsFieldKind::Switch {
                get,
                default_value: Some(default),
                ..
            } => get(cx) != *default,
            SettingsFieldKind::Input {
                get,
                default_value: Some(default),
                ..
            } => get(cx) != *default,
            SettingsFieldKind::NumberInput {
                get,
                default_value: Some(default),
                ..
            } => (get(cx) - *default).abs() > 1e-6,
            _ => false,
        }
    }
}

/// Polymorphic default value accepted by [`SettingsField::default_value`].
pub enum SettingsDefaultValue {
    Bool(bool),
    String(SharedString),
    Number(f64),
}

impl From<bool> for SettingsDefaultValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<SharedString> for SettingsDefaultValue {
    fn from(value: SharedString) -> Self {
        Self::String(value)
    }
}

impl From<&'static str> for SettingsDefaultValue {
    fn from(value: &'static str) -> Self {
        Self::String(SharedString::from(value))
    }
}

impl From<String> for SettingsDefaultValue {
    fn from(value: String) -> Self {
        Self::String(SharedString::from(value))
    }
}

impl From<f64> for SettingsDefaultValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

/// A single row or full-width card inside a [`SettingsGroup`].
pub struct SettingsItem {
    title: Option<SharedString>,
    description: Option<SharedString>,
    layout: Axis,
    keywords: Vec<SharedString>,
    field: SettingsField,
}

impl SettingsItem {
    /// Creates a labeled setting item pairing `title` with `field`.
    pub fn new(title: impl Into<SharedString>, field: SettingsField) -> Self {
        Self {
            title: Some(title.into()),
            description: None,
            layout: Axis::Horizontal,
            keywords: Vec::new(),
            field,
        }
    }

    /// Creates a full-width custom item without a left label column (e.g. a visual preset grid).
    pub fn render<E: IntoElement>(
        render: impl Fn(&SettingsRenderOptions, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            title: None,
            description: None,
            layout: Axis::Vertical,
            keywords: Vec::new(),
            field: SettingsField::render(render),
        }
    }

    /// Adds a secondary muted description beneath the item title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Chooses between side-by-side (`Axis::Horizontal`) and stacked (`Axis::Vertical`) layout.
    pub fn layout(mut self, layout: Axis) -> Self {
        self.layout = layout;
        self
    }

    /// Attaches additional search keywords used by [`SettingsLayout`]'s live filter.
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.keywords.extend(keywords.into_iter().map(Into::into));
        self
    }

    /// Registers a custom modified-check and reset callback directly on this item.
    pub fn on_reset(
        mut self,
        is_modified: impl Fn(&App) -> bool + 'static,
        reset: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.field = self.field.on_reset(is_modified, reset);
        self
    }

    fn matches_query(&self, query_lower: &str, group_title: Option<&str>, page_title: &str) -> bool {
        if query_lower.is_empty() {
            return true;
        }
        if page_title.to_ascii_lowercase().contains(query_lower) {
            return true;
        }
        if group_title.is_some_and(|t| t.to_ascii_lowercase().contains(query_lower)) {
            return true;
        }
        if self
            .title
            .as_ref()
            .is_some_and(|t| t.to_ascii_lowercase().contains(query_lower))
        {
            return true;
        }
        if self
            .description
            .as_ref()
            .is_some_and(|d| d.to_ascii_lowercase().contains(query_lower))
        {
            return true;
        }
        self.keywords
            .iter()
            .any(|kw| kw.to_ascii_lowercase().contains(query_lower))
    }
}

/// Logical section grouping related [`SettingsItem`] cards under a muted heading.
pub struct SettingsGroup {
    title: Option<SharedString>,
    description: Option<SharedString>,
    items: Vec<SettingsItem>,
}

impl Default for SettingsGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingsGroup {
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            items: Vec::new(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn item(mut self, item: SettingsItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SettingsItem>) -> Self {
        self.items.extend(items);
        self
    }
}

/// A top-level category page displayed in [`SettingsLayout`]'s sidebar navigation.
pub struct SettingsPage {
    title: SharedString,
    icon: Option<AnyElement>,
    default_open: bool,
    resettable: bool,
    header_style: StyleRefinement,
    groups: Vec<SettingsGroup>,
}

impl SettingsPage {
    /// Creates a settings page with `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            default_open: false,
            resettable: false,
            header_style: StyleRefinement::default(),
            groups: Vec::new(),
        }
    }

    /// Sets a custom leading icon element shown next to the page label in the sidebar.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Marks this page as the initially selected page when the settings layout opens.
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Enables the header `Reset` button whenever any item on this page diverges from its default.
    pub fn resettable(mut self, resettable: bool) -> Self {
        self.resettable = resettable;
        self
    }

    /// Refines the sticky page header style (e.g. extra right padding for a dialog close button).
    pub fn header_style(mut self, style: &StyleRefinement) -> Self {
        self.header_style.refine(style);
        self
    }

    /// Appends a [`SettingsGroup`] to this page.
    pub fn group(mut self, group: SettingsGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// Appends multiple [`SettingsGroup`]s to this page.
    pub fn groups(mut self, groups: impl IntoIterator<Item = SettingsGroup>) -> Self {
        self.groups.extend(groups);
        self
    }
}

struct CachedFieldInput {
    state: Entity<InputState>,
    _sub: Subscription,
}

struct SettingsLayoutState {
    active_page: usize,
    initialized_default: bool,
    search_input: Entity<InputState>,
    _search_sub: Subscription,
    content_scroll: ScrollHandle,
    nav_scroll: ScrollHandle,
    text_inputs: HashMap<String, CachedFieldInput>,
    number_inputs: HashMap<String, CachedFieldInput>,
}

impl SettingsLayoutState {
    fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder("Find a setting"));
        let _search_sub = cx.subscribe(&search_input, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        Self {
            active_page: 0,
            initialized_default: false,
            search_input,
            _search_sub,
            content_scroll: ScrollHandle::new(),
            nav_scroll: ScrollHandle::new(),
            text_inputs: HashMap::new(),
            number_inputs: HashMap::new(),
        }
    }
}

/// Optional wrapper allowing callers (such as integration tests) to decorate rendered item rows
/// and reset controls without introducing test-framework coupling into `orbit-ui`.
pub type SettingsElementDecorator = Rc<dyn Fn(gpui::Stateful<gpui::Div>, &str) -> AnyElement>;

/// Right-edge header padding reserved when [`SettingsLayout`] is hosted inside a closable [`crate::Dialog`]
/// (`14px` edge offset + `28px` close button + `10px` breathing gap).
const SETTINGS_MODAL_HEADER_RIGHT_INSET_PX: f32 = 52.0;

/// Smooth Glass two-pane settings shell with sidebar navigation, live search filtering,
/// grouped frosted cards, stateful field bindings, and page-level reset support.
#[derive(IntoElement)]
pub struct SettingsLayout {
    id: ElementId,
    sidebar_width: Pixels,
    searchable: bool,
    in_closable_dialog: bool,
    pages: Vec<SettingsPage>,
    element_decorator: Option<SettingsElementDecorator>,
}

impl SettingsLayout {
    /// Creates a new settings layout with persistent keyed state under `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            sidebar_width: px(236.0),
            searchable: true,
            in_closable_dialog: false,
            pages: Vec::new(),
            element_decorator: None,
        }
    }

    /// Sets the left navigation sidebar width (default `236px`).
    pub fn sidebar_width(mut self, width: Pixels) -> Self {
        self.sidebar_width = width;
        self
    }

    /// Controls whether the sidebar search input (`Find a setting`) is displayed.
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// Reserves clean right-edge spacing on page and search headers when hosted inside a closable
    /// [`crate::Dialog`] so the `Reset` action and modal close (`×`) button sit on the same
    /// centerline without crowding.
    pub fn in_closable_dialog(mut self, closable: bool) -> Self {
        self.in_closable_dialog = closable;
        self
    }

    /// Sets the ordered list of category [`SettingsPage`]s.
    pub fn pages(mut self, pages: impl IntoIterator<Item = SettingsPage>) -> Self {
        self.pages = pages.into_iter().collect();
        self
    }

    /// Optional hook to wrap named interactive elements (item containers and the reset button)
    /// with caller-specific accessibility or test metadata.
    pub fn decorate_element(
        mut self,
        decorator: impl Fn(gpui::Stateful<gpui::Div>, &str) -> AnyElement + 'static,
    ) -> Self {
        self.element_decorator = Some(Rc::new(decorator));
        self
    }
}

fn format_number_value(value: f64) -> String {
    if (value - value.round()).abs() < 1e-6 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value:.2}")
    }
}

fn slugify_id(prefix: &str, text: &str, fallback_idx: usize) -> String {
    let mut slug = String::with_capacity(prefix.len() + text.len() + 1);
    slug.push_str(prefix);
    slug.push('-');
    let mut prev_dash = true;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash {
            slug.push('-');
            prev_dash = true;
        }
    }
    let trimmed = slug.trim_end_matches('-');
    if trimmed.len() <= prefix.len() {
        format!("{prefix}-{fallback_idx}")
    } else {
        trimmed.to_string()
    }
}

impl RenderOnce for SettingsLayout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(
            (self.id.clone(), "orbit-settings-layout"),
            cx,
            SettingsLayoutState::new,
        );

        let page_count = self.pages.len();
        let default_index = self
            .pages
            .iter()
            .position(|page| page.default_open)
            .unwrap_or(0);

        let (active_page_idx, search_input, content_scroll, nav_scroll) =
            state.update(cx, |s, _| {
                if !s.initialized_default {
                    s.active_page = default_index;
                    s.initialized_default = true;
                }
                if page_count > 0 && s.active_page >= page_count {
                    s.active_page = 0;
                }
                (
                    s.active_page,
                    s.search_input.clone(),
                    s.content_scroll.clone(),
                    s.nav_scroll.clone(),
                )
            });

        let query = if self.searchable {
            search_input.read(cx).value().trim().to_string()
        } else {
            String::new()
        };
        let query_lower = query.to_ascii_lowercase();

        let theme = OrbitTheme::get(cx).clone();
        let nav_hover_bg = if theme.is_dark {
            rgba_hex(0xffffff, 0.08)
        } else {
            rgba_hex(0x0f172a, 0.06)
        };
        let nav_active_bg = if theme.is_dark {
            rgba_hex(0xffffff, 0.14)
        } else {
            rgba_hex(0xffffff, 0.85)
        };
        let nav_active_border = theme.accent.accent;
        let nav_radius = theme.pill_radius();

        let nav_highlight = HoverHighlightGroup::use_keyed((self.id.clone(), "nav-hover"), window, cx)
            .color(nav_hover_bg)
            .radius(nav_radius)
            .clear_on_leave(true);

        let mut nav_inner = nav_highlight.container(
            div()
                .id("orbit-settings-nav-inner")
                .debug_selector(|| "orbit-settings-nav-inner".to_string())
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.0)),
        );

        let mut pages = self.pages;
        for (idx, page) in pages.iter_mut().enumerate() {
            let is_active = query_lower.is_empty() && idx == active_page_idx;
            let state_click = state.clone();
            let nav_id = slugify_id("settings-nav", page.title.as_ref(), idx);
            let icon_el = page.icon.take();
            let title = page.title.clone();

            let nav_btn = apply_text_step(
                div()
                    .id(SharedString::from(nav_id.clone()))
                    .debug_selector(move || nav_id.clone())
                    .w_full()
                    .h(px(36.0))
                    .px(px(12.0))
                    .rounded(nav_radius)
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .cursor_pointer()
                    .border_1()
                    .when(is_active, |el| {
                        el.bg(nav_active_bg)
                            .border_color(nav_active_border)
                            .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                            .text_color(theme.text.primary)
                    })
                    .when(!is_active, |el| {
                        el.border_color(rgba_hex(0x000000, 0.0))
                            .font(theme.typography.ui_font(FontWeight::MEDIUM))
                            .text_color(theme.text.secondary)
                            .hover(move |s| s.text_color(theme.text.primary))
                    })
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_click(move |_, window, cx| {
                        state_click.update(cx, |s, cx| {
                            s.active_page = idx;
                            s.search_input.update(cx, |input, cx| {
                                if !input.value().is_empty() {
                                    input.set_value("", window, cx);
                                }
                            });
                            s.content_scroll.set_offset(gpui::point(px(0.0), px(0.0)));
                            cx.notify();
                        });
                    })
                    .when_some(icon_el, |el, icon| {
                        el.child(
                            div()
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon),
                        )
                    })
                    .child(div().flex_1().min_w(px(0.0)).truncate().child(title)),
                theme.typography.size_sm,
            );

            nav_inner = nav_inner.child(nav_highlight.track_item(idx as u64, nav_btn));
        }

        let nav_list = div()
            .id("orbit-settings-nav-list")
            .flex_1()
            .min_h(px(0.0))
            .overflow_y_scroll()
            .track_scroll(&nav_scroll)
            .child(nav_inner);

        let sidebar_border = match theme.glass_config.border {
            GlassBorderStyle::Off => rgba_hex(0x000000, 0.0),
            GlassBorderStyle::Normal => theme.border.subtle,
            GlassBorderStyle::Clearer => theme.border.default,
        };

        let mut sidebar = div()
            .id("orbit-settings-sidebar")
            .w(self.sidebar_width)
            .flex_shrink_0()
            .h_full()
            .p(px(14.0))
            .bg(theme.surface.bg_sidebar)
            .border_r_1()
            .border_color(sidebar_border)
            .flex()
            .flex_col()
            .gap(px(12.0));

        if self.searchable {
            sidebar = sidebar.child(
                SearchInput::new("orbit-settings-search", &search_input)
                    .size(InputSize::Sm)
                    .clearable(true),
            );
        }
        sidebar = sidebar.child(nav_list);

        let decorator = self.element_decorator;
        let header_right_inset = if self.in_closable_dialog {
            SETTINGS_MODAL_HEADER_RIGHT_INSET_PX
        } else {
            24.0
        };
        let right_pane = if !query_lower.is_empty() {
            render_search_results_pane(
                &pages,
                &query,
                &query_lower,
                header_right_inset,
                &state,
                &content_scroll,
                &decorator,
                &theme,
                window,
                cx,
            )
        } else if let Some(page) = pages.into_iter().nth(active_page_idx) {
            render_active_page_pane(
                active_page_idx,
                page,
                header_right_inset,
                &state,
                &content_scroll,
                &decorator,
                &theme,
                window,
                cx,
            )
        } else {
            div().flex_1().min_w(px(0.0)).h_full().into_any_element()
        };

        div()
            .id(self.id)
            .size_full()
            .flex()
            .flex_row()
            .overflow_hidden()
            .on_key_down(move |event: &KeyDownEvent, _window, _cx| {
                // Keep Escape bubbling cleanly to any enclosing Dialog while preventing stray edits.
                let _ = event;
            })
            .child(sidebar)
            .child(right_pane)
            .into_any_element()
    }
}

#[allow(clippy::too_many_arguments)]
fn render_active_page_pane(
    page_idx: usize,
    page: SettingsPage,
    header_right_inset: f32,
    state: &Entity<SettingsLayoutState>,
    content_scroll: &ScrollHandle,
    decorator: &Option<SettingsElementDecorator>,
    theme: &OrbitTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let any_modified = page.resettable
        && page
            .groups
            .iter()
            .any(|g| g.items.iter().any(|item| item.field.is_modified(cx)));

    let reset_handlers: Rc<Vec<ResetHandler>> = if any_modified {
        let mut handlers: Vec<ResetHandler> = Vec::new();
        for group in &page.groups {
            for item in &group.items {
                if item.field.is_modified(cx) {
                    if let Some(action) = &item.field.on_reset_action {
                        handlers.push(Rc::clone(action));
                    } else {
                        match &item.field.kind {
                            SettingsFieldKind::Switch {
                                set,
                                default_value: Some(default),
                                ..
                            } => {
                                let set = Rc::clone(set);
                                let default = *default;
                                handlers.push(Rc::new(move |_w, cx| set(default, cx)));
                            }
                            SettingsFieldKind::Input {
                                set,
                                default_value: Some(default),
                                ..
                            } => {
                                let set = Rc::clone(set);
                                let default = default.clone();
                                handlers.push(Rc::new(move |_w, cx| set(default.clone(), cx)));
                            }
                            SettingsFieldKind::NumberInput {
                                set,
                                default_value: Some(default),
                                ..
                            } => {
                                let set = Rc::clone(set);
                                let default = *default;
                                handlers.push(Rc::new(move |_w, cx| set(default, cx)));
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        Rc::new(handlers)
    } else {
        Rc::new(Vec::new())
    };

    let mut header = div()
        .id("orbit-settings-page-header")
        .debug_selector(|| "orbit-settings-page-header".to_string())
        .w_full()
        .pl(px(24.0))
        .pr(px(header_right_inset))
        .pt(px(18.0))
        .pb(px(12.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            apply_text_step(div(), theme.typography.size_xl)
                .font(theme.typography.ui_font(FontWeight::BOLD))
                .text_color(theme.text.primary)
                .child(page.title.clone()),
        );

    if any_modified {
        let reset_all = Rc::clone(&reset_handlers);
        let reset_btn = div()
            .id("reset")
            .debug_selector(|| "reset".to_string())
            .child(
                Button::new("orbit-settings-reset-btn", "Reset")
                    .variant(ButtonVariant::Secondary)
                    .size(ButtonSize::Xs)
                    .on_click(move |_, window, cx| {
                        for handler in reset_all.iter() {
                            handler(window, cx);
                        }
                    }),
            );
        let reset_el = match decorator {
            Some(dec) => dec(reset_btn, "Reset"),
            None => reset_btn.into_any_element(),
        };
        header = header.child(reset_el);
    }

    header.style().refine(&page.header_style);

    let mut scroll_body = div()
        .id(("orbit-settings-page-scroll", page_idx))
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .overflow_y_scroll()
        .track_scroll(content_scroll)
        .px(px(24.0))
        .pb(px(24.0))
        .flex()
        .flex_col()
        .gap(px(18.0));

    for (group_idx, group) in page.groups.into_iter().enumerate() {
        scroll_body = scroll_body.child(render_settings_group(
            page_idx, group_idx, group, state, decorator, theme, window, cx,
        ));
    }

    div()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(header)
        .child(scroll_body)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_search_results_pane(
    pages: &[SettingsPage],
    query: &str,
    query_lower: &str,
    header_right_inset: f32,
    state: &Entity<SettingsLayoutState>,
    content_scroll: &ScrollHandle,
    decorator: &Option<SettingsElementDecorator>,
    theme: &OrbitTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut results = div()
        .id("orbit-settings-search-results")
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .overflow_y_scroll()
        .track_scroll(content_scroll)
        .px(px(24.0))
        .pb(px(24.0))
        .flex()
        .flex_col()
        .gap(px(10.0));

    let mut matched_count = 0usize;
    for (page_idx, page) in pages.iter().enumerate() {
        for (group_idx, group) in page.groups.iter().enumerate() {
            let group_title = group.title.as_deref();
            for (item_idx, item) in group.items.iter().enumerate() {
                if item.matches_query(query_lower, group_title, page.title.as_ref()) {
                    matched_count += 1;
                    let key = format!("p{page_idx}-g{group_idx}-i{item_idx}");
                    results = results.child(render_settings_item_ref(
                        &key, item, state, decorator, theme, window, cx,
                    ));
                }
            }
        }
    }

    if matched_count == 0 {
        results = results.child(
            GlassSurface::with_tier(GlassTier::Subtle)
                .w_full()
                .p(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    apply_text_step(div(), theme.typography.size_sm)
                        .text_color(theme.text.muted)
                        .child(format!("No settings matching \"{query}\".")),
                ),
        );
    }

    div()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(
            div()
                .id("orbit-settings-search-header")
                .debug_selector(|| "orbit-settings-search-header".to_string())
                .w_full()
                .pl(px(24.0))
                .pr(px(header_right_inset))
                .pt(px(18.0))
                .pb(px(12.0))
                .child(
                    apply_text_step(div(), theme.typography.size_xl)
                        .font(theme.typography.ui_font(FontWeight::BOLD))
                        .text_color(theme.text.primary)
                        .truncate()
                        .child(format!("Search: {query}")),
                ),
        )
        .child(results)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_settings_group(
    page_idx: usize,
    group_idx: usize,
    group: SettingsGroup,
    state: &Entity<SettingsLayoutState>,
    decorator: &Option<SettingsElementDecorator>,
    theme: &OrbitTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut section = div().w_full().flex().flex_col().gap(px(8.0));

    if group.title.is_some() || group.description.is_some() {
        let mut heading = div().px(px(4.0)).flex().flex_col().gap(px(2.0));
        if let Some(title) = group.title {
            heading = heading.child(
                apply_text_step(div(), theme.typography.size_xs)
                    .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                    .text_color(theme.text.secondary)
                    .child(title),
            );
        }
        if let Some(desc) = group.description {
            heading = heading.child(
                apply_text_step(div(), theme.typography.size_xs)
                    .text_color(theme.text.muted)
                    .child(desc),
            );
        }
        section = section.child(heading);
    }

    for (item_idx, item) in group.items.iter().enumerate() {
        let key = format!("p{page_idx}-g{group_idx}-i{item_idx}");
        section = section.child(render_settings_item_ref(
            &key, item, state, decorator, theme, window, cx,
        ));
    }

    section.into_any_element()
}

fn render_settings_item_ref(
    field_key: &str,
    item: &SettingsItem,
    state: &Entity<SettingsLayoutState>,
    decorator: &Option<SettingsElementDecorator>,
    theme: &OrbitTheme,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let render_options = SettingsRenderOptions {
        layout: item.layout,
        disabled: item.field.disabled,
    };

    let control_el = render_settings_field(field_key, &item.field, &render_options, state, window, cx);

    let item_id = item
        .title
        .as_deref()
        .map(|t| slugify_id("settings-item", t, 0))
        .unwrap_or_else(|| format!("settings-item-{field_key}"));

    let card_body = if let Some(title) = &item.title {
        let mut label_col = div().flex().flex_col().gap(px(2.0)).child(
            apply_text_step(div(), theme.typography.size_sm)
                .font(theme.typography.ui_font(FontWeight::MEDIUM))
                .text_color(theme.text.primary)
                .child(title.clone()),
        );
        if let Some(desc) = &item.description {
            label_col = label_col.child(
                apply_text_step(div(), theme.typography.size_xs)
                    .text_color(theme.text.muted)
                    .child(desc.clone()),
            );
        }

        let inner = match item.layout {
            Axis::Horizontal => div()
                .w_full()
                .min_h(px(52.0))
                .px(px(16.0))
                .py(px(10.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .child(label_col.flex_1().min_w(px(0.0)))
                .child(div().flex_shrink_0().child(control_el)),
            Axis::Vertical => div()
                .w_full()
                .px(px(16.0))
                .py(px(12.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(label_col)
                .child(div().w_full().child(control_el)),
        };

        let wrapper = div()
            .id(SharedString::from(item_id.clone()))
            .debug_selector(move || item_id.clone())
            .w_full()
            .child(inner);

        match decorator {
            Some(dec) => dec(wrapper, title.as_ref()),
            None => wrapper.into_any_element(),
        }
    } else {
        div()
            .id(SharedString::from(item_id.clone()))
            .debug_selector(move || item_id.clone())
            .w_full()
            .p(px(14.0))
            .child(control_el)
            .into_any_element()
    };

    GlassSurface::with_tier(GlassTier::Subtle)
        .w_full()
        .child(card_body)
        .into_any_element()
}

fn render_settings_field(
    field_key: &str,
    field: &SettingsField,
    options: &SettingsRenderOptions,
    state: &Entity<SettingsLayoutState>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    match &field.kind {
        SettingsFieldKind::Switch { get, set, .. } => {
            let checked = get(cx);
            let set = Rc::clone(set);
            Switch::new(SharedString::from(format!("settings-switch-{field_key}")), checked)
                .disabled(field.disabled)
                .on_toggle(move |next, _window, cx| {
                    set(*next, cx);
                })
                .into_any_element()
        }
        SettingsFieldKind::Input {
            get,
            set,
            placeholder,
            ..
        } => {
            let external_value = get(cx);
            let input_state = ensure_text_input(
                state,
                field_key,
                &external_value,
                placeholder.clone(),
                Rc::clone(set),
                window,
                cx,
            );
            Input::new(
                SharedString::from(format!("settings-input-{field_key}")),
                &input_state,
            )
            .size(InputSize::Sm)
            .disabled(field.disabled)
            .into_any_element()
        }
        SettingsFieldKind::NumberInput {
            options: num_opts,
            get,
            set,
            ..
        } => {
            let current = get(cx);
            let input_state = ensure_number_input(
                state,
                field_key,
                current,
                *num_opts,
                Rc::clone(set),
                window,
                cx,
            );
            div()
                .w(px(140.0))
                .child(
                    NumberInput::new(&input_state)
                        .size(InputSize::Sm)
                        .disabled(field.disabled),
                )
                .into_any_element()
        }
        SettingsFieldKind::Custom { render } => render(options, window, cx),
    }
}

fn ensure_text_input(
    layout_state: &Entity<SettingsLayoutState>,
    field_key: &str,
    external_value: &SharedString,
    placeholder: Option<SharedString>,
    set: StringSetter,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    let existing = layout_state
        .read(cx)
        .text_inputs
        .get(field_key)
        .map(|entry| entry.state.clone());

    let input_state = if let Some(entity) = existing {
        entity
    } else {
        let initial = external_value.clone();
        let placeholder_init = placeholder.clone();
        let entity = cx.new(|cx| {
            let mut input = InputState::new(window, cx).default_value(initial);
            if let Some(ph) = placeholder_init {
                input = input.placeholder(ph);
            }
            input
        });
        layout_state.update(cx, |s, cx| {
            let input_for_sub = entity.clone();
            let sub = cx.subscribe(&entity, move |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    let next = input_for_sub.read(cx).value().clone();
                    set(next, cx);
                }
            });
            s.text_inputs.insert(
                field_key.to_string(),
                CachedFieldInput {
                    state: entity.clone(),
                    _sub: sub,
                },
            );
        });
        entity
    };

    if input_state.read(cx).value() != external_value {
        let target = external_value.clone();
        input_state.update(cx, |input, cx| {
            input.set_value(target, window, cx);
        });
    }
    input_state
}

fn ensure_number_input(
    layout_state: &Entity<SettingsLayoutState>,
    field_key: &str,
    current_value: f64,
    num_opts: NumberFieldOptions,
    set: NumberSetter,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    let existing = layout_state
        .read(cx)
        .number_inputs
        .get(field_key)
        .map(|entry| entry.state.clone());

    let formatted = format_number_value(current_value);
    let input_state = if let Some(entity) = existing {
        entity
    } else {
        let initial = formatted.clone();
        let entity = cx.new(|cx| InputState::new(window, cx).default_value(initial));
        layout_state.update(cx, |s, cx| {
            let input_for_change = entity.clone();
            let set_for_change = Rc::clone(&set);
            let sub_change = cx.subscribe(&entity, move |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change)
                    && let Ok(parsed) = input_for_change.read(cx).value().trim().parse::<f64>()
                {
                    let clamped = parsed.clamp(num_opts.min, num_opts.max);
                    set_for_change(clamped, cx);
                }
            });

            let input_for_step = entity.clone();
            let sub_step = cx.subscribe_in(
                &entity,
                window,
                move |_, _, event: &NumberInputEvent, window, cx| {
                    let NumberInputEvent::Step(action) = event;
                    let base = input_for_step
                        .read(cx)
                        .value()
                        .trim()
                        .parse::<f64>()
                        .unwrap_or(num_opts.min);
                    let delta = match action {
                        StepAction::Increment => num_opts.step,
                        StepAction::Decrement => -num_opts.step,
                    };
                    let next = (base + delta).clamp(num_opts.min, num_opts.max);
                    input_for_step.update(cx, |input, cx| {
                        input.set_value(format_number_value(next), window, cx);
                    });
                    set(next, cx);
                },
            );

            // Store both subscriptions cleanly under distinct keys so both remain active.
            s.number_inputs.insert(
                field_key.to_string(),
                CachedFieldInput {
                    state: entity.clone(),
                    _sub: sub_change,
                },
            );
            s.number_inputs.insert(
                format!("{field_key}::step"),
                CachedFieldInput {
                    state: entity.clone(),
                    _sub: sub_step,
                },
            );
        });
        entity
    };

    let current_text = input_state.read(cx).value().trim().to_string();
    let parsed_matches = current_text
        .parse::<f64>()
        .is_ok_and(|parsed| (parsed - current_value).abs() < 1e-6);
    if !parsed_matches && !input_state.read(cx).focus_handle(cx).is_focused(window) {
        input_state.update(cx, |input, cx| {
            input.set_value(formatted, window, cx);
        });
    }
    input_state
}
