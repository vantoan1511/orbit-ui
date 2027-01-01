use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, Context, Entity, KeyDownEvent, Keystroke, Pixels, Render, ScrollHandle, SharedString,
    TestAppContext, TextAlign, UniformListScrollHandle, Window, div, prelude::*, px,
};

use crate::{
    Column, ColumnSort, DataTable, OrbitTheme, Pagination, PaginationSlot, Scrollbar, Skeleton,
    TableDelegate, TableEvent, TableState, compute_scrollbar_thumb, h_split,
    normalize_split_ratios, resize_adjacent_split_ratios, resolve_pagination_slots,
    scroll_offset_from_thumb_origin, split_panel, v_split,
};

#[test]
fn test_pagination_slots_handle_compact_and_ellipsis_ranges() {
    assert_eq!(resolve_pagination_slots(1, 0), vec![PaginationSlot::Page(1)]);
    assert_eq!(
        resolve_pagination_slots(3, 5),
        vec![
            PaginationSlot::Page(1),
            PaginationSlot::Page(2),
            PaginationSlot::Page(3),
            PaginationSlot::Page(4),
            PaginationSlot::Page(5),
        ]
    );
    assert_eq!(
        resolve_pagination_slots(2, 12),
        vec![
            PaginationSlot::Page(1),
            PaginationSlot::Page(2),
            PaginationSlot::Page(3),
            PaginationSlot::Page(4),
            PaginationSlot::Page(5),
            PaginationSlot::Ellipsis,
            PaginationSlot::Page(12),
        ]
    );
    assert_eq!(
        resolve_pagination_slots(6, 12),
        vec![
            PaginationSlot::Page(1),
            PaginationSlot::Ellipsis,
            PaginationSlot::Page(5),
            PaginationSlot::Page(6),
            PaginationSlot::Page(7),
            PaginationSlot::Ellipsis,
            PaginationSlot::Page(12),
        ]
    );
    assert_eq!(
        resolve_pagination_slots(11, 12),
        vec![
            PaginationSlot::Page(1),
            PaginationSlot::Ellipsis,
            PaginationSlot::Page(8),
            PaginationSlot::Page(9),
            PaginationSlot::Page(10),
            PaginationSlot::Page(11),
            PaginationSlot::Page(12),
        ]
    );
}

#[test]
fn test_scrollbar_thumb_math_and_clamping() {
    // Fits within viewport -> no scrollbar needed
    assert_eq!(compute_scrollbar_thumb(400.0, 0.0, 0.0, 396.0, 28.0), None);
    assert_eq!(
        compute_scrollbar_thumb(400.0, f32::NAN, 0.0, 396.0, 28.0),
        None
    );

    // Tiny track shorter than minimum thumb floor must not panic
    assert_eq!(
        compute_scrollbar_thumb(4.0, 5000.0, 0.0, 4.0, 28.0),
        Some((0.0, 4.0))
    );

    // Half visible -> thumb is half of track
    let Some((offset_top, thumb_len)) = compute_scrollbar_thumb(200.0, 200.0, 0.0, 200.0, 28.0)
    else {
        panic!("expected thumb geometry");
    };
    assert!((offset_top - 0.0).abs() < 0.01);
    assert!((thumb_len - 100.0).abs() < 0.01);

    let Some((offset_bottom, _)) = compute_scrollbar_thumb(200.0, 200.0, -200.0, 200.0, 28.0)
    else {
        panic!("expected thumb geometry at bottom");
    };
    assert!((offset_bottom - 100.0).abs() < 0.01);

    // Huge content clamps thumb to min_thumb_len
    let Some((_, min_thumb)) = compute_scrollbar_thumb(100.0, 100_000.0, 0.0, 200.0, 28.0) else {
        panic!("expected min-clamped thumb");
    };
    assert!((min_thumb - 28.0).abs() < 0.01);

    // Inverse mapping
    assert!((scroll_offset_from_thumb_origin(0.0, 200.0, 100.0, 200.0) - 0.0).abs() < 0.01);
    assert!((scroll_offset_from_thumb_origin(50.0, 200.0, 100.0, 200.0) - (-100.0)).abs() < 0.01);
    assert!((scroll_offset_from_thumb_origin(500.0, 200.0, 100.0, 200.0) - (-200.0)).abs() < 0.01);
}

