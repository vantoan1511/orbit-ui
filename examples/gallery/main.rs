mod appearance;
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
    App, Bounds, ClipboardItem, Context, Entity, FocusHandle, KeyDownEvent, ObjectFit, Point,
    ScrollHandle, SharedString, Subscription, TitlebarOptions, Window, WindowBackgroundAppearance,
    WindowBounds, WindowOptions, div, img, linear_color_stop, linear_gradient, prelude::*, px,
    size,
};
use orbit_ui::{
    AlertDialog, Button, ButtonVariant, Dialog, DialogFooter, GlassBackgroundMode, InputState,
    MotionClock, OrbitTheme, OverlayLayer, OverlayRoot, OverlayState, OverlayWindowExt,
    SettingsField, SettingsGroup, SettingsItem, SettingsLayout, SettingsPage, Sheet, SheetSide,
    SpringConfig, SpringValue, ThemeMode, WallpaperBackdrop, clear_input, create_input_state,
    focus_input, input_focus_handle, load_system_wallpaper_backdrop, resolve_glass_window_tint,
    rgb_hex, wallpaper_viewport_rect_for_window,
};

use crate::appearance::{
    AppearanceAction, AppearanceCallbacks, AppearanceSettings, SettingsMutator,
    render_appearance_panel,
};
use crate::catalog::{PageId, PageTab, catalog_entry, page_toc};
use crate::chrome::{
    PageSelectHandler, SimpleActionHandler, TabChangeHandler, TocJumpHandler, render_page_header,
    render_sidebar, render_toc_rail, render_top_bar,
};
use crate::pages::{
    BoolValueHandler, DemoStates, FloatValueHandler, MotionConfigHandler, PageCallbacks,
    PageContext, StateActionHandler, TabIdHandler, render_page_sections,
};
use crate::snippets::{SnippetCopyHandler, SnippetToggleHandler};

const COPY_FEEDBACK_DURATION: Duration = Duration::from_millis(1500);

pub struct GalleryView {
    root_focus_handle: FocusHandle,
    overlay_state: Entity<OverlayState>,
    _overlay_obs: Subscription,
    clock: MotionClock,
    settings: AppearanceSettings,
    applied_background: Option<GlassBackgroundMode>,
    wallpaper_backdrop: Option<WallpaperBackdrop>,
    show_appearance: bool,
    typeface_menu_open: bool,
    appearance_scroll: ScrollHandle,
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
    motion_lab_spring: SpringValue,
    segmented_spring: SpringValue,
    switch_spring: SpringValue,
}

