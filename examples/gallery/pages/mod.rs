pub mod components;
pub mod foundations;
pub mod glass_pages;
pub mod overlays_page;
pub mod overview;
pub mod primitives_pages;

use std::collections::HashSet;
use std::rc::Rc;

use gpui::{AnyElement, App, Entity, SharedString, Window, div, prelude::*};
use orbit_ui::{
    CommandState, InputState, MotionConfig, OrbitTheme, SelectState, create_input_state,
};

use crate::catalog::{PageId, PageTab, page_api_sections};
use crate::chrome::PageSelectHandler;
use crate::snippets::{
    ShowcaseCardProps, SnippetCopyHandler, SnippetToggleHandler, render_api_section,
    render_showcase_card, render_subsection_heading,
};

pub type StateActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;
pub type TabIdHandler = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;
pub type FloatValueHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;
pub type BoolValueHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
pub type MotionConfigHandler = Rc<dyn Fn(MotionConfig, &mut Window, &mut App)>;

pub struct DemoStates {
    pub button_click_count: usize,
    pub button_loading: bool,
    pub input_basic: Entity<InputState>,
    pub input_prefix: Entity<InputState>,
    pub input_shortcut: Entity<InputState>,
    pub input_disabled: Entity<InputState>,
    pub search_basic: Entity<InputState>,
    pub search_callback: Entity<InputState>,
    pub search_clear_count: usize,
    pub search_disabled: Entity<InputState>,
    pub tabs_underline: SharedString,
    pub tabs_segmented: SharedString,
    pub motion_lab_value: f32,
    pub motion_lab_velocity: f32,
    pub motion_lab_target: f32,
    pub segmented_choice: SharedString,
    pub segmented_spring_value: f32,
    pub slider_knob: f32,
    pub slider_capsule: f32,
    pub switch_enabled: bool,
    pub switch_spring_value: f32,
    pub checkbox_checked: bool,
    pub overlay_select: Entity<SelectState>,
    pub motion_command: Entity<CommandState>,
    pub modal_auto_updates: bool,
}

impl DemoStates {
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        let overlay_select = cx.new(|cx| {
            SelectState::new(
                vec![
                    SharedString::from("Production"),
                    SharedString::from("Staging"),
                    SharedString::from("Development"),
                ],
                Some(0),
                window,
                cx,
            )
        });
        let motion_command = cx.new(|cx| CommandState::new(window, cx));
        Self {
            button_click_count: 0,
            button_loading: false,
            input_basic: create_input_state("Enter cluster namespace...", window, cx),
            input_prefix: create_input_state("Filter by label...", window, cx),
            input_shortcut: create_input_state("Jump to resource...", window, cx),
            input_disabled: create_input_state("Read-only cluster context", window, cx),
            search_basic: create_input_state("Search pods, deployments, services...", window, cx),
            search_callback: create_input_state("Type then click × to count clears...", window, cx),
            search_clear_count: 0,
            search_disabled: create_input_state("Search disabled in read-only mode", window, cx),
            tabs_underline: SharedString::from("overview"),
            tabs_segmented: SharedString::from("all"),
            motion_lab_value: 0.35,
            motion_lab_velocity: 0.0,
            motion_lab_target: 0.35,
            segmented_choice: SharedString::from("wallpaper"),
            segmented_spring_value: 1.0,
            slider_knob: 0.35,
            slider_capsule: 0.60,
            switch_enabled: true,
            switch_spring_value: 1.0,
            checkbox_checked: true,
            overlay_select,
            motion_command,
            modal_auto_updates: true,
        }
    }

    pub fn all_inputs(&self) -> [&Entity<InputState>; 7] {
        [
            &self.input_basic,
            &self.input_prefix,
            &self.input_shortcut,
            &self.input_disabled,
            &self.search_basic,
            &self.search_callback,
            &self.search_disabled,
        ]
    }
}

pub struct PageCallbacks {
    pub on_select_page: PageSelectHandler,
    pub on_toggle_code: SnippetToggleHandler,
    pub on_copy: SnippetCopyHandler,
    pub on_button_click: StateActionHandler,
    pub on_toggle_loading: StateActionHandler,
    pub on_search_cleared: StateActionHandler,
    pub on_underline_tab: TabIdHandler,
    pub on_segmented_tab: TabIdHandler,
    pub on_motion_target: FloatValueHandler,
    pub on_motion_impulse: StateActionHandler,
    pub on_segmented_control: TabIdHandler,
    pub on_slider_knob: FloatValueHandler,
    pub on_slider_capsule: FloatValueHandler,
    pub on_switch_toggle: BoolValueHandler,
    pub on_checkbox_toggle: BoolValueHandler,
    pub on_open_dialog: StateActionHandler,
    pub on_open_alert_dialog: StateActionHandler,
    pub on_open_settings_modal: StateActionHandler,
    pub on_open_sheet_right: StateActionHandler,
    pub on_open_sheet_left: StateActionHandler,
    pub on_motion_config_change: MotionConfigHandler,
}

pub struct PageContext<'a> {
    pub theme: &'a OrbitTheme,
    pub demos: &'a DemoStates,
    pub expanded_snippets: &'a HashSet<&'static str>,
    pub copied_snippet: Option<&'static str>,
    pub callbacks: &'a PageCallbacks,
}

impl<'a> PageContext<'a> {
    pub fn showcase_card(
        &self,
        snippet_id: &'static str,
        code: &'static str,
        preview: AnyElement,
    ) -> AnyElement {
        render_showcase_card(
            ShowcaseCardProps {
                snippet_id,
                code,
                is_expanded: self.expanded_snippets.contains(snippet_id),
                is_copied: self.copied_snippet == Some(snippet_id),
                preview_content: preview,
                on_toggle_code: Rc::clone(&self.callbacks.on_toggle_code),
                on_copy: Rc::clone(&self.callbacks.on_copy),
            },
            self.theme,
        )
    }

