use gpui::{
    App, Context, CursorStyle, Div, ElementId, Entity, EventEmitter, FocusHandle, Focusable,
    FontWeight, IntoElement, KeyDownEvent, ListHorizontalSizingBehavior, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, RenderOnce, ScrollStrategy,
    SharedString, Stateful, TextAlign, UniformListScrollHandle, Window, div, prelude::*, px,
    uniform_list,
};

use crate::components::empty_state::EmptyState;
use crate::components::scrollbar::Scrollbar;
use crate::components::skeleton::Skeleton;
use crate::theme::{OrbitTheme, apply_text_step, rgba_hex};

const DEFAULT_HEADER_HEIGHT_PX: f32 = 32.0;
const DEFAULT_ROW_HEIGHT_PX: f32 = 36.0;
const DEFAULT_COL_WIDTH_PX: f32 = 120.0;
const DEFAULT_COL_MIN_WIDTH_PX: f32 = 40.0;
const DEFAULT_COL_MAX_WIDTH_PX: f32 = 1200.0;
const RESIZE_HANDLE_WIDTH_PX: f32 = 6.0;
const DEFAULT_SKELETON_ROW_COUNT: usize = 6;

/// Sort state for a sortable table [`Column`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColumnSort {
    #[default]
    Default,
    Ascending,
    Descending,
}

impl ColumnSort {
    /// Cycles `Default -> Ascending -> Descending -> Default`.
    pub const fn next_cycle(self) -> Self {
        match self {
            Self::Default => Self::Ascending,
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Default,
        }
    }
}

/// Optional sticky pinning side for a [`Column`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnFixed {
    Left,
}

/// Column metadata descriptor returned by [`TableDelegate::column`].
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub key: SharedString,
    pub name: SharedString,
    pub width: Pixels,
    pub min_width: Pixels,
    pub max_width: Pixels,
    pub align: TextAlign,
    pub sort: Option<ColumnSort>,
    pub fixed: Option<ColumnFixed>,
    pub resizable: bool,
    pub movable: bool,
    pub selectable: bool,
    pub no_padding: bool,
}

impl Default for Column {
    fn default() -> Self {
        Self::new("", "")
    }
}

impl Column {
    /// Creates a column with default width (`120px`), `Left` alignment, and resizing enabled.
    pub fn new(key: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            width: px(DEFAULT_COL_WIDTH_PX),
            min_width: px(DEFAULT_COL_MIN_WIDTH_PX),
            max_width: px(DEFAULT_COL_MAX_WIDTH_PX),
            align: TextAlign::Left,
            sort: None,
            fixed: None,
            resizable: true,
            movable: false,
            selectable: true,
            no_padding: false,
        }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub fn min_width(mut self, min_width: Pixels) -> Self {
        self.min_width = min_width;
        self
    }

    pub fn max_width(mut self, max_width: Pixels) -> Self {
        self.max_width = max_width;
        self
    }

    pub fn align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    pub fn text_left(mut self) -> Self {
        self.align = TextAlign::Left;
        self
    }

    pub fn text_center(mut self) -> Self {
        self.align = TextAlign::Center;
        self
    }

    pub fn text_right(mut self) -> Self {
        self.align = TextAlign::Right;
        self
    }

    pub fn p_0(mut self) -> Self {
        self.no_padding = true;
        self
    }

    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    pub fn movable(mut self, movable: bool) -> Self {
        self.movable = movable;
        self
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn sort(mut self, sort: ColumnSort) -> Self {
        self.sort = Some(sort);
        self
    }

    pub fn fixed(mut self, fixed: ColumnFixed) -> Self {
        self.fixed = Some(fixed);
        self
    }

    /// Clamps a candidate width in pixels to `[min_width, max_width]`.
    pub fn clamp_width(&self, candidate: f32) -> Pixels {
        let min_w = f32::from(self.min_width).max(16.0);
        let max_w = f32::from(self.max_width).max(min_w);
        if !candidate.is_finite() {
            return px(min_w);
        }
        px(candidate.clamp(min_w, max_w))
    }
}

/// Events emitted by [`TableState`] for selection, context menus, and column resizing.
#[derive(Debug, Clone, PartialEq)]
pub enum TableEvent {
    ColumnWidthsChanged(Vec<Pixels>),
    SelectRow(usize),
    DoubleClickedRow(usize),
    RightClickedRow(Option<usize>),
    ClearSelection,
}

/// Data and rendering delegate driving a [`TableState`] + [`DataTable`].
pub trait TableDelegate: Sized + 'static {
    fn columns_count(&self, cx: &App) -> usize;
    fn rows_count(&self, cx: &App) -> usize;
    fn column(&self, col_ix: usize, cx: &App) -> Column;