impl GalleryView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root_focus_handle = cx.focus_handle();
        root_focus_handle.focus(window, cx);

        let overlay_state = OverlayState::attach(window, cx);
        let _overlay_obs = cx.observe(&overlay_state, |_, _, cx| cx.notify());

        let sidebar_search_state = create_input_state("Filter...", window, cx);
        cx.observe(&sidebar_search_state, |_, _, cx| cx.notify())
            .detach();
        cx.observe_window_bounds(window, |_, _, cx| cx.notify())
            .detach();

        let demos = DemoStates::new(window, cx);
        for input in demos.all_inputs() {
            cx.observe(input, |_, _, cx| cx.notify()).detach();
        }

        let wallpaper_backdrop = load_system_wallpaper_backdrop(cx);
        let mut settings = AppearanceSettings::default();
        if let Some(existing) = OrbitTheme::try_get(cx) {
            settings.motion = existing.motion;
        }
        let spring_cfg = settings.motion.resolve_spring();

        let initial_toc = page_toc(PageId::Overview, PageTab::Examples)
            .first()
            .map_or("foundations", |item| item.id);

        let mut view = Self {
            root_focus_handle,
            overlay_state,
            _overlay_obs,
            clock: MotionClock::new(),
            settings,
            applied_background: None,
            wallpaper_backdrop,
            show_appearance: false,
            typeface_menu_open: false,
            appearance_scroll: ScrollHandle::new(),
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
            motion_lab_spring: SpringValue::new(0.35, spring_cfg),
            segmented_spring: SpringValue::new(1.0, spring_cfg),
            switch_spring: SpringValue::new(1.0, SpringConfig::SNAPPY),
        };
        view.sync_theme_and_window(window, cx);
        view
    }

    fn wallpaper_accent(&self) -> Option<u32> {
        self.wallpaper_backdrop
            .as_ref()
            .map(|wp| wp.dominant_accent_hex)
    }

    fn sync_theme_and_window(&mut self, window: &mut Window, cx: &mut App) {
        let theme = OrbitTheme::get(cx)
            .with_mode(self.settings.theme_mode, window.appearance())
            .with_glass_config(self.settings.glass)
            .with_motion_config(self.settings.motion)
            .with_accent_hex(self.settings.effective_accent_hex(self.wallpaper_accent()))
            .with_ui_font_family(self.settings.typeface.font_family());

        orbit_ui::set_theme(theme, cx);

        let effective_bg = self.settings.effective_background();
        if self.applied_background != Some(effective_bg) {
            if effective_bg == GlassBackgroundMode::Wallpaper && self.wallpaper_backdrop.is_some() {
                GlassBackgroundMode::Solid.apply_to_window(window);
            } else {
                effective_bg.apply_to_window(window);
            }
            self.applied_background = Some(effective_bg);
        }
    }

    fn sync_spring_configs(&mut self) {
        let cfg = self.settings.motion.resolve_spring();
        self.motion_lab_spring.set_config(cfg);
        self.segmented_spring.set_config(cfg);
    }

    fn tick_springs(&mut self, window: &Window, cx: &App) {
        let mut springs = [
            &mut self.motion_lab_spring,
            &mut self.segmented_spring,
            &mut self.switch_spring,
        ];
        self.clock
            .tick_with_preference(&mut springs, self.settings.motion.animations, window, cx);
        self.demos.motion_lab_value = self.motion_lab_spring.value();
        self.demos.motion_lab_velocity = self.motion_lab_spring.velocity();
        self.demos.segmented_spring_value = self.segmented_spring.value();
        self.demos.switch_spring_value = self.switch_spring.value();
    }

    pub fn select_page(&mut self, page: PageId, cx: &mut Context<Self>) {
        self.show_appearance = false;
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

    pub fn toggle_appearance(&mut self, cx: &mut Context<Self>) {
        self.show_appearance = !self.show_appearance;
        self.typeface_menu_open = false;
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

    fn toggle_polarity(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings.theme_mode = if OrbitTheme::get(cx).is_dark {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        self.sync_theme_and_window(window, cx);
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

        if keystroke.key == "escape" {
            if input_focus_handle(&self.sidebar_search_state, cx).is_focused(window) {
                if self.sidebar_search_state.read(cx).value().is_empty() {
                    self.root_focus_handle.focus(window, cx);
                } else {
                    clear_input(&self.sidebar_search_state, window, cx);
                }
                cx.notify();
                return;
            }
            if self.show_appearance {
                self.show_appearance = false;
                cx.notify();
                return;
            }
        }

        if self.is_any_input_focused(window, cx) {
            return;
        }

        match keystroke.key.as_str() {
            "/" => {
                focus_input(&self.sidebar_search_state, window, cx);
                cx.notify();
            }
            "t" => self.toggle_polarity(window, cx),
            "," => self.toggle_appearance(cx),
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
            let e = entity.clone();
            move |id, _window, cx| {
                e.update(cx, |this, cx| {
                    this.demos.tabs_segmented = id;
                    cx.notify();
                });
            }
        });
        let on_motion_target: FloatValueHandler = Rc::new({
            let e = entity.clone();
            move |target, _window, cx| {
                e.update(cx, |this, cx| {
                    this.demos.motion_lab_target = target;
                    this.motion_lab_spring.set_target(target);
                    cx.notify();
                });
            }
        });
        let on_motion_impulse: StateActionHandler = Rc::new({
            let e = entity.clone();
            move |_window, cx| {
                e.update(cx, |this, cx| {
                    this.motion_lab_spring.impulse(6.0);
                    cx.notify();
                });
            }
        });
        let on_segmented_control: TabIdHandler = Rc::new({
            let e = entity.clone();
            move |id, _window, cx| {
                e.update(cx, |this, cx| {
                    let target = match id.as_ref() {
                        "live" => 0.0,
                        "wallpaper" => 1.0,
                        _ => 2.0,
                    };
                    this.demos.segmented_choice = id;
                    this.segmented_spring.set_target(target);
                    cx.notify();
                });
            }
        });
        let on_slider_knob: FloatValueHandler = Rc::new({
            let e = entity.clone();
            move |v, _window, cx| {
                e.update(cx, |this, cx| {
                    this.demos.slider_knob = v;
                    cx.notify();
                });
            }
        });
        let on_slider_capsule: FloatValueHandler = Rc::new({
            let e = entity.clone();
            move |v, _window, cx| {
                e.update(cx, |this, cx| {
                    this.demos.slider_capsule = v;
                    cx.notify();
                });
            }
        });
        let on_switch_toggle: BoolValueHandler = Rc::new({
            let e = entity.clone();
            move |next, _window, cx| {
                e.update(cx, |this, cx| {
                    this.demos.switch_enabled = next;
                    this.switch_spring.set_target(if next { 1.0 } else { 0.0 });
                    cx.notify();
                });
            }
        });
        let on_checkbox_toggle: BoolValueHandler = Rc::new({
            let e = entity;
            move |next, _window, cx| {
                e.update(cx, |this, cx| {
                    this.demos.checkbox_checked = next;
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
            on_motion_target,
            on_motion_impulse,
            on_segmented_control,
            on_slider_knob,
            on_slider_capsule,
            on_switch_toggle,
            on_checkbox_toggle,
            on_open_dialog: Rc::new(|window, cx| {
                window.open_dialog(cx, |dialog: Dialog, _window, _cx| {
                    dialog
                        .centered()
                        .width(px(460.0))
                        .title("Frosted Glass Dialog")
                        .child("Elevated glass surfaces stay crisp over dense content across 0%–100% tint in Dark and Light modes.")
                        .footer(
                            DialogFooter::new().child(
                                Button::new("gallery-dialog-done", "Done")
                                    .variant(ButtonVariant::Primary)
                                    .on_click(|_, window, cx| window.close_dialog(cx)),
                            ),
                        )
                });
            }),
            on_open_alert_dialog: Rc::new(|window, cx| {
                window.open_alert_dialog(cx, |alert: AlertDialog, _window, _cx| {
                    alert
                        .title("Confirm Cluster Drain")
                        .child("Draining node-02 will reschedule 14 workloads across healthy nodes.")
                        .footer(
                            DialogFooter::new()
                                .child(
                                    Button::new("gallery-alert-cancel", "Cancel")
                                        .variant(ButtonVariant::Secondary)
                                        .on_click(|_, window, cx| window.close_dialog(cx)),
                                )
                                .child(
                                    Button::new("gallery-alert-confirm", "Drain Node")
                                        .variant(ButtonVariant::Danger)
                                        .on_click(|_, window, cx| window.close_dialog(cx)),
                                ),
                        )
                });
            }),
            on_open_settings_modal: {
                let e = cx.entity().clone();
                Rc::new(move |window, cx| {
                    let e = e.clone();
                    window.open_dialog(cx, move |dialog: Dialog, _window, _cx| {
                        let get_e = e.clone();
                        let set_e = e.clone();
                        let general = SettingsPage::new("General")
                            .default_open(true)
                            .resettable(true)
                            .group(
                                SettingsGroup::new().title("Updates").item(
                                    SettingsItem::new(
                                        "Enable Auto Updates",
                                        SettingsField::switch(
                                            move |cx| get_e.read(cx).demos.modal_auto_updates,
                                            move |val, cx| {
                                                set_e.update(cx, |this, cx| {
                                                    this.demos.modal_auto_updates = val;
                                                    cx.notify();
                                                });
                                            },
                                        )
                                        .default_value(false),
                                    )
                                    .description("Pre-modified so Reset aligns beside Dialog's × close button"),
                                ),
                            );

                        dialog
                            .centered()
                            .width(px(820.0))
                            .p_0()
                            .gap_0()
                            .child(
                                div().w_full().h(px(520.0)).child(
                                    SettingsLayout::new("gallery-modal-settings")
                                        .in_closable_dialog(true)
                                        .pages([general]),
                                ),
                            )
                    });
                })
            },
            on_open_sheet_right: Rc::new(|window, cx| {
                window.open_sheet(cx, |sheet: Sheet, _window, _cx| {
                    sheet
                        .side(SheetSide::Right)
                        .size(px(420.0))
                        .title("Cluster Inspector (Right)")
                        .child("Edge-flush right drawer animated by OrbitTheme.motion springs. Press Escape or click outside to animate out.")
                });
            }),
            on_open_sheet_left: Rc::new(|window, cx| {
                window.open_sheet(cx, |sheet: Sheet, _window, _cx| {
                    sheet
                        .side(SheetSide::Left)
                        .size(px(380.0))
                        .title("Navigation Drawer (Left)")
                        .child("Edge-flush left drawer animated by OrbitTheme.motion springs. Re-open mid-exit to test smooth velocity reversal.")
                });
            }),
            on_motion_config_change: {
                let e = cx.entity().clone();
                let handler: MotionConfigHandler = Rc::new(move |motion, window, cx| {
                    e.update(cx, |this, cx| {
                        this.settings.motion = motion;
                        this.sync_spring_configs();
                        this.sync_theme_and_window(window, cx);
                        cx.notify();
                    });
                });
                handler
            },
        }
    }

    fn build_appearance_callbacks(&self, cx: &mut Context<Self>) -> AppearanceCallbacks {
        let entity = cx.entity().clone();
        let mutate: SettingsMutator = Rc::new({
            let e = entity.clone();
            move |next, window, cx| {
                let updated = *next;
                e.update(cx, |this, cx| {
                    let typeface_changed = this.settings.typeface != updated.typeface;
                    this.settings = updated;
                    if typeface_changed {
                        this.typeface_menu_open = false;
                    }
                    this.sync_spring_configs();
                    this.sync_theme_and_window(window, cx);
                    cx.notify();
                });
            }
        });
        let toggle_typeface_menu: AppearanceAction = Rc::new({
            let e = entity.clone();
            move |_window, cx| {
                e.update(cx, |this, cx| {
                    this.typeface_menu_open = !this.typeface_menu_open;
                    cx.notify();
                });
            }
        });
        let close: AppearanceAction = Rc::new({
            let e = entity.clone();
            move |_window, cx| {
                e.update(cx, |this, cx| {
                    this.show_appearance = false;
                    cx.notify();
                });
            }
        });
        let reset: AppearanceAction = Rc::new(move |window, cx| {
            entity.update(cx, |this, cx| {
                this.settings = AppearanceSettings::default();
                this.typeface_menu_open = false;
                this.sync_spring_configs();
                this.sync_theme_and_window(window, cx);
                cx.notify();
            });
        });

        AppearanceCallbacks {
            mutate,
            toggle_typeface_menu,
            close,
            reset,
        }
    }
}

impl Render for GalleryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tick_springs(window, cx);

        let theme = OrbitTheme::get(cx).clone();
        let effective_bg = self.settings.effective_background();
        let window_tint = resolve_glass_window_tint(&theme, effective_bg);

        let entity = cx.entity().clone();
        let on_toggle_theme: SimpleActionHandler = {
            let e = entity.clone();
            Rc::new(move |window, cx| {
                e.update(cx, |this, cx| this.toggle_polarity(window, cx));
            })
        };
        let on_toggle_appearance: SimpleActionHandler = {
            let e = entity.clone();
            Rc::new(move |_window, cx| {
                e.update(cx, |this, cx| this.toggle_appearance(cx));
            })
        };
        let on_clear_search: SimpleActionHandler = {
            let search = self.sidebar_search_state.clone();
            let e = entity.clone();
            Rc::new(move |window, cx| {
                clear_input(&search, window, cx);
                cx.notify(e.entity_id());
            })
        };

        let callbacks = self.build_callbacks(cx);

        let main_body = if self.show_appearance {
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
                    window,
                    cx,
                ))
                .child(render_appearance_panel(
                    self.settings,
                    self.wallpaper_accent(),
                    self.typeface_menu_open,
                    &self.appearance_scroll,
                    self.build_appearance_callbacks(cx),
                    &theme,
                ))
        } else {
            let entry = catalog_entry(self.active_page);
            let toc_items = page_toc(self.active_page, self.active_tab);
            let on_select_tab: TabChangeHandler = {
                let e = entity.clone();
                Rc::new(move |tab, _window, cx| {
                    e.update(cx, |this, cx| this.select_tab(tab, cx));
                })
            };
            let on_jump_toc: TocJumpHandler =
                Rc::new(move |toc_id, child_index, _window, cx| {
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
                    window,
                    cx,
                ))
                .child(content_scroll_view)
                .child(render_toc_rail(
                    toc_items,
                    self.active_toc_id,
                    on_jump_toc,
                    &theme,
                ))
        };

        let mut root = div()
            .id("orbit-ui-gallery-root")
            .track_focus(&self.root_focus_handle)
            .relative()
            .size_full()
            .overflow_hidden()
            .text_color(theme.text.primary)
            .on_key_down(cx.listener(Self::handle_key_down));

        if effective_bg == GlassBackgroundMode::Solid {
            let (top, bottom) = if theme.is_dark {
                (rgb_hex(0x0b0d0f), rgb_hex(0x11151d))
            } else {
                (rgb_hex(0xf4f7fb), rgb_hex(0xe8eef7))
            };
            root = root.bg(linear_gradient(
                155.0,
                linear_color_stop(top, 0.0),
                linear_color_stop(bottom, 1.0),
            ));
        } else if effective_bg == GlassBackgroundMode::Wallpaper
            && let Some(backdrop) = &self.wallpaper_backdrop
        {
            let image_el = if let Some(rect) = wallpaper_viewport_rect_for_window(window, cx) {
                img(Arc::clone(&backdrop.image))
                    .object_fit(ObjectFit::Cover)
                    .absolute()
                    .left(rect.left)
                    .top(rect.top)
                    .w(rect.width)
                    .h(rect.height)
            } else {
                img(Arc::clone(&backdrop.image))
                    .object_fit(ObjectFit::Cover)
                    .size_full()
            };
            root = root.child(div().absolute().inset_0().overflow_hidden().child(image_el));
        }

        if window_tint.a > 0.001 && effective_bg != GlassBackgroundMode::Solid {
            root = root.child(div().absolute().inset_0().bg(window_tint));
        }

        root.child(
            div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .child(render_top_bar(
                    &theme,
                    effective_bg,
                    self.show_appearance,
                    on_toggle_theme,
                    on_toggle_appearance,
                ))
                .child(main_body),
        )
        .child(OverlayLayer::new(self.overlay_state.clone()))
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

        let bounds = Bounds::centered(None, size(px(1320.0), px(840.0)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_background: WindowBackgroundAppearance::Opaque,
            titlebar: Some(TitlebarOptions {
                title: Some(SharedString::from("Orbit UI — Showcase Gallery")),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            ..Default::default()
        };

        if let Err(err) = cx.open_window(options, |window, cx| {
            let content = cx.new(|cx| GalleryView::new(window, cx));
            cx.new(|cx| OverlayRoot::new(content, window, cx))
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
    fn test_gallery_appearance_toggle_preset_and_reset_flow(cx: &mut TestAppContext) {
        cx.update(orbit_ui::init);
        let (view, cx) = cx.add_window_view(GalleryView::new);

        let Some(app_btn) = cx.debug_bounds("gallery-appearance-toggle") else {
            panic!("missing Appearance toggle button");
        };
        cx.simulate_click(app_btn.center(), Modifiers::default());
        cx.run_until_parked();
        assert!(view.read_with(cx, |this, _| this.show_appearance));

        // Switch preset to Flat Solid via configurable glass settings.
        let Some(flat_seg) = cx.debug_bounds("gallery-seg-preset-flat") else {
            panic!("missing Flat Solid preset segment");
        };
        cx.simulate_click(flat_seg.center(), Modifiers::default());
        cx.run_until_parked();
        assert_eq!(
            view.read_with(cx, |this, _| this.settings.background),
            GlassBackgroundMode::Solid
        );
        assert_eq!(cx.read(|cx| OrbitTheme::get(cx).glass_config.shadows), 0.0);

        // Close Appearance panel returns to component catalog.
        let Some(close_btn) = cx.debug_bounds("gallery-appearance-close") else {
            panic!("missing Appearance close button");
        };
        cx.simulate_click(close_btn.center(), Modifiers::default());
        cx.run_until_parked();
        assert!(!view.read_with(cx, |this, _| this.show_appearance));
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
                        "glass-builders" => "gallery-toc-glass-builders",
                        "motion-types" => "gallery-toc-motion-types",
                        "overlays-builders" => "gallery-toc-overlays-builders",
                        "button-builders" => "gallery-toc-button-builders",
                        "input-builders" => "gallery-toc-input-builders",
                        "search-builders" => "gallery-toc-search-builders",
                        "badge-builders" => "gallery-toc-badge-builders",
                        "status-dot-builders" => "gallery-toc-status-dot-builders",
                        "tabs-builders" => "gallery-toc-tabs-builders",
                        "tooltip-builders" => "gallery-toc-tooltip-builders",
                        "segmented-builders" => "gallery-toc-segmented-builders",
                        "setting-row-builders" => "gallery-toc-setting-row-builders",
                        "slider-builders" => "gallery-toc-slider-builders",
                        "switch-builders" => "gallery-toc-switch-builders",
                        "primitive-builders" => "gallery-toc-primitive-builders",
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

    #[gpui::test]
    fn test_gallery_overlays_page_opens_closable_settings_modal_with_aligned_header(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            orbit_ui::init(cx);
            let mut theme = OrbitTheme::dark();
            theme.motion.animations = orbit_ui::MotionPreference::Off;
            orbit_ui::set_theme(theme, cx);
        });
        let (_view, cx) = cx.add_window_view(GalleryView::new);

        let Some(overlays_nav) = cx.debug_bounds("gallery-nav-overlays") else {
            panic!("missing Overlays & Settings sidebar item");
        };
        cx.simulate_click(overlays_nav.center(), Modifiers::default());
        cx.run_until_parked();

        let Some(open_btn) = cx.debug_bounds("gallery-open-settings-modal") else {
            panic!("missing Open Settings Modal trigger button");
        };
        cx.simulate_click(open_btn.center(), Modifiers::default());
        cx.run_until_parked();

        let Some(reset) = cx.debug_bounds("reset") else {
            panic!("expected Reset button in gallery settings modal");
        };
        let Some(close) = cx.debug_bounds("orbit-dialog-close-1") else {
            panic!("expected close button in gallery settings modal");
        };
        assert!((f32::from(reset.center().y) - f32::from(close.center().y)).abs() <= 2.0);
        assert!(f32::from(reset.right()) <= f32::from(close.left()) - 8.0);

        cx.simulate_click(close.center(), Modifiers::default());
        cx.run_until_parked();
        assert!(cx.debug_bounds("orbit-dialog-close-1").is_none());
    }

    #[gpui::test]
    fn test_gallery_overlays_page_motion_controls_sync_theme_and_open_sheet(
        cx: &mut TestAppContext,
    ) {
        cx.update(orbit_ui::init);
        let (_view, cx) = cx.add_window_view(GalleryView::new);

        let Some(overlays_nav) = cx.debug_bounds("gallery-nav-overlays") else {
            panic!("missing Overlays & Settings sidebar item");
        };
        cx.simulate_click(overlays_nav.center(), Modifiers::default());
        cx.run_until_parked();

        let Some(snappy_btn) = cx.debug_bounds("gallery-overlays-motion-speed-snappy") else {
            panic!("missing Snappy motion speed segment");
        };
        cx.simulate_click(snappy_btn.center(), Modifiers::default());
        cx.run_until_parked();
        assert_eq!(
            cx.read(|cx| OrbitTheme::get(cx).motion.speed),
            orbit_ui::MotionSpeed::Snappy
        );

        let Some(calm_btn) = cx.debug_bounds("gallery-overlays-motion-char-calm") else {
            panic!("missing Calm spring character segment");
        };
        cx.simulate_click(calm_btn.center(), Modifiers::default());
        cx.run_until_parked();
        assert_eq!(
            cx.read(|cx| OrbitTheme::get(cx).motion.character),
            orbit_ui::SpringCharacter::Calm
        );

        let Some(off_btn) = cx.debug_bounds("gallery-overlays-motion-anim-off") else {
            panic!("missing Off animations preference segment");
        };
        cx.simulate_click(off_btn.center(), Modifiers::default());
        cx.run_until_parked();
        assert_eq!(
            cx.read(|cx| OrbitTheme::get(cx).motion.animations),
            orbit_ui::MotionPreference::Off
        );

        let Some(sheet_btn) = cx.debug_bounds("gallery-open-sheet-right") else {
            panic!("missing Open Sheet (Right) trigger button");
        };
        cx.simulate_click(sheet_btn.center(), Modifiers::default());
        cx.run_until_parked();
        assert!(
            cx.debug_bounds("orbit-sheet-panel-1").is_some(),
            "clicking Open Sheet (Right) should mount orbit-sheet-panel-1"
        );

        cx.update(|window, cx| {
            window.dismiss_active_overlay(cx);
            let _ = window.draw(cx);
        });
        assert!(
            cx.debug_bounds("orbit-sheet-panel-1").is_none(),
            "dismissing sheet with MotionPreference::Off should unmount immediately"
        );
    }

    #[gpui::test]
    fn test_gallery_motion_page_renders_hover_highlight_demo_and_toc_in_sync(
        cx: &mut TestAppContext,
    ) {
        cx.update(orbit_ui::init);
        let (_view, cx) = cx.add_window_view(GalleryView::new);

        assert!(
            cx.debug_bounds("gallery-sidebar-inner").is_some(),
            "gallery sidebar should be wrapped in HoverHighlightGroup container"
        );

        let Some(motion_nav) = cx.debug_bounds("gallery-nav-motion") else {
            panic!("missing Motion & Springs sidebar item");
        };
        cx.simulate_click(motion_nav.center(), Modifiers::default());
        cx.run_until_parked();

        assert!(
            cx.debug_bounds("gallery-motion-hover-list").is_some(),
            "Motion page should render custom HoverHighlightGroup scrollable list demo"
        );
        assert!(
            cx.debug_bounds("gallery-motion-command-list").is_some(),
            "Motion page should render live CommandList demo"
        );

        let examples_toc = page_toc(PageId::Motion, PageTab::Examples);
        assert!(
            examples_toc.iter().any(|item| item.id == "hover-highlight"),
            "TOC_MOTION_EXAMPLES must include hover-highlight section"
        );
        let api_toc = page_toc(PageId::Motion, PageTab::Api);
        assert!(
            api_toc.iter().any(|item| item.id == "hover-highlight-api"),
            "TOC_MOTION_API must include hover-highlight-api section"
        );
    }
}
