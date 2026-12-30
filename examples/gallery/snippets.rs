use std::rc::Rc;

use gpui::{AnyElement, App, FontWeight, SharedString, Window, div, prelude::*, px};
use orbit_ui::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, GlassSurface, GlassTier, OrbitTheme,
    StatusTone, Tooltip, apply_text_step, rgba_hex,
};

use crate::catalog::ApiSection;

pub type SnippetToggleHandler = Rc<dyn Fn(&'static str, &mut Window, &mut App)>;
pub type SnippetCopyHandler = Rc<dyn Fn(&'static str, &'static str, &mut Window, &mut App)>;

pub fn render_section_heading(title: impl Into<SharedString>, theme: &OrbitTheme) -> AnyElement {
    apply_text_step(
        div()
            .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
            .text_color(theme.text.primary),
        theme.typography.size_lg,
    )
    .child(title.into())
    .into_any_element()
}

pub fn render_subsection_heading(
    title: impl Into<SharedString>,
    description: Option<&'static str>,
    theme: &OrbitTheme,
) -> AnyElement {
    let mut header = div().flex().flex_col().gap(theme.spacing.xs).child(
        apply_text_step(
            div()
                .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                .text_color(theme.text.primary),
            theme.typography.size_base,
        )
        .child(title.into()),
    );

    if let Some(desc) = description {
        header = header.child(
            apply_text_step(
                div()
                    .font(theme.typography.ui_font(FontWeight::NORMAL))
                    .text_color(theme.text.secondary),
                theme.typography.size_sm,
            )
            .child(desc),
        );
    }

    header.into_any_element()
}

pub fn render_code_block(
    snippet_id: &'static str,
    code: &'static str,
    is_copied: bool,
    on_copy: SnippetCopyHandler,
    theme: &OrbitTheme,
) -> AnyElement {
    let copy_label = if is_copied { "Copied ✓" } else { "Copy" };
    let copy_debug_id = format!("gallery-copy-{snippet_id}");

    GlassSurface::with_tier(GlassTier::Subtle)
        .w_full()
        .flex_shrink_0()
        .px(theme.spacing.md)
        .py(theme.spacing.sm)
        .flex()
        .flex_row()
        .items_start()
        .justify_between()
        .gap(theme.spacing.md)
        .child(
            apply_text_step(
                div()
                    .flex_1()
                    .min_w_0()
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(theme.text.primary)
                    .whitespace_nowrap()
                    .overflow_hidden(),
                theme.typography.size_xs,
            )
            .child(render_code_lines(code, theme)),
        )
        .child(
            div()
                .flex_shrink_0()
                .debug_selector(move || copy_debug_id.clone())
                .child(
                    Button::new(format!("copy-{snippet_id}"), copy_label)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .tooltip(Tooltip::new("Copy Rust snippet"))
                        .on_click(move |_event, window, cx| {
                            on_copy(snippet_id, code, window, cx);
                        }),
                ),
        )
        .into_any_element()
}

fn render_code_lines(code: &'static str, theme: &OrbitTheme) -> AnyElement {
    let mut lines = div().flex().flex_col().gap(px(2.0));
    for line in code.lines() {
        let color = if line.trim_start().starts_with("//") {
            theme.text.muted
        } else {
            theme.text.primary
        };
        lines = lines.child(
            apply_text_step(
                div()
                    .font(theme.typography.mono_font(FontWeight::NORMAL))
                    .text_color(color),
                theme.typography.size_xs,
            )
            .child(if line.is_empty() { " " } else { line }),
        );
    }
    lines.into_any_element()
}

pub struct ShowcaseCardProps {
    pub snippet_id: &'static str,
    pub code: &'static str,
    pub is_expanded: bool,
    pub is_copied: bool,
    pub preview_content: AnyElement,
    pub on_toggle_code: SnippetToggleHandler,
    pub on_copy: SnippetCopyHandler,
}

pub fn render_showcase_card(props: ShowcaseCardProps, theme: &OrbitTheme) -> AnyElement {
    let ShowcaseCardProps {
        snippet_id,
        code,
        is_expanded,
        is_copied,
        preview_content,
        on_toggle_code,
        on_copy,
    } = props;
    let copy_label = if is_copied { "Copied ✓" } else { "Copy" };
    let toggle_variant = if is_expanded {
        ButtonVariant::Secondary
    } else {
        ButtonVariant::Ghost
    };
    let toggle_debug_id = format!("gallery-toggle-code-{snippet_id}");
    let copy_debug_id = format!("gallery-copy-{snippet_id}");
    let drawer_debug_id = format!("gallery-code-drawer-{snippet_id}");

    let footer_bg = if theme.is_dark {
        rgba_hex(0xffffff, 0.04)
    } else {
        rgba_hex(0x0f172a, 0.04)
    };
    let drawer_bg = if theme.is_dark {
        rgba_hex(0x000000, 0.22)
    } else {
        rgba_hex(0x0f172a, 0.05)
    };

    let mut card = GlassSurface::with_tier(GlassTier::Floating)
        .w_full()
        .flex_shrink_0()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .px(theme.spacing.xl)
                .py(theme.spacing.xl)
                .flex()
                .flex_col()
                .items_start()
                .justify_center()
                .gap(theme.spacing.md)
                .child(preview_content),
        )
        .child(
            div()
                .w_full()
                .px(theme.spacing.md)
                .py(theme.spacing.sm)
                .border_t_1()
                .border_color(theme.glass.border_rim)
                .bg(footer_bg)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    Badge::new("PREVIEW")
                        .tone(StatusTone::Neutral)
                        .variant(BadgeVariant::Outline),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(theme.spacing.xs)
                        .child(
                            div().debug_selector(move || toggle_debug_id.clone()).child(
                                Button::new(format!("toggle-{snippet_id}"), "<>")
                                    .variant(toggle_variant)
                                    .size(ButtonSize::Sm)
                                    .tooltip(Tooltip::new(if is_expanded {
                                        "Hide Rust snippet"
                                    } else {
                                        "Show Rust snippet"
                                    }))
                                    .on_click(move |_event, window, cx| {
                                        on_toggle_code(snippet_id, window, cx);
                                    }),
                            ),
                        )
                        .child(
                            div().debug_selector(move || copy_debug_id.clone()).child(
                                Button::new(format!("copy-card-{snippet_id}"), copy_label)
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .tooltip(Tooltip::new("Copy Rust snippet"))
                                    .on_click(move |_event, window, cx| {
                                        on_copy(snippet_id, code, window, cx);
                                    }),
                            ),
                        ),
                ),
        );

    if is_expanded {
        card = card.child(
            div()
                .debug_selector(move || drawer_debug_id.clone())
                .w_full()
                .px(theme.spacing.md)
                .py(theme.spacing.md)
                .border_t_1()
                .border_color(theme.glass.border_rim)
                .bg(drawer_bg)
                .child(render_code_lines(code, theme)),
        );
    }

    card.into_any_element()
}