    fn render_th(
        &mut self,
        col_ix: usize,
        _window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let col = self.column(col_ix, cx);
        let theme = OrbitTheme::get(cx);
        apply_text_step(div().w_full().min_w(px(0.0)).truncate(), theme.typography.size_xs)
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.text.muted)
            .child(col.name)
    }

    fn render_tr(
        &mut self,
        row_ix: usize,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> Stateful<Div> {
        div().id(("orbit-table-row", row_ix))
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        window: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement;

    fn perform_sort(
        &mut self,
        _col_ix: usize,
        _sort: ColumnSort,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) {
    }

    fn loading(&self, _cx: &App) -> bool {
        false
    }

    fn render_empty(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        EmptyState::new("No rows to display.").compact(true)
    }

    fn fit_column(
        &mut self,
        _col_ix: usize,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> Option<Pixels> {
        None
    }
}

#[derive(Debug, Clone, Copy)]
struct ColumnResizeDrag {
    col_ix: usize,
    start_x: f32,
    start_width: f32,
    changed: bool,
}

/// Persistent interactive state entity for a virtualized [`DataTable`].
pub struct TableState<D: TableDelegate> {
    delegate: D,
    columns: Vec<Column>,
    col_widths: Vec<Pixels>,
    selected_row: Option<usize>,
    row_height: Pixels,
    header_height: Pixels,
    col_movable: bool,
    col_selectable: bool,
    scroll_handle: UniformListScrollHandle,
    focus_handle: FocusHandle,
    resize_drag: Option<ColumnResizeDrag>,
}

impl<D: TableDelegate> EventEmitter<TableEvent> for TableState<D> {}

impl<D: TableDelegate> Focusable for TableState<D> {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl<D: TableDelegate> TableState<D> {
    /// Creates a new [`TableState`] initialized from `delegate`.
    pub fn new(delegate: D, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let count = delegate.columns_count(cx);
        let mut columns = Vec::with_capacity(count);
        let mut col_widths = Vec::with_capacity(count);
        for ix in 0..count {
            let col = delegate.column(ix, cx);
            col_widths.push(col.clamp_width(f32::from(col.width)));
            columns.push(col);
        }

        Self {
            delegate,
            columns,
            col_widths,
            selected_row: None,
            row_height: px(DEFAULT_ROW_HEIGHT_PX),
            header_height: px(DEFAULT_HEADER_HEIGHT_PX),
            col_movable: false,
            col_selectable: false,
            scroll_handle: UniformListScrollHandle::new(),
            focus_handle: cx.focus_handle(),
            resize_drag: None,
        }
    }

    pub fn col_movable(mut self, movable: bool) -> Self {
        self.col_movable = movable;
        self
    }

    pub fn col_selectable(mut self, selectable: bool) -> Self {
        self.col_selectable = selectable;
        self
    }

    pub fn row_height(mut self, height: Pixels) -> Self {
        self.row_height = height;
        self
    }

    pub fn header_height(mut self, height: Pixels) -> Self {
        self.header_height = height;
        self
    }

    pub fn delegate(&self) -> &D {
        &self.delegate
    }

    pub fn delegate_mut(&mut self) -> &mut D {
        &mut self.delegate
    }

    pub fn col_width(&self, col_ix: usize) -> Option<Pixels> {
        self.col_widths.get(col_ix).copied()
    }

    pub fn col_widths(&self) -> &[Pixels] {
        &self.col_widths
    }

    pub fn selected_row(&self) -> Option<usize> {
        self.selected_row
    }

    pub fn set_selected_row(&mut self, row_ix: Option<usize>, cx: &mut Context<Self>) {
        self.selected_row = row_ix;
        cx.notify();
    }

    pub fn clear_selection(&mut self, cx: &mut Context<Self>) {
        if self.selected_row.take().is_some() {
            cx.emit(TableEvent::ClearSelection);
            cx.notify();
        }
    }

    pub fn scroll_handle(&self) -> &UniformListScrollHandle {
        &self.scroll_handle
    }

    /// Re-syncs cached column descriptors and widths from [`TableDelegate`].
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let count = self.delegate.columns_count(cx);
        let mut next_columns = Vec::with_capacity(count);
        let mut next_widths = Vec::with_capacity(count);
        for ix in 0..count {
            let col = self.delegate.column(ix, cx);
            next_widths.push(col.clamp_width(f32::from(col.width)));
            next_columns.push(col);
        }
        self.columns = next_columns;
        self.col_widths = next_widths;
        let row_count = self.delegate.rows_count(cx);
        if self.selected_row.is_some_and(|ix| ix >= row_count) {
            self.selected_row = None;
        }
        cx.notify();
    }

    fn toggle_column_sort(&mut self, col_ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(current_sort) = self.columns.get(col_ix).and_then(|c| c.sort) else {
            return;
        };
        let next_sort = current_sort.next_cycle();
        for (ix, col) in self.columns.iter_mut().enumerate() {
            if col.sort.is_some() {
                col.sort = Some(if ix == col_ix {
                    next_sort
                } else {
                    ColumnSort::Default
                });
            }
        }
        self.delegate.perform_sort(col_ix, next_sort, window, cx);
        cx.notify();
    }

    fn start_column_resize(&mut self, col_ix: usize, start_x: f32) {
        let Some(col) = self.columns.get(col_ix) else {
            return;
        };
        if !col.resizable {
            return;
        }
        let start_width = self
            .col_widths
            .get(col_ix)
            .copied()
            .unwrap_or(col.width);
        self.resize_drag = Some(ColumnResizeDrag {
            col_ix,
            start_x,
            start_width: f32::from(start_width),
            changed: false,
        });
    }

    fn update_column_resize(&mut self, pointer_x: f32, cx: &mut Context<Self>) {
        let Some(mut drag) = self.resize_drag else {
            return;
        };
        let Some(col) = self.columns.get(drag.col_ix) else {
            self.resize_drag = None;
            return;
        };
        let candidate = drag.start_width + (pointer_x - drag.start_x);
        let clamped = col.clamp_width(candidate);
        if let Some(slot) = self.col_widths.get_mut(drag.col_ix)
            && (f32::from(*slot) - f32::from(clamped)).abs() > 0.25
        {
            *slot = clamped;
            drag.changed = true;
            self.resize_drag = Some(drag);
            cx.notify();
        }
    }

    fn finish_column_resize(&mut self, cx: &mut Context<Self>) {
        if let Some(drag) = self.resize_drag.take()
            && drag.changed
        {
            cx.emit(TableEvent::ColumnWidthsChanged(self.col_widths.clone()));
            cx.notify();
        }
    }

    fn fit_column_width(&mut self, col_ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(fitted) = self.delegate.fit_column(col_ix, window, cx) else {
            return;
        };
        let Some(col) = self.columns.get(col_ix) else {
            return;
        };
        let clamped = col.clamp_width(f32::from(fitted));
        if let Some(slot) = self.col_widths.get_mut(col_ix) {
            *slot = clamped;
            cx.emit(TableEvent::ColumnWidthsChanged(self.col_widths.clone()));
            cx.notify();
        }
    }

    fn handle_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let row_count = self.delegate.rows_count(cx);
        match event.keystroke.key.as_str() {
            "down" => {
                if row_count == 0 {
                    return;
                }
                let next = match self.selected_row {
                    Some(ix) => (ix + 1).min(row_count - 1),
                    None => 0,
                };
                self.selected_row = Some(next);
                self.scroll_handle
                    .scroll_to_item(next, ScrollStrategy::Nearest);
                cx.emit(TableEvent::SelectRow(next));
                cx.notify();
            }
            "up" => {
                if row_count == 0 {
                    return;
                }
                let next = match self.selected_row {
                    Some(ix) => ix.saturating_sub(1),
                    None => row_count - 1,
                };
                self.selected_row = Some(next);
                self.scroll_handle
                    .scroll_to_item(next, ScrollStrategy::Nearest);
                cx.emit(TableEvent::SelectRow(next));
                cx.notify();
            }
            "enter" => {
                if let Some(ix) = self.selected_row
                    && ix < row_count
                {
                    cx.emit(TableEvent::DoubleClickedRow(ix));
                }
            }
            "escape" => {
                self.clear_selection(cx);
            }
            _ => {}
        }
    }

    fn select_row_from_click(&mut self, row_ix: usize, click_count: usize, cx: &mut Context<Self>) {
        self.selected_row = Some(row_ix);
        if click_count >= 2 {
            cx.emit(TableEvent::DoubleClickedRow(row_ix));
        } else {
            cx.emit(TableEvent::SelectRow(row_ix));
        }
        cx.notify();
    }

    fn right_click_row(&mut self, row_ix: usize, cx: &mut Context<Self>) {
        self.selected_row = Some(row_ix);
        cx.emit(TableEvent::RightClickedRow(Some(row_ix)));
        cx.notify();
    }
}

/// Virtualized DevTools data table with sticky sortable/resizable headers, keyboard navigation,
/// row selection, and glass scrollbars.
#[derive(IntoElement)]
pub struct DataTable<D: TableDelegate> {
    state: Entity<TableState<D>>,
    stripe: bool,
    bordered: bool,
}

impl<D: TableDelegate> DataTable<D> {
    /// Creates a [`DataTable`] view bound to `state`.
    pub fn new(state: &Entity<TableState<D>>) -> Self {
        Self {
            state: state.clone(),
            stripe: false,
            bordered: true,
        }
    }

    /// Toggles subtle alternating row striping.
    pub fn stripe(mut self, stripe: bool) -> Self {
        self.stripe = stripe;
        self
    }

    /// Toggles the outer table border frame.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
}

impl<D: TableDelegate> RenderOnce for DataTable<D> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let state = self.state.clone();
        let stripe = self.stripe;
        let bordered = self.bordered;

        let (
            columns,
            col_widths,
            row_count,
            loading,
            header_height,
            row_height,
            selected_row,
            scroll_handle,
            focus_handle,
            resizing_col,
        ) = {
            let st = state.read(cx);
            (
                st.columns.clone(),
                st.col_widths.clone(),
                st.delegate.rows_count(cx),
                st.delegate.loading(cx),
                st.header_height,
                st.row_height,
                st.selected_row,
                st.scroll_handle.clone(),
                st.focus_handle.clone(),
                st.resize_drag.map(|d| d.col_ix),
            )
        };

        let total_width_px: f32 = col_widths.iter().map(|w| f32::from(*w)).sum();
        let scroll_x = scroll_handle.0.borrow().base_handle.offset().x;

        let header_bg = if theme.glass_config.tint < 0.95 {
            if theme.is_dark {
                rgba_hex(0xffffff, 0.05)
            } else {
                rgba_hex(0x0f172a, 0.04)
            }
        } else {
            theme.surface.bg_panel
        };

        let header_hover_bg = theme.surface.bg_hover;
        let mut header_cells = div()
            .flex()
            .flex_row()
            .items_center()
            .h(header_height)
            .w(px(total_width_px))
            .min_w_full()
            .ml(scroll_x);

        for (col_ix, col) in columns.iter().enumerate() {
            let width = col_widths.get(col_ix).copied().unwrap_or(col.width);
            let th_el = state.update(cx, |st, cx| {
                st.delegate.render_th(col_ix, window, cx).into_any_element()
            });
            let is_sortable = col.sort.is_some();
            let sort_glyph = match col.sort {
                Some(ColumnSort::Ascending) => Some("↑"),
                Some(ColumnSort::Descending) => Some("↓"),
                Some(ColumnSort::Default) => Some("↕"),
                None => None,
            };
            let sort_color = match col.sort {
                Some(ColumnSort::Ascending | ColumnSort::Descending) => theme.accent.accent,
                _ => theme.text.muted,
            };
            let icon_before_label = col.align == TextAlign::Right;

            let mut cell = div()
                .id(("orbit-table-th", col_ix))
                .relative()
                .w(width)
                .flex_shrink_0()
                .h_full()
                .flex()
                .items_center()
                .overflow_hidden()
                .when(!col.no_padding, |el| el.px(px(12.0)))
                .when(is_sortable, |el| {
                    let state_sort = state.clone();
                    el.cursor(CursorStyle::PointingHand)
                        .hover(move |s| s.bg(header_hover_bg))
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            state_sort.update(cx, |st, cx| {
                                st.toggle_column_sort(col_ix, window, cx);
                            });
                        })
                });

            let inner = if let Some(glyph) = sort_glyph {
                let indicator = apply_text_step(div(), theme.typography.size_2xs)
                    .flex_shrink_0()
                    .text_color(sort_color)
                    .child(glyph);
                let mut content_row = div()
                    .w_full()
                    .min_w(px(0.0))
                    .flex()
                    .items_center()
                    .gap(px(4.0));
                if icon_before_label {
                    content_row = content_row
                        .justify_end()
                        .child(indicator)
                        .child(div().min_w(px(0.0)).overflow_hidden().child(th_el));
                } else {
                    content_row = content_row
                        .child(div().flex_1().min_w(px(0.0)).overflow_hidden().child(th_el))
                        .child(indicator);
                }
                content_row.into_any_element()
            } else {
                th_el
            };

            cell = cell.child(inner);

            if col.resizable {
                let is_resizing = resizing_col == Some(col_ix);
                let state_resize = state.clone();
                let handle_color = if is_resizing {
                    theme.accent.accent
                } else {
                    theme.border.subtle
                };
                cell = cell.child(
                    div()
                        .id(("orbit-table-col-resize", col_ix))
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(px(RESIZE_HANDLE_WIDTH_PX))
                        .flex()
                        .items_center()
                        .justify_end()
                        .cursor(CursorStyle::ResizeLeftRight)
                        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, cx| {
                            cx.stop_propagation();
                            if event.click_count >= 2 {
                                state_resize.update(cx, |st, cx| {
                                    st.fit_column_width(col_ix, window, cx);
                                });
                            } else {
                                let start_x = f32::from(event.position.x);
                                state_resize.update(cx, |st, _| {
                                    st.start_column_resize(col_ix, start_x);
                                });
                            }
                        })
                        .child(
                            div()
                                .w(px(if is_resizing { 2.0 } else { 1.0 }))
                                .h(px(16.0))
                                .bg(handle_color),
                        ),
                );
            }

            header_cells = header_cells.child(cell);
        }

        let header = div()
            .id("orbit-table-header")
            .w_full()
            .h(header_height)
            .flex_shrink_0()
            .overflow_hidden()
            .bg(header_bg)
            .border_b_1()
            .border_color(theme.border.default)
            .child(header_cells);

        let body = if loading && row_count == 0 {
            let mut skeleton_list = div()
                .id("orbit-table-loading")
                .flex_1()
                .w_full()
                .flex()
                .flex_col()
                .overflow_hidden();
            for row_ix in 0..DEFAULT_SKELETON_ROW_COUNT {
                let mut row = div()
                    .id(("orbit-table-skeleton-row", row_ix))
                    .h(row_height)
                    .w(px(total_width_px))
                    .min_w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .border_b_1()
                    .border_color(theme.border.subtle);
                for (col_ix, col) in columns.iter().enumerate() {
                    let width = col_widths.get(col_ix).copied().unwrap_or(col.width);
                    let bar_w = (f32::from(width) * 0.55).clamp(16.0, 120.0);
                    let mut cell = div()
                        .w(width)
                        .flex_shrink_0()
                        .h_full()
                        .flex()
                        .items_center();
                    cell = if col.no_padding {
                        cell.justify_center()
                    } else {
                        cell.px(px(12.0))
                    };
                    row = row.child(cell.child(Skeleton::new().w(px(bar_w)).h(px(10.0))));
                }
                skeleton_list = skeleton_list.child(row);
            }
            skeleton_list.into_any_element()
        } else if row_count == 0 {
            let empty_el = state.update(cx, |st, cx| {
                st.delegate.render_empty(window, cx).into_any_element()
            });
            div()
                .id("orbit-table-empty")
                .flex_1()
                .w_full()
                .flex()
                .items_center()
                .justify_center()
                .child(empty_el)
                .into_any_element()
        } else {
            let state_list = state.clone();
            let columns_list = columns.clone();
            let widths_list = col_widths.clone();
            let theme_list = theme.clone();
            let hover_bg = theme.surface.bg_hover;
            let selected_bg = theme.accent.selection;
            let stripe_bg = if theme.is_dark {
                rgba_hex(0xffffff, 0.02)
            } else {
                rgba_hex(0x0f172a, 0.02)
            };

            let list = uniform_list(
                ElementId::Name("orbit-table-rows".into()),
                row_count,
                move |range, window, cx| {
                    let mut rows = Vec::with_capacity(range.len());
                    for row_ix in range {
                        let is_selected = selected_row == Some(row_ix);
                        let (mut tr, cells) = state_list.update(cx, |st, cx| {
                            let tr = st.delegate.render_tr(row_ix, window, cx);
                            let mut cells = Vec::with_capacity(columns_list.len());
                            for col_ix in 0..columns_list.len() {
                                cells.push(
                                    st.delegate
                                        .render_td(row_ix, col_ix, window, cx)
                                        .into_any_element(),
                                );
                            }
                            (tr, cells)
                        });

                        let state_left = state_list.clone();
                        let state_right = state_list.clone();
                        tr = tr
                            .h(row_height)
                            .w(px(total_width_px))
                            .min_w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .border_b_1()
                            .border_color(theme_list.border.subtle)
                            .when(is_selected, |el| el.bg(selected_bg))
                            .when(!is_selected && stripe && row_ix % 2 == 1, |el| el.bg(stripe_bg))
                            .hover(move |s| s.bg(hover_bg))
                            .on_mouse_down(
                                MouseButton::Left,
                                move |event: &MouseDownEvent, window, cx| {
                                    let click_count = event.click_count;
                                    state_left.update(cx, |st, cx| {
                                        window.focus(&st.focus_handle, cx);
                                        st.select_row_from_click(row_ix, click_count, cx);
                                    });
                                },
                            )
                            .on_mouse_down(MouseButton::Right, move |_, _window, cx| {
                                state_right.update(cx, |st, cx| {
                                    st.right_click_row(row_ix, cx);
                                });
                            });

                        for ((col, width), cell_el) in columns_list
                            .iter()
                            .zip(widths_list.iter())
                            .zip(cells)
                        {
                            tr = tr.child(
                                div()
                                    .w(*width)
                                    .flex_shrink_0()
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .overflow_hidden()
                                    .when(!col.no_padding, |el| el.px(px(12.0)))
                                    .child(cell_el),
                            );
                        }

                        rows.push(tr);
                    }
                    rows
                },
            )
            .track_scroll(&scroll_handle)
            .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
            .flex_1()
            .w_full()
            .min_h(px(0.0));

            let state_scroll = state.clone();
            div()
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .flex()
                .flex_col()
                .on_scroll(move |event, _window, cx| {
                    let delta = event.delta.pixel_delta(px(16.0));
                    if delta.x != px(0.0) || event.modifiers.shift {
                        state_scroll.update(cx, |_, cx| cx.notify());
                    }
                })
                .child(list)
                .child(Scrollbar::new(&scroll_handle).id("orbit-table-scrollbar"))
                .into_any_element()
        };

        let state_key = state.clone();
        let state_move = state.clone();
        let state_up = state;

        div()
            .id("orbit-data-table")
            .track_focus(&focus_handle)
            .flex()
            .flex_col()
            .flex_1()
            .w_full()
            .min_h(px(0.0))
            .overflow_hidden()
            .when(bordered, |el| {
                el.border_1()
                    .border_color(theme.border.default)
                    .rounded(theme.radius.control)
            })
            .on_key_down(move |event, window, cx| {
                state_key.update(cx, |st, cx| {
                    st.handle_key_down(event, window, cx);
                });
            })
            .on_mouse_move(move |event: &MouseMoveEvent, _window, cx| {
                if event.pressed_button == Some(MouseButton::Left) {
                    let x = f32::from(event.position.x);
                    state_move.update(cx, |st, cx| {
                        st.update_column_resize(x, cx);
                    });
                } else {
                    state_move.update(cx, |st, cx| {
                        st.finish_column_resize(cx);
                    });
                }
            })
            .on_mouse_up(MouseButton::Left, move |_: &MouseUpEvent, _window, cx| {
                state_up.update(cx, |st, cx| {
                    st.finish_column_resize(cx);
                });
            })
            .child(header)
            .child(body)
    }
}
