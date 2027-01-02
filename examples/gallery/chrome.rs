use std::rc::Rc;

use gpui::{
    AnyElement, App, Entity, FontWeight, ScrollHandle, SharedString, Window, WindowControlArea,
    div, prelude::*, px,
};
use orbit_ui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, GlassBackgroundMode,
    HoverHighlightGroup, InputSize, InputState, OrbitTheme, SearchInput, StatusDot, StatusTone,
    TabItem, TabVariant, Tabs, Tooltip, apply_text_step, rgba_hex,
};

use crate::catalog::{CatalogEntry, PageId, PageTab, TocItem, filter_catalog};

pub type PageSelectHandler = Rc<dyn Fn(PageId, &mut Window, &mut App)>;
pub type TabChangeHandler = Rc<dyn Fn(PageTab, &mut Window, &mut App)>;
pub type TocJumpHandler = Rc<dyn Fn(&'static str, usize, &mut Window, &mut App)>;
pub type SimpleActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

pub fn render_top_bar(
    theme: &OrbitTheme,
    background: GlassBackgroundMode,
    show_appearance: bool,
    on_toggle_theme: SimpleActionHandler,
    on_toggle_appearance: SimpleActionHandler,
) -> AnyElement {
    let toggle_label = if theme.is_dark { "Light" } else { "Dark" };
    let bg_label = match background {
        GlassBackgroundMode::Live => "Live",
        GlassBackgroundMode::Wallpaper => "Wallpaper",
        GlassBackgroundMode::Solid => "Solid",
    };
    let bar_bg = if theme.is_dark {
        rgba_hex(0xffffff, 0.03)
    } else {
        rgba_hex(0xffffff, 0.32)
    };
    let control_hover = if theme.is_dark {
        rgba_hex(0xffffff, 0.10)
    } else {
        rgba_hex(0x0f172a, 0.08)
    };
    let close_hover = rgba_hex(0xe81123, 0.85);

    div()
        .w_full()
        .h(px(46.0))
        .flex_shrink_0()
        .px(theme.spacing.md)
        .bg(bar_bg)
        .border_b_1()
        .border_color(theme.glass.border_rim)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.sm)
                .window_control_area(WindowControlArea::Drag)
                .child(StatusDot::new(StatusTone::Info).size(px(8.0)).pulse_ring(true))
                .child(
                    apply_text_step(
                        div()
                            .font(theme.typography.ui_font(FontWeight::BOLD))
                            .text_color(theme.text.primary),
                        theme.typography.size_base,
                    )
                    .child("Orbit UI"),
                )
                .child(
                    Badge::new(concat!("v", env!("CARGO_PKG_VERSION")))
                        .tone(StatusTone::Neutral)
                        .variant(BadgeVariant::Soft)
                        .tabular(true),
                )
                .child(
                    Badge::new(bg_label)
                        .tone(StatusTone::Info)
                        .variant(BadgeVariant::Soft),
                ),
        )
        .child(
            div()
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.xs)
                .child(
                    div()
                        .debug_selector(|| "gallery-theme-toggle".to_string())
                        .child(
                            Button::new("gallery-theme-toggle-btn", toggle_label)
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .shortcut_hint("T")
                                .tooltip(Tooltip::new("Toggle Dark / Light polarity").shortcut("T"))
                                .on_click(move |_event, window, cx| {
                                    on_toggle_theme(window, cx);
                                }),
                        ),
                )
                .child(
                    div()
                        .debug_selector(|| "gallery-appearance-toggle".to_string())
                        .child(
                            Button::new(
                                "gallery-appearance-toggle-btn",
                                if show_appearance {
                                    "Appearance ✓"
                                } else {
                                    "Appearance"
                                },
                            )
                            .variant(if show_appearance {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Secondary
                            })
                            .size(ButtonSize::Sm)
                            .shortcut_hint(",")
                            .tooltip(Tooltip::new("Configure Glass & Motion").shortcut(","))
                            .on_click(move |_event, window, cx| {
                                on_toggle_appearance(window, cx);
                            }),
                        ),
                )
                .child(
                    div()
                        .id("gallery-win-min")
                        .w(px(28.0))
                        .h(px(26.0))
                        .rounded(px(6.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_color(theme.text.secondary)
                        .hover(move |s| s.bg(control_hover))
                        .on_click(|_ev, window, _cx| window.minimize_window())
                        .child("—"),
                )
                .child(
                    div()
                        .id("gallery-win-max")
                        .w(px(28.0))
                        .h(px(26.0))
                        .rounded(px(6.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_color(theme.text.secondary)
                        .hover(move |s| s.bg(control_hover))
                        .on_click(|_ev, window, _cx| window.zoom_window())
                        .child("□"),
                )
                .child(
                    div()
                        .id("gallery-win-close")
                        .w(px(28.0))
                        .h(px(26.0))
                        .rounded(px(6.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_color(theme.text.secondary)
                        .hover(move |s| s.bg(close_hover).text_color(rgba_hex(0xffffff, 1.0)))
                        .on_click(|_ev, window, _cx| window.remove_window())
                        .child("×"),
                ),
        )
        .into_any_element()
}

pub fn render_sidebar(
    search_state: &Entity<InputState>,
    active_page: PageId,
    sidebar_scroll: &ScrollHandle,
    on_select_page: PageSelectHandler,
    on_clear_search: SimpleActionHandler,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = OrbitTheme::get(cx).clone();
    let query = search_state.read(cx).value().clone();
    let grouped = filter_catalog(query.as_ref());

    let hover_bg = if theme.is_dark {
        rgba_hex(0xffffff, 0.08)
    } else {
        rgba_hex(0x0f172a, 0.06)
    };
    let highlight = HoverHighlightGroup::use_keyed("gallery-sidebar-hover", window, cx)
        .color(hover_bg)
        .radius(theme.control_radius())
        .clear_on_leave(true);

    let mut inner_list = highlight.container(
        div()
            .id("gallery-sidebar-inner")
            .debug_selector(|| "gallery-sidebar-inner".to_string())
            .w_full()
            .flex()
            .flex_col()
            .gap(theme.spacing.lg),
    );

    if grouped.is_empty() {
        inner_list = inner_list.child(
            div()
                .w_full()
                .px(theme.spacing.sm)
                .py(theme.spacing.lg)
                .flex()
                .flex_col()
                .items_start()
                .gap(theme.spacing.sm)
                .child(
                    apply_text_step(
                        div()
                            .font(theme.typography.ui_font(FontWeight::MEDIUM))
                            .text_color(theme.text.secondary),
                        theme.typography.size_xs,
                    )
                    .child(format!("No matches for \"{query}\"")),
                )
                .child(
                    div()
                        .debug_selector(|| "clear-sidebar-filter".to_string())
                        .child(
                            Button::new("clear-sidebar-filter-btn", "Clear Filter")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_click(move |_event, window, cx| {
                                    on_clear_search(window, cx);
                                }),
                        ),
                ),
        );
    } else {
        for (group, entries) in grouped {
            let mut section = div().w_full().flex().flex_col().gap(px(2.0)).child(
                apply_text_step(
                    div()
                        .px(theme.spacing.sm)
                        .pb(theme.spacing.xs)
                        .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                        .text_color(theme.text.muted),
                    theme.typography.size_3xs,
                )
                .child(group.label()),
            );

            for entry in entries {
                let is_active = entry.id == active_page;
                let page_id = entry.id;
                let slug = entry.id.slug();
                let debug_id = format!("gallery-nav-{slug}");
                let on_select = Rc::clone(&on_select_page);

                let mut item = div()
                    .id(format!("nav-item-{slug}"))
                    .debug_selector(move || debug_id.clone())
                    .w_full()
                    .px(theme.spacing.sm)
                    .py(px(6.0))
                    .rounded(theme.control_radius())
                    .border_l_2()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .on_click(move |_event, window, cx| {
                        on_select(page_id, window, cx);
                    });

                if is_active {
                    item = item
                        .bg(theme.accent.soft)
                        .border_color(theme.accent.accent)
                        .child(
                            apply_text_step(
                                div()
                                    .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                                    .text_color(theme.text.primary),
                                theme.typography.size_xs,
                            )
                            .child(entry.title),
                        );
                } else {
                    item = item
                        .border_color(gpui::rgba(0))
                        .child(
                            apply_text_step(
                                div()
                                    .font(theme.typography.ui_font(FontWeight::NORMAL))
                                    .text_color(theme.text.secondary),
                                theme.typography.size_xs,
                            )
                            .child(entry.title),
                        );
                }

                section = section.child(highlight.track_item(entry.id as u64, item));
            }

            inner_list = inner_list.child(section);
        }
    }

    let list = div()
        .id("gallery-sidebar-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(sidebar_scroll)
        .px(theme.spacing.sm)
        .py(theme.spacing.md)
        .child(inner_list);

    let sidebar_bg = if theme.is_dark {
        rgba_hex(0xffffff, 0.035)
    } else {
        rgba_hex(0xffffff, 0.34)
    };

    div()
        .w(px(236.0))
        .h_full()
        .flex_shrink_0()
        .bg(sidebar_bg)
        .border_r_1()
        .border_color(theme.glass.border_rim)
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .p(theme.spacing.sm)
                .border_b_1()
                .border_color(theme.glass.border_rim)
                .flex_shrink_0()
                .child(
                    SearchInput::new("gallery-sidebar-search", search_state)
                        .size(InputSize::Sm)
                        .shortcut_hint("/"),
                ),
        )
        .child(list)
        .into_any_element()
}

pub fn render_toc_rail(
    toc_items: &'static [TocItem],
    active_toc_id: &'static str,
    on_jump: TocJumpHandler,
    theme: &OrbitTheme,
) -> AnyElement {
    let mut links = div().flex().flex_col().gap(px(2.0));

    for item in toc_items {
        let is_active = item.id == active_toc_id;
        let item_id = item.id;
        let child_index = item.child_index;
        let debug_id = format!("gallery-toc-{item_id}");
        let on_jump_cb = Rc::clone(&on_jump);
        let pad_left = if item.indent {
            theme.spacing.lg
        } else {
            theme.spacing.sm
        };
        let hover_bg = if theme.is_dark {
            rgba_hex(0xffffff, 0.07)
        } else {
            rgba_hex(0x0f172a, 0.05)
        };

        let mut link = div()
            .id(format!("toc-link-{item_id}"))
            .debug_selector(move || debug_id.clone())
            .w_full()
            .pl(pad_left)
            .pr(theme.spacing.sm)
            .py(px(4.0))
            .border_l_2()
            .cursor_pointer()
            .on_click(move |_event, window, cx| {
                on_jump_cb(item_id, child_index, window, cx);
            });

        if is_active {
            link = link
                .border_color(theme.accent.accent)
                .text_color(theme.text.primary)
                .child(
                    apply_text_step(
                        div().font(theme.typography.ui_font(FontWeight::SEMIBOLD)),
                        theme.typography.size_xs,
                    )
                    .child(item.label),
                );
        } else {
            link = link
                .border_color(theme.border.subtle)
                .text_color(theme.text.muted)
                .hover(move |s| s.bg(hover_bg))
                .child(
                    apply_text_step(
                        div().font(theme.typography.ui_font(FontWeight::NORMAL)),
                        theme.typography.size_xs,
                    )
                    .child(item.label),
                );
        }

        links = links.child(link);
    }

    div()
        .w(px(196.0))
        .h_full()
        .flex_shrink_0()
        .px(theme.spacing.md)
        .py(theme.spacing.xl)
        .border_l_1()
        .border_color(theme.glass.border_rim)
        .flex()
        .flex_col()
        .gap(theme.spacing.sm)
        .child(
            apply_text_step(
                div()
                    .pl(theme.spacing.sm)
                    .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                    .text_color(theme.text.muted),
                theme.typography.size_3xs,
            )
            .child("ON THIS PAGE"),
        )
        .child(links)
        .into_any_element()
}

pub fn render_page_header(
    entry: &'static CatalogEntry,
    active_tab: PageTab,
    on_select_tab: TabChangeHandler,
    theme: &OrbitTheme,
) -> AnyElement {
    let mut header = div()
        .w_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(theme.spacing.sm)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.xs)
                .child(
                    apply_text_step(
                        div()
                            .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                            .text_color(theme.text.muted),
                        theme.typography.size_3xs,
                    )
                    .child(entry.group.label()),
                )
                .child(
                    apply_text_step(
                        div()
                            .font(theme.typography.ui_font(FontWeight::NORMAL))
                            .text_color(theme.text.muted),
                        theme.typography.size_3xs,
                    )
                    .child("▸"),
                )
                .child(
                    apply_text_step(
                        div()
                            .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                            .text_color(theme.accent.accent),
                        theme.typography.size_3xs,
                    )
                    .child(entry.category_label),
                ),
        )
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.ui_font(FontWeight::BOLD))
                    .text_color(theme.text.primary),
                theme.typography.size_xl,
            )
            .child(entry.title),
        )
        .child(
            apply_text_step(
                div()
                    .font(theme.typography.ui_font(FontWeight::NORMAL))
                    .text_color(theme.text.secondary),
                theme.typography.size_sm,
            )
            .child(entry.description),
        );

    if entry.supports_api_tab {
        let on_tab = Rc::clone(&on_select_tab);
        header = header.child(
            div().pt(theme.spacing.sm).child(
                Tabs::new("gallery-page-tabs")
                    .variant(TabVariant::Underline)
                    .items(vec![
                        TabItem::new(PageTab::Examples.id_str(), "Examples"),
                        TabItem::new(PageTab::Api.id_str(), "API"),
                    ])
                    .active_id(active_tab.id_str())
                    .on_select(move |id: &SharedString, window, cx| {
                        on_tab(PageTab::from_id_str(id.as_ref()), window, cx);
                    }),
            ),
        );
    }

    header.into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Modifiers, Render, TestAppContext};
    use orbit_ui::create_input_state;

    use super::*;

    #[gpui::test]
    fn test_sidebar_filters_entries_and_shows_empty_state_with_clear(cx: &mut TestAppContext) {
        struct SidebarHarness {
            search_state: Entity<InputState>,
            active_page: PageId,
            sidebar_scroll: ScrollHandle,
        }

        impl Render for SidebarHarness {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let entity_for_select = cx.entity().clone();
                let on_select: PageSelectHandler = Rc::new(move |page, _window, cx| {
                    entity_for_select.update(cx, |this, cx| {
                        this.active_page = page;
                        cx.notify();
                    });
                });

                let search_for_clear = self.search_state.clone();
                let entity_for_clear = cx.entity().clone();
                let on_clear: SimpleActionHandler = Rc::new(move |window, cx| {
                    orbit_ui::clear_input(&search_for_clear, window, cx);
                    cx.notify(entity_for_clear.entity_id());
                });

                div().size_full().flex().flex_row().child(render_sidebar(
                    &self.search_state,
                    self.active_page,
                    &self.sidebar_scroll,
                    on_select,
                    on_clear,
                    window,
                    cx,
                ))
            }
        }

        cx.update(orbit_ui::init);
        let (view, cx) = cx.add_window_view(|window, cx| {
            let search_state = create_input_state("Filter...", window, cx);
            cx.observe(&search_state, |_: &mut SidebarHarness, _, cx| cx.notify())
                .detach();
            SidebarHarness {
                search_state,
                active_page: PageId::Overview,
                sidebar_scroll: ScrollHandle::new(),
            }
        });

        let Some(btn_bounds) = cx.debug_bounds("gallery-nav-button") else {
            panic!("missing bounds for Button nav item");
        };
        cx.simulate_click(btn_bounds.center(), Modifiers::default());
        assert_eq!(
            view.read_with(cx, |this, _| this.active_page),
            PageId::Button
        );

        let search_state = view.read_with(cx, |this, _| this.search_state.clone());
        cx.update(|window, cx| {
            search_state.update(cx, |s, cx| s.set_value("tooltip", window, cx));
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("gallery-nav-tooltip").is_some());
        assert!(cx.debug_bounds("gallery-nav-button").is_none());

        cx.update(|window, cx| {
            search_state.update(cx, |s, cx| s.set_value("nope", window, cx));
        });
        cx.run_until_parked();
        let Some(clear_bounds) = cx.debug_bounds("clear-sidebar-filter") else {
            panic!("expected clear-sidebar-filter button on empty search");
        };
        cx.simulate_click(clear_bounds.center(), Modifiers::default());
        assert_eq!(
            search_state.read_with(cx, |s, _| s.value().clone()),
            SharedString::from("")
        );
        assert!(cx.debug_bounds("gallery-nav-button").is_some());
    }
}