    pub fn example_section(
        &self,
        title: &'static str,
        description: Option<&'static str>,
        snippet_id: &'static str,
        code: &'static str,
        preview: AnyElement,
    ) -> AnyElement {
        div()
            .w_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(self.theme.spacing.md)
            .child(render_subsection_heading(title, description, self.theme))
            .child(self.showcase_card(snippet_id, code, preview))
            .into_any_element()
    }
}

pub fn render_api_sections(page: PageId, theme: &OrbitTheme) -> Vec<AnyElement> {
    page_api_sections(page)
        .iter()
        .map(|section| render_api_section(section, theme))
        .collect()
}

pub fn render_page_sections(
    page: PageId,
    tab: PageTab,
    pctx: &PageContext<'_>,
    cx: &App,
) -> Vec<AnyElement> {
    if tab == PageTab::Api && page != PageId::Overview {
        return render_api_sections(page, pctx.theme);
    }

    match page {
        PageId::Overview => overview::render(pctx),
        PageId::Colors => foundations::render_colors(pctx),
        PageId::Spacing => foundations::render_spacing(pctx),
        PageId::Typography => foundations::render_typography(pctx),
        PageId::Glass => glass_pages::render_glass(pctx),
        PageId::Motion => glass_pages::render_motion(pctx),
        PageId::Overlays => overlays_page::render_overlays(pctx),
        PageId::Button => components::render_button(pctx),
        PageId::Input => components::render_input(pctx, cx),
        PageId::SearchInput => components::render_search_input(pctx, cx),
        PageId::Badge => components::render_badge(pctx),
        PageId::StatusDot => components::render_status_dot(pctx),
        PageId::Tabs => components::render_tabs(pctx),
        PageId::Tooltip => components::render_tooltip(pctx),
        PageId::SegmentedControl => glass_pages::render_segmented(pctx),
        PageId::SettingRow => glass_pages::render_setting_row(pctx),
        PageId::Slider => glass_pages::render_slider(pctx),
        PageId::Switch => glass_pages::render_switch(pctx),
        PageId::Checkbox => primitives_pages::render_checkbox(pctx),
        PageId::Alert => primitives_pages::render_alert(pctx),
        PageId::Spinner => primitives_pages::render_spinner(pctx),
        PageId::Progress => primitives_pages::render_progress(pctx),
        PageId::EmptyState => primitives_pages::render_empty_state(pctx),
        PageId::CopyButton => primitives_pages::render_copy_button(pctx),
        PageId::DescriptionList => primitives_pages::render_description_list(pctx),
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::catalog::page_toc;

    fn noop_callbacks() -> PageCallbacks {
        PageCallbacks {
            on_select_page: Rc::new(|_, _, _| {}),
            on_toggle_code: Rc::new(|_, _, _| {}),
            on_copy: Rc::new(|_, _, _, _| {}),
            on_button_click: Rc::new(|_, _| {}),
            on_toggle_loading: Rc::new(|_, _| {}),
            on_search_cleared: Rc::new(|_, _| {}),
            on_underline_tab: Rc::new(|_, _, _| {}),
            on_segmented_tab: Rc::new(|_, _, _| {}),
            on_motion_target: Rc::new(|_, _, _| {}),
            on_motion_impulse: Rc::new(|_, _| {}),
            on_segmented_control: Rc::new(|_, _, _| {}),
            on_slider_knob: Rc::new(|_, _, _| {}),
            on_slider_capsule: Rc::new(|_, _, _| {}),
            on_switch_toggle: Rc::new(|_, _, _| {}),
            on_checkbox_toggle: Rc::new(|_, _, _| {}),
            on_open_dialog: Rc::new(|_, _| {}),
            on_open_alert_dialog: Rc::new(|_, _| {}),
            on_open_settings_modal: Rc::new(|_, _| {}),
            on_open_sheet_right: Rc::new(|_, _| {}),
            on_open_sheet_left: Rc::new(|_, _| {}),
            on_motion_config_change: Rc::new(|_, _, _| {}),
        }
    }

    #[gpui::test]
    fn test_all_pages_section_counts_match_toc(cx: &mut TestAppContext) {
        cx.update(orbit_ui::init);
        let (_view, cx) = cx.add_window_view(|_window, _cx| gpui::Empty);

        cx.update(|window, cx| {
            let theme = OrbitTheme::get(cx).clone();
            let demos = DemoStates::new(window, cx);
            let expanded = HashSet::new();
            let callbacks = noop_callbacks();
            let pctx = PageContext {
                theme: &theme,
                demos: &demos,
                expanded_snippets: &expanded,
                copied_snippet: None,
                callbacks: &callbacks,
            };

            for &page in PageId::ALL {
                let tabs: &[PageTab] = if page == PageId::Overview {
                    &[PageTab::Examples]
                } else {
                    &[PageTab::Examples, PageTab::Api]
                };
                for &tab in tabs {
                    let sections = render_page_sections(page, tab, &pctx, cx);
                    let toc = page_toc(page, tab);
                    assert_eq!(
                        sections.len(),
                        toc.len(),
                        "section count mismatch for {page:?}/{tab:?}"
                    );
                    for item in toc {
                        assert!(
                            item.child_index >= 1 && item.child_index <= sections.len(),
                            "TOC index {} out of range for {page:?}/{tab:?} (len {})",
                            item.child_index,
                            sections.len()
                        );
                    }
                }
            }
        });
    }
}
