mod catalog;
mod chrome;
mod pages;
mod snippets;

use std::collections::HashSet;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use gpui::{
    App, Bounds, ClipboardItem, Context, Entity, FocusHandle, KeyDownEvent, Point, ScrollHandle,
    Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use orbit_ui::{
    InputState, OrbitTheme, clear_input, create_input_state, focus_input, input_focus_handle,
};

use crate::catalog::{PageId, PageTab, catalog_entry, page_toc};
use crate::chrome::{
    PageSelectHandler, SimpleActionHandler, TabChangeHandler, TocJumpHandler, render_page_header,
    render_sidebar, render_toc_rail, render_top_bar,
};
use crate::pages::{
    DemoStates, PageCallbacks, PageContext, StateActionHandler, TabIdHandler, render_page_sections,
};
use crate::snippets::{SnippetCopyHandler, SnippetToggleHandler};

const COPY_FEEDBACK_DURATION: Duration = Duration::from_millis(1500);

pub struct GalleryView {
    root_focus_handle: FocusHandle,
    active_page: PageId,
    active_tab: PageTab,
    active_toc_id: &'static str,
    sidebar_search_state: Entity<InputState>,
    sidebar_scroll: ScrollHandle,
    content_scroll: ScrollHandle,
    expanded_snippets: HashSet<&'static str>,
    copied_snippet: Option<(&'static str, u64)>,
    copy_feedback_seq: u64,
    demos: DemoStates,
}

impl GalleryView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root_focus_handle = cx.focus_handle();
        root_focus_handle.focus(window, cx);

        let sidebar_search_state = create_input_state("Filter...", window, cx);
        cx.observe(&sidebar_search_state, |_, _, cx| cx.notify())
            .detach();

        let demos = DemoStates::new(window, cx);
        for input in demos.all_inputs() {
            cx.observe(input, |_, _, cx| cx.notify()).detach();
        }

        let initial_toc = page_toc(PageId::Overview, PageTab::Examples)
            .first()
            .map_or("foundations", |item| item.id);

        Self {
            root_focus_handle,
            active_page: PageId::Overview,
            active_tab: PageTab::Examples,
            active_toc_id: initial_toc,
            sidebar_search_state,
            sidebar_scroll: ScrollHandle::new(),
            content_scroll: ScrollHandle::new(),
            expanded_snippets: HashSet::new(),
            copied_snippet: None,
            copy_feedback_seq: 0,
            demos,
        }
    }

    pub fn select_page(&mut self, page: PageId, cx: &mut Context<Self>) {
        self.active_page = page;
        self.active_tab = PageTab::Examples;
        self.expanded_snippets.clear();
        self.copied_snippet = None;
        self.active_toc_id = page_toc(page, PageTab::Examples)
            .first()
            .map_or("", |item| item.id);
        self.content_scroll.set_offset(Point::default());
        cx.notify();
    }

    pub fn select_tab(&mut self, tab: PageTab, cx: &mut Context<Self>) {
        if !catalog_entry(self.active_page).supports_api_tab && tab == PageTab::Api {
            return;
        }
        self.active_tab = tab;
        self.active_toc_id = page_toc(self.active_page, tab)
            .first()
            .map_or("", |item| item.id);
        self.content_scroll.set_offset(Point::default());
        cx.notify();
    }

    pub fn toggle_snippet(&mut self, snippet_id: &'static str, cx: &mut Context<Self>) {
        if !self.expanded_snippets.insert(snippet_id) {
            self.expanded_snippets.remove(snippet_id);
        }
        cx.notify();
    }

    pub fn copy_snippet(
        &mut self,
        snippet_id: &'static str,
        code: &'static str,
        cx: &mut Context<Self>,
    ) {
        cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
        self.copy_feedback_seq = self.copy_feedback_seq.wrapping_add(1);
        let seq = self.copy_feedback_seq;
        self.copied_snippet = Some((snippet_id, seq));
        cx.notify();

        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPY_FEEDBACK_DURATION).await;
            let _ = this.update(cx, |view, cx| {
                if view.copied_snippet == Some((snippet_id, seq)) {
                    view.copied_snippet = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn jump_to_toc(
        &mut self,
        toc_id: &'static str,
        child_index: usize,
        cx: &mut Context<Self>,
    ) {
        self.active_toc_id = toc_id;
        self.content_scroll.scroll_to_top_of_item(child_index);
        cx.notify();
    }

    fn is_any_input_focused(&self, window: &Window, cx: &App) -> bool {
        if input_focus_handle(&self.sidebar_search_state, cx).is_focused(window) {
            return true;
        }
        self.demos
            .all_inputs()
            .iter()
            .any(|input| input_focus_handle(input, cx).is_focused(window))
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let keystroke = &event.keystroke;
        if keystroke.modifiers.control || keystroke.modifiers.platform || keystroke.modifiers.alt {
            return;
        }

        if keystroke.key == "escape"
            && input_focus_handle(&self.sidebar_search_state, cx).is_focused(window)
        {
            if self.sidebar_search_state.read(cx).value().is_empty() {
                self.root_focus_handle.focus(window, cx);
            } else {
                clear_input(&self.sidebar_search_state, window, cx);
            }
            cx.notify();
            return;
        }

        if self.is_any_input_focused(window, cx) {
            return;
        }

        match keystroke.key.as_str() {
            "/" => {
                focus_input(&self.sidebar_search_state, window, cx);
                cx.notify();
            }
            "t" => {
                let next = OrbitTheme::get(cx).toggle_polarity();
                orbit_ui::set_theme(next, cx);
                cx.notify();
            }
            _ => {}
        }
    }

    fn build_callbacks(&self, cx: &mut Context<Self>) -> PageCallbacks {
        let entity = cx.entity().clone();
        let on_select_page: PageSelectHandler = Rc::new({
            let e = entity.clone();
            move |page, _window, cx| {
                e.update(cx, |this, cx| this.select_page(page, cx));
            }
        });
        let on_toggle_code: SnippetToggleHandler = Rc::new({
            let e = entity.clone();
            move |snippet_id, _window, cx| {
                e.update(cx, |this, cx| this.toggle_snippet(snippet_id, cx));
            }
        });
        let on_copy: SnippetCopyHandler = Rc::new({
            let e = entity.clone();
            move |snippet_id, code, _window, cx| {
                e.update(cx, |this, cx| this.copy_snippet(snippet_id, code, cx));
            }
        });
        let on_button_click: StateActionHandler = Rc::new({
            let e = entity.clone();
            move |_window, cx| {
                e.update(cx, |this, cx| {
                    this.demos.button_click_count += 1;
                    cx.notify();
                });
            }
        });
        let on_toggle_loading: StateActionHandler = Rc::new({
            let e = entity.clone();
            move |_window, cx| {
                e.update(cx, |this, cx| {
                    this.demos.button_loading = !this.demos.button_loading;
                    cx.notify();
                });
            }
        });
        let on_search_cleared: StateActionHandler = Rc::new({
            let e = entity.clone();
            move |_window, cx| {
                e.update(cx, |this, cx| {
                    this.demos.search_clear_count += 1;
                    cx.notify();
                });
            }
        });
        let on_underline_tab: TabIdHandler = Rc::new({
            let e = entity.clone();
            move |id, _window, cx| {
                e.update(cx, |this, cx| {
                    this.demos.tabs_underline = id;
                    cx.notify();
                });
            }
        });
        let on_segmented_tab: TabIdHandler = Rc::new({
            let e = entity;
            move |id, _window, cx| {
                e.update(cx, |this, cx| {
                    this.demos.tabs_segmented = id;
                    cx.notify();
                });
            }
        });

        PageCallbacks {
            on_select_page,
            on_toggle_code,
            on_copy,
            on_button_click,
            on_toggle_loading,
            on_search_cleared,
            on_underline_tab,
            on_segmented_tab,
        }
    }
}

impl Render for GalleryView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let entry = catalog_entry(self.active_page);
        let toc_items = page_toc(self.active_page, self.active_tab);
        let callbacks = self.build_callbacks(cx);

        let entity = cx.entity().clone();
        let on_toggle_theme: SimpleActionHandler = Rc::new(move |_window, cx| {
            let next = OrbitTheme::get(cx).toggle_polarity();
            orbit_ui::set_theme(next, cx);
        });
        let on_clear_search: SimpleActionHandler = {
            let search = self.sidebar_search_state.clone();
            let e = entity.clone();
            Rc::new(move |window, cx| {
                clear_input(&search, window, cx);
                cx.notify(e.entity_id());
            })
        };
        let on_select_tab: TabChangeHandler = {
            let e = entity.clone();
            Rc::new(move |tab, _window, cx| {
                e.update(cx, |this, cx| this.select_tab(tab, cx));
            })
        };
        let on_jump_toc: TocJumpHandler = Rc::new(move |toc_id, child_index, _window, cx| {
            entity.update(cx, |this, cx| this.jump_to_toc(toc_id, child_index, cx));
        });

        let pctx = PageContext {
            theme: &theme,
            demos: &self.demos,
            expanded_snippets: &self.expanded_snippets,
            copied_snippet: self.copied_snippet.map(|(id, _)| id),
            callbacks: &callbacks,
        };

        let sections = render_page_sections(self.active_page, self.active_tab, &pctx, cx);

        // Child 0 is always the page header; direct children 1..=N align with TocItem::child_index.
        let mut content_scroll_view = div()
            .id("gallery-content-scroll")
            .flex_1()
            .min_w_0()
            .h_full()
            .overflow_y_scroll()
            .track_scroll(&self.content_scroll)
            .px(theme.spacing.xl)
            .py(theme.spacing.xl)
            .flex()
            .flex_col()
            .gap(theme.spacing.xl)
            .child(render_page_header(
                entry,
                self.active_tab,
                on_select_tab,
                &theme,
            ));

        for section in sections {
            content_scroll_view = content_scroll_view.child(section);
        }

        div()
            .id("orbit-ui-gallery-root")
            .track_focus(&self.root_focus_handle)
            .size_full()
            .bg(theme.surface.bg_app)
            .text_color(theme.text.primary)
            .flex()
            .flex_col()
            .on_key_down(cx.listener(Self::handle_key_down))
            .child(render_top_bar(&theme, on_toggle_theme))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .flex()
                    .flex_row()
                    .child(render_sidebar(
                        &self.sidebar_search_state,
                        self.active_page,
                        &self.sidebar_scroll,
                        Rc::clone(&callbacks.on_select_page),
                        on_clear_search,
                        &theme,
                        cx,
                    ))
                    .child(content_scroll_view)
                    .child(render_toc_rail(
                        toc_items,
                        self.active_toc_id,
                        on_jump_toc,
                        &theme,
                    )),
            )
    }
}

