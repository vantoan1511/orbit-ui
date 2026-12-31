use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::components::glass::GlassSurface;
use crate::theme::{GlassTier, OrbitTheme, apply_text_step, rgba_hex};

/// Key-value entry rendered inside a [`DescriptionList`].
pub struct DescriptionItem {
    label: SharedString,
    value: Option<AnyElement>,
    value_text: Option<SharedString>,
    monospace: bool,
}

impl DescriptionItem {
    /// Creates an item with a label and empty value placeholder.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: None,
            value_text: None,
            monospace: false,
        }
    }

    /// Sets a plain text value rendered with Orbit typography tokens.
    pub fn value_text(mut self, value: impl Into<SharedString>) -> Self {
        self.value = None;
        self.value_text = Some(value.into());
        self
    }

    /// Sets an arbitrary GPUI element as the value cell.
    pub fn value_element(mut self, value: impl IntoElement) -> Self {
        self.value_text = None;
        self.value = Some(value.into_any_element());
        self
    }

    /// Renders `value_text` using Orbit's monospace font (`tnum` enabled).
    pub fn monospace(mut self, monospace: bool) -> Self {
        self.monospace = monospace;
        self
    }
}

/// Structured horizontal key-value metadata table styled via [`OrbitTheme`].
#[derive(IntoElement)]
pub struct DescriptionList {
    items: Vec<DescriptionItem>,
    columns: usize,
    bordered: bool,
    compact: bool,
}

impl Default for DescriptionList {
    fn default() -> Self {
        Self::new()
    }
}

impl DescriptionList {
    /// Creates a compact, bordered, single-column description list.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            columns: 1,
            bordered: true,
            compact: true,
        }
    }

    /// Sets the number of key-value pairs per row (clamped to at least `1`).
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// Toggles the outer frosted container and inner hairline row dividers.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Uses compact vertical padding (`true` by default) or roomier spacing (`false`).
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Appends a single [`DescriptionItem`].
    pub fn item(mut self, item: DescriptionItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`DescriptionItem`] entries.
    pub fn items(mut self, items: impl IntoIterator<Item = DescriptionItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl RenderOnce for DescriptionList {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let columns = self.columns.max(1);
        let (pad_x, pad_y, text_step) = if self.compact {
            (theme.spacing.sm, px(6.0), theme.typography.size_xs)
        } else {
            (theme.spacing.md, theme.spacing.sm, theme.typography.size_sm)
        };
        let label_bg = if theme.is_dark {
            rgba_hex(0xffffff, 0.04)
        } else {
            rgba_hex(0x0f172a, 0.03)
        };
        let divider = theme.border.subtle;

        let mut rows = Vec::new();
        let mut iter = self.items.into_iter();
        let mut row_idx = 0usize;

        loop {
            let mut chunk = Vec::with_capacity(columns);
            for _ in 0..columns {
                if let Some(item) = iter.next() {
                    chunk.push(item);
                } else {
                    break;
                }
            }
            if chunk.is_empty() {
                break;
            }

            let mut row = div().w_full().flex().flex_row().items_stretch();
            if self.bordered && row_idx > 0 {
                row = row.border_t_1().border_color(divider);
            }

            for (col_idx, item) in chunk.into_iter().enumerate() {
                let value_el: AnyElement = if let Some(el) = item.value {
                    el
                } else {
                    let font = if item.monospace {
                        theme.typography.mono_font(FontWeight::NORMAL)
                    } else {
                        theme.typography.ui_font(FontWeight::NORMAL)
                    };
                    apply_text_step(div(), text_step)
                        .font(font)
                        .text_color(theme.text.primary)
                        .min_w_0()
                        .child(item.value_text.unwrap_or_else(|| SharedString::new_static("—")))
                        .into_any_element()
                };

                let mut cell = div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .items_center();

                if self.bordered && col_idx > 0 {
                    cell = cell.border_l_1().border_color(divider);
                }

                let label_cell = div()
                    .w(px(148.0))
                    .flex_shrink_0()
                    .px(pad_x)
                    .py(pad_y)
                    .when(self.bordered, |el| el.bg(label_bg).border_r_1().border_color(divider))
                    .child(
                        apply_text_step(div(), text_step)
                            .font(theme.typography.ui_font(FontWeight::MEDIUM))
                            .text_color(theme.text.muted)
                            .truncate()
                            .child(item.label),
                    );

                let val_cell = div()
                    .flex_1()
                    .min_w_0()
                    .px(pad_x)
                    .py(pad_y)
                    .child(value_el);

                row = row.child(cell.child(label_cell).child(val_cell));
            }

            rows.push(row);
            row_idx += 1;
        }

        if self.bordered {
            GlassSurface::with_tier(GlassTier::Subtle)
                .w_full()
                .overflow_hidden()
                .flex()
                .flex_col()
                .children(rows)
                .into_any_element()
        } else {
            div()
                .w_full()
                .flex()
                .flex_col()
                .children(rows)
                .into_any_element()
        }
    }
}