#[test]
fn test_split_pane_ratio_normalization_and_bounded_resizing() {
    assert_eq!(normalize_split_ratios(&[], 2), vec![0.5, 0.5]);
    assert_eq!(normalize_split_ratios(&[0.0, f32::NAN], 2), vec![0.5, 0.5]);
    let norm = normalize_split_ratios(&[1.0, 3.0], 2);
    assert!((norm[0] - 0.25).abs() < 0.001);
    assert!((norm[1] - 0.75).abs() < 0.001);

    let mut ratios = vec![0.5, 0.5];
    let mins = [100.0, 100.0];
    let maxs = [Some(700.0), None];
    assert!(resize_adjacent_split_ratios(
        &mut ratios,
        0,
        100.0,
        1000.0,
        &mins,
        &maxs
    ));
    assert!((ratios[0] - 0.6).abs() < 0.001);
    assert!((ratios[1] - 0.4).abs() < 0.001);

    // Clamp against max_size of left panel (700px -> 0.7)
    assert!(resize_adjacent_split_ratios(
        &mut ratios,
        0,
        400.0,
        1000.0,
        &mins,
        &maxs
    ));
    assert!((ratios[0] - 0.7).abs() < 0.001);
    assert!((ratios[1] - 0.3).abs() < 0.001);

    // Clamp against min_size of left panel (100px -> 0.1)
    assert!(resize_adjacent_split_ratios(
        &mut ratios,
        0,
        -900.0,
        1000.0,
        &mins,
        &maxs
    ));
    assert!((ratios[0] - 0.1).abs() < 0.001);
    assert!((ratios[1] - 0.9).abs() < 0.001);

    // Invalid handle index or non-finite delta is a no-op
    assert!(!resize_adjacent_split_ratios(
        &mut ratios,
        1,
        50.0,
        1000.0,
        &mins,
        &maxs
    ));
    assert!(!resize_adjacent_split_ratios(
        &mut ratios,
        0,
        f32::NAN,
        1000.0,
        &mins,
        &maxs
    ));
}

#[test]
fn test_column_sort_cycle_and_width_clamp() {
    assert_eq!(ColumnSort::Default.next_cycle(), ColumnSort::Ascending);
    assert_eq!(ColumnSort::Ascending.next_cycle(), ColumnSort::Descending);
    assert_eq!(ColumnSort::Descending.next_cycle(), ColumnSort::Default);

    let col = Column::new("name", "Name")
        .min_width(px(80.0))
        .max_width(px(400.0))
        .text_right();
    assert_eq!(col.align, TextAlign::Right);
    assert_eq!(col.clamp_width(20.0), px(80.0));
    assert_eq!(col.clamp_width(999.0), px(400.0));
    assert_eq!(col.clamp_width(f32::NAN), px(80.0));
}

struct MockTableDelegate {
    columns: Vec<Column>,
    rows: Vec<SharedString>,
    loading: bool,
    last_sort: Rc<RefCell<Option<(usize, ColumnSort)>>>,
}

impl TableDelegate for MockTableDelegate {
    fn columns_count(&self, _cx: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _cx: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _cx: &App) -> Column {
        self.columns.get(col_ix).cloned().unwrap_or_default()
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let label = self
            .rows
            .get(row_ix)
            .cloned()
            .unwrap_or_else(|| SharedString::from(""));
        div().child(format!("{label}:{col_ix}"))
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) {
        *self.last_sort.borrow_mut() = Some((col_ix, sort));
    }

    fn loading(&self, _cx: &App) -> bool {
        self.loading
    }

    fn fit_column(
        &mut self,
        col_ix: usize,
        _window: &mut Window,
        _cx: &mut Context<TableState<Self>>,
    ) -> Option<Pixels> {
        (col_ix == 0).then_some(px(210.0))
    }
}