pub fn render_usage_section(
    import_id: &'static str,
    import_code: &'static str,
    basic_id: &'static str,
    basic_code: &'static str,
    copied_id: Option<&'static str>,
    on_copy: SnippetCopyHandler,
    theme: &OrbitTheme,
) -> AnyElement {
    div()
        .w_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(theme.spacing.md)
        .child(render_section_heading("Usage", theme))
        .child(render_code_block(
            import_id,
            import_code,
            copied_id == Some(import_id),
            Rc::clone(&on_copy),
            theme,
        ))
        .child(render_code_block(
            basic_id,
            basic_code,
            copied_id == Some(basic_id),
            on_copy,
            theme,
        ))
        .into_any_element()
}

pub fn render_api_section(section: &ApiSection, theme: &OrbitTheme) -> AnyElement {
    let header_bg = if theme.is_dark {
        rgba_hex(0xffffff, 0.05)
    } else {
        rgba_hex(0x0f172a, 0.05)
    };
    let mut table = GlassSurface::with_tier(GlassTier::Floating)
        .w_full()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .px(theme.spacing.md)
                .py(theme.spacing.sm)
                .bg(header_bg)
                .border_b_1()
                .border_color(theme.glass.border_rim)
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.md)
                .child(api_header_cell("Name", px(176.0), false, theme))
                .child(api_header_cell("Signature / Type", px(210.0), false, theme))
                .child(api_header_cell("Default", px(132.0), false, theme))
                .child(api_header_cell("Description", px(0.0), true, theme)),
        );

    for (idx, row) in section.rows.iter().enumerate() {
        let mut line = div()
            .w_full()
            .px(theme.spacing.md)
            .py(theme.spacing.sm)
            .flex()
            .flex_row()
            .items_start()
            .gap(theme.spacing.md);

        if idx > 0 {
            line = line.border_t_1().border_color(theme.border.subtle);
        }

        line = line
            .child(
                apply_text_step(
                    div()
                        .w(px(176.0))
                        .flex_shrink_0()
                        .font(theme.typography.mono_font(FontWeight::MEDIUM))
                        .text_color(theme.accent.accent),
                    theme.typography.size_xs,
                )
                .child(row.name),
            )
            .child(
                apply_text_step(
                    div()
                        .w(px(210.0))
                        .flex_shrink_0()
                        .font(theme.typography.mono_font(FontWeight::NORMAL))
                        .text_color(theme.text.secondary),
                    theme.typography.size_xs,
                )
                .child(row.signature),
            )
            .child(
                apply_text_step(
                    div()
                        .w(px(132.0))
                        .flex_shrink_0()
                        .font(theme.typography.mono_font(FontWeight::NORMAL))
                        .text_color(theme.text.muted),
                    theme.typography.size_xs,
                )
                .child(row.default_value),
            )
            .child(
                apply_text_step(
                    div()
                        .flex_1()
                        .min_w_0()
                        .font(theme.typography.ui_font(FontWeight::NORMAL))
                        .text_color(theme.text.secondary),
                    theme.typography.size_xs,
                )
                .child(row.description),
            );

        table = table.child(line);
    }

    let section_debug_id = format!("gallery-api-section-{}", section.id);
    div()
        .debug_selector(move || section_debug_id.clone())
        .w_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .gap(theme.spacing.md)
        .child(render_section_heading(section.title, theme))
        .child(table)
        .into_any_element()
}