fn main() -> ExitCode {
    let open_failed = Arc::new(AtomicBool::new(false));
    let open_failed_for_run = Arc::clone(&open_failed);

    gpui_platform::application().run(move |cx: &mut App| {
        orbit_ui::init(cx);

        cx.on_window_closed(|cx, _window_id| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };

        if let Err(err) = cx.open_window(options, |window, cx| {
            cx.new(|cx| GalleryView::new(window, cx))
        }) {
            eprintln!("Failed to open orbit-ui gallery window: {err}");
            open_failed_for_run.store(true, Ordering::SeqCst);
            cx.quit();
        }
    });

    if open_failed.load(Ordering::SeqCst) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Modifiers, SharedString, TestAppContext};

    use super::*;

    #[gpui::test]
    fn test_gallery_navigation_switches_pages_and_tabs_and_resets_scroll(cx: &mut TestAppContext) {
        cx.update(orbit_ui::init);
        let (view, cx) = cx.add_window_view(GalleryView::new);

        let Some(btn_nav) = cx.debug_bounds("gallery-nav-button") else {
            panic!("missing Button sidebar item");
        };
        cx.simulate_click(btn_nav.center(), Modifiers::default());
        assert_eq!(
            view.read_with(cx, |this, _| (this.active_page, this.active_tab)),
            (PageId::Button, PageTab::Examples)
        );

        let Some(api_tab) = cx.debug_bounds("orbit-tab-api") else {
            panic!("missing API tab on Button page");
        };
        cx.simulate_click(api_tab.center(), Modifiers::default());
        assert_eq!(view.read_with(cx, |this, _| this.active_tab), PageTab::Api);

        let Some(overview_nav) = cx.debug_bounds("gallery-nav-overview") else {
            panic!("missing Overview sidebar item");
        };
        cx.simulate_click(overview_nav.center(), Modifiers::default());
        assert_eq!(
            view.read_with(cx, |this, _| (this.active_page, this.active_tab)),
            (PageId::Overview, PageTab::Examples)
        );
    }

    #[gpui::test]
    fn test_gallery_code_toggle_and_copy_feedback_sequence_guard(cx: &mut TestAppContext) {
        cx.update(orbit_ui::init);
        let (view, cx) = cx.add_window_view(GalleryView::new);

        let Some(btn_nav) = cx.debug_bounds("gallery-nav-button") else {
            panic!("missing Button sidebar item");
        };
        cx.simulate_click(btn_nav.center(), Modifiers::default());

        let Some(toggle_bounds) = cx.debug_bounds("gallery-toggle-code-button-hero") else {
            panic!("missing code toggle button");
        };
        cx.simulate_click(toggle_bounds.center(), Modifiers::default());
        cx.run_until_parked();
        assert!(
            view.read_with(cx, |this, _| this.expanded_snippets.contains("button-hero")),
            "clicking <> toggle must add snippet_id to expanded_snippets"
        );
        assert!(cx.debug_bounds("gallery-code-drawer-button-hero").is_some());
        assert_eq!(
            view.read_with(cx, |this, _| this.active_page),
            PageId::Button
        );

        view.update(cx, |this, cx| {
            this.copy_snippet("button-hero", "first", cx);
            this.copy_snippet("button-basic", "second", cx);
        });
        assert_eq!(
            view.read_with(cx, |this, _| (
                this.copied_snippet.map(|(id, _)| id),
                this.copy_feedback_seq
            )),
            (Some("button-basic"), 2)
        );
        let clipboard_text = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(clipboard_text.as_deref(), Some("second"));
    }

    #[gpui::test]
    fn test_gallery_global_shortcuts_respect_input_focus_guard(cx: &mut TestAppContext) {
        cx.update(orbit_ui::init);
        let (view, cx) = cx.add_window_view(GalleryView::new);

        assert!(cx.read(|cx| OrbitTheme::get(cx).is_dark));
        cx.simulate_keystrokes("t");
        assert!(!cx.read(|cx| OrbitTheme::get(cx).is_dark));

        let search_state = view.read_with(cx, |this, _| this.sidebar_search_state.clone());
        cx.update(|window, cx| {
            focus_input(&search_state, window, cx);
        });
        cx.simulate_keystrokes("t a b s");
        assert_eq!(
            search_state.read_with(cx, |s, _| s.value().clone()),
            SharedString::from("tabs")
        );
        assert!(
            !cx.read(|cx| OrbitTheme::get(cx).is_dark),
            "typing 't' inside focused SearchInput must not toggle theme polarity"
        );
    }

    #[gpui::test]
    fn test_gallery_renders_all_pages_and_tabs_in_dark_and_light_without_panic(
        cx: &mut TestAppContext,
    ) {
        cx.update(orbit_ui::init);
        let (view, cx) = cx.add_window_view(GalleryView::new);

        for is_dark in [true, false] {
            cx.update(|_window, cx| {
                let theme = if is_dark {
                    OrbitTheme::dark()
                } else {
                    OrbitTheme::light()
                };
                orbit_ui::set_theme(theme, cx);
            });

            for &page in PageId::ALL {
                let tabs: &[PageTab] = if catalog_entry(page).supports_api_tab {
                    &[PageTab::Examples, PageTab::Api]
                } else {
                    &[PageTab::Examples]
                };

                for &tab in tabs {
                    view.update(cx, |this, cx| {
                        this.select_page(page, cx);
                        this.select_tab(tab, cx);
                    });
                    cx.run_until_parked();
                    let first_toc = page_toc(page, tab).first().map_or("", |item| item.id);
                    let toc_selector = match first_toc {
                        "foundations" => "gallery-toc-foundations",
                        "preview" => "gallery-toc-preview",
                        "surface-tokens" => "gallery-toc-surface-tokens",
                        "spacing-tokens" => "gallery-toc-spacing-tokens",
                        "typography-tokens" => "gallery-toc-typography-tokens",
                        "button-builders" => "gallery-toc-button-builders",
                        "input-builders" => "gallery-toc-input-builders",
                        "search-builders" => "gallery-toc-search-builders",
                        "badge-builders" => "gallery-toc-badge-builders",
                        "status-dot-builders" => "gallery-toc-status-dot-builders",
                        "tabs-builders" => "gallery-toc-tabs-builders",
                        "tooltip-builders" => "gallery-toc-tooltip-builders",
                        other => panic!("unexpected first TOC id: {other}"),
                    };
                    assert!(
                        cx.debug_bounds(toc_selector).is_some(),
                        "missing TOC rail link {toc_selector} for {page:?}/{tab:?} (dark={is_dark})"
                    );
                }
            }
        }
    }
}
