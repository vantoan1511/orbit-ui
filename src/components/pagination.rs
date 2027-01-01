use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::theme::{OrbitTheme, apply_text_step};

/// Callback invoked when the user selects a 1-based page number in [`Pagination`].
pub type PaginationClickHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// Display slot emitted by [`resolve_pagination_slots`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaginationSlot {
    Page(usize),
    Ellipsis,
}

/// Computes compact 1-based page buttons with ellipsis gaps around `current_page`.
pub fn resolve_pagination_slots(current_page: usize, total_pages: usize) -> Vec<PaginationSlot> {
    let total = total_pages.max(1);
    let current = current_page.clamp(1, total);

    if total <= 7 {
        return (1..=total).map(PaginationSlot::Page).collect();
    }

    let mut slots = Vec::with_capacity(9);
    slots.push(PaginationSlot::Page(1));

    let (window_start, window_end) = if current <= 4 {
        (2, 5)
    } else if current >= total - 3 {
        (total - 4, total - 1)
    } else {
        (current - 1, current + 1)
    };

    if window_start > 2 {
        slots.push(PaginationSlot::Ellipsis);
    }
    for page in window_start..=window_end {
        slots.push(PaginationSlot::Page(page));
    }
    if window_end < total - 1 {
        slots.push(PaginationSlot::Ellipsis);
    }

    slots.push(PaginationSlot::Page(total));
    slots
}

/// Compact glass pagination strip supporting previous/next controls and page jumps.
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    current_page: usize,
    total_pages: usize,
    size: ButtonSize,
    disabled: bool,
    on_click: Option<PaginationClickHandler>,
}

impl Pagination {
    /// Creates a pagination control starting at page `1` of `1`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            current_page: 1,
            total_pages: 1,
            size: ButtonSize::Xs,
            disabled: false,
            on_click: None,
        }
    }

    /// Sets the active 1-based page number.
    pub fn current_page(mut self, page: usize) -> Self {
        self.current_page = page.max(1);
        self
    }

    /// Sets the total page count (clamped to at least `1`).
    pub fn total_pages(mut self, total: usize) -> Self {
        self.total_pages = total.max(1);
        self
    }

    /// Sets the button density for page controls.
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Disables all pagination buttons.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a callback invoked with the newly selected 1-based page number.
    pub fn on_click(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Pagination {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let total = self.total_pages.max(1);
        let current = self.current_page.clamp(1, total);
        let slots = resolve_pagination_slots(current, total);

        let prev_disabled = self.disabled || current <= 1;
        let next_disabled = self.disabled || current >= total;

        let mut prev_btn = Button::new(ElementId::Name(format!("{}-prev", self.id).into()), "<")
            .variant(ButtonVariant::Outline)
            .size(self.size)
            .disabled(prev_disabled);
        if !prev_disabled
            && let Some(cb) = self.on_click.clone()
        {
            let target = current.saturating_sub(1).max(1);
            prev_btn = prev_btn.on_click(move |_, window, cx| cb(&target, window, cx));
        }

        let mut next_btn = Button::new(ElementId::Name(format!("{}-next", self.id).into()), ">")
            .variant(ButtonVariant::Outline)
            .size(self.size)
            .disabled(next_disabled);
        if !next_disabled
            && let Some(cb) = self.on_click.clone()
        {
            let target = (current + 1).min(total);
            next_btn = next_btn.on_click(move |_, window, cx| cb(&target, window, cx));
        }

        let mut row = div()
            .id(self.id.clone())
            .flex()
            .items_center()
            .gap(px(4.0))
            .child(prev_btn);

        for (slot_ix, slot) in slots.into_iter().enumerate() {
            match slot {
                PaginationSlot::Page(page) => {
                    let active = page == current;
                    let mut btn = Button::new(
                        ElementId::Name(SharedString::from(format!("{}-p-{page}", self.id))),
                        page.to_string(),
                    )
                    .variant(if active {
                        ButtonVariant::Outline
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(self.size)
                    .selected(active)
                    .disabled(self.disabled);

                    if !self.disabled
                        && !active
                        && let Some(cb) = self.on_click.clone()
                    {
                        btn = btn.on_click(move |_, window, cx| cb(&page, window, cx));
                    }
                    row = row.child(btn);
                }
                PaginationSlot::Ellipsis => {
                    row = row.child(
                        apply_text_step(div(), theme.typography.size_xs)
                            .id(ElementId::Name(SharedString::from(format!(
                                "{}-ellipsis-{slot_ix}",
                                self.id
                            ))))
                            .px(px(4.0))
                            .text_color(theme.text.muted)
                            .child("…"),
                    );
                }
            }
        }

        row.child(next_btn)
    }
}