struct Phase4Host {
    table: Entity<TableState<MockTableDelegate>>,
    scroll: ScrollHandle,
    list_scroll: UniformListScrollHandle,
}

impl Render for Phase4Host {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        h_split("phase4-root-split")
            .child(
                split_panel().min_size(px(120.0)).child(
                    v_split("phase4-left-split")
                        .child(
                            split_panel().child(
                                div()
                                    .relative()
                                    .size_full()
                                    .child(
                                        div()
                                            .id("scroll-box")
                                            .size_full()
                                            .overflow_scroll()
                                            .track_scroll(&self.scroll)
                                            .child(Skeleton::new().w(px(120.0)).h(px(14.0)))
                                            .child(
                                                Pagination::new("phase4-pg")
                                                    .current_page(2)
                                                    .total_pages(10),
                                            ),
                                    )
                                    .child(Scrollbar::vertical(&self.scroll)),
                            ),
                        )
                        .child(
                            split_panel().child(
                                div()
                                    .relative()
                                    .size_full()
                                    .child(Scrollbar::new(&self.list_scroll)),
                            ),
                        ),
                ),
            )
            .child(
                split_panel().child(
                    div()
                        .size_full()
                        .flex()
                        .flex_col()
                        .child(DataTable::new(&self.table).bordered(true).stripe(true)),
                ),
            )
    }
}

#[gpui::test]
fn test_phase4_table_split_scrollbar_render_and_events(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        crate::set_theme(OrbitTheme::dark(), cx);
    });

    let last_sort = Rc::new(RefCell::new(None));
    let events: Rc<RefCell<Vec<TableEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let events_sub = Rc::clone(&events);

    let (host, visual_cx) = cx.add_window_view(|window, cx| {
        let delegate = MockTableDelegate {
            columns: vec![
                Column::new("name", "Name")
                    .width(px(180.0))
                    .min_width(px(80.0))
                    .sort(ColumnSort::Default),
                Column::new("status", "Status")
                    .width(px(110.0))
                    .sort(ColumnSort::Default),
            ],
            rows: vec!["pod-a".into(), "pod-b".into(), "pod-c".into()],
            loading: false,
            last_sort: Rc::clone(&last_sort),
        };
        let table = cx.new(|cx| {
            TableState::new(delegate, window, cx)
                .col_movable(false)
                .col_selectable(false)
        });
        let sub = cx.subscribe(&table, move |_host, _table, ev: &TableEvent, _cx| {
            events_sub.borrow_mut().push(ev.clone());
        });
        sub.detach();
        Phase4Host {
            table,
            scroll: ScrollHandle::new(),
            list_scroll: UniformListScrollHandle::new(),
        }
    });

    // Draw populated table + split panes + scrollbars + skeleton + pagination
    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });

    // Exercise keyboard selection, refresh, loading & empty renders
    visual_cx.update(|window, cx| {
        let table = host.read(cx).table.clone();
        table.update(cx, |st, cx| {
            assert_eq!(st.col_width(0), Some(px(180.0)));
            st.set_selected_row(Some(0), cx);
            assert_eq!(st.selected_row(), Some(0));
            st.clear_selection(cx);
            assert_eq!(st.selected_row(), None);
        });

        // Switch to loading state and draw
        table.update(cx, |st, cx| {
            st.delegate_mut().rows.clear();
            st.delegate_mut().loading = true;
            st.refresh(cx);
        });
        let _ = window.draw(cx);

        // Switch to empty state and draw
        table.update(cx, |st, cx| {
            st.delegate_mut().loading = false;
            st.refresh(cx);
        });
        let _ = window.draw(cx);

        // Ensure KeyDownEvent & Keystroke types remain wired cleanly
        let Ok(ks) = Keystroke::parse("down") else {
            panic!("valid keystroke");
        };
        let _ev = KeyDownEvent {
            keystroke: ks,
            is_held: false,
            prefer_character_input: false,
        };
    });

    assert!(events.borrow().contains(&TableEvent::ClearSelection));
}