fn api_header_cell(
    label: &'static str,
    width: gpui::Pixels,
    flex_grow: bool,
    theme: &OrbitTheme,
) -> AnyElement {
    let mut cell = apply_text_step(
        div()
            .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
            .text_color(theme.text.muted),
        theme.typography.size_2xs,
    );
    if flex_grow {
        cell = cell.flex_1().min_w_0();
    } else {
        cell = cell.w(width).flex_shrink_0();
    }
    cell.child(label).into_any_element()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{Context, Modifiers, Render, TestAppContext};

    use super::*;

    #[gpui::test]
    fn test_showcase_card_toggles_code_drawer_and_invokes_copy(cx: &mut TestAppContext) {
        struct CardHarness {
            expanded: bool,
            copied: Rc<RefCell<Option<(&'static str, &'static str)>>>,
        }

        impl Render for CardHarness {
            fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let theme = OrbitTheme::get(cx).clone();
                let is_copied = self.copied.borrow().is_some();
                let copied_slot = Rc::clone(&self.copied);
                let view_entity = cx.entity().clone();
                let copy_entity_id = view_entity.entity_id();
                let toggle_handler: SnippetToggleHandler = Rc::new(move |_id, _window, cx| {
                    view_entity.update(cx, |this, cx| {
                        this.expanded = !this.expanded;
                        cx.notify();
                    });
                });

                let copy_handler: SnippetCopyHandler = Rc::new(move |id, code, _window, cx| {
                    *copied_slot.borrow_mut() = Some((id, code));
                    cx.notify(copy_entity_id);
                });

                div().size_full().p(px(16.0)).child(render_showcase_card(
                    ShowcaseCardProps {
                        snippet_id: "demo-btn",
                        code: "Button::new(\"ok\", \"OK\")",
                        is_expanded: self.expanded,
                        is_copied,
                        preview_content: div().child("Preview").into_any_element(),
                        on_toggle_code: toggle_handler,
                        on_copy: copy_handler,
                    },
                    &theme,
                ))
            }
        }

        let copied = Rc::new(RefCell::new(None));
        cx.update(orbit_ui::init);
        let (_view, cx) = cx.add_window_view(|_window, _cx| CardHarness {
            expanded: false,
            copied: Rc::clone(&copied),
        });

        assert!(cx.debug_bounds("gallery-code-drawer-demo-btn").is_none());

        let Some(toggle_bounds) = cx.debug_bounds("gallery-toggle-code-demo-btn") else {
            panic!("missing bounds for code toggle button");
        };
        cx.simulate_click(toggle_bounds.center(), Modifiers::default());
        assert!(cx.debug_bounds("gallery-code-drawer-demo-btn").is_some());

        let Some(toggle_bounds) = cx.debug_bounds("gallery-toggle-code-demo-btn") else {
            panic!("missing bounds for code toggle button on second click");
        };
        cx.simulate_click(toggle_bounds.center(), Modifiers::default());
        assert!(cx.debug_bounds("gallery-code-drawer-demo-btn").is_none());

        let Some(copy_bounds) = cx.debug_bounds("gallery-copy-demo-btn") else {
            panic!("missing bounds for copy button");
        };
        cx.simulate_click(copy_bounds.center(), Modifiers::default());
        assert_eq!(
            *copied.borrow(),
            Some(("demo-btn", "Button::new(\"ok\", \"OK\")"))
        );
    }
}
