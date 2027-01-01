use std::rc::Rc;

use gpui::{
    App, ElementId, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::components::TRANSPARENT_RGBA;
use crate::theme::{OrbitTheme, apply_text_step, rgba_hex};

/// Callback invoked when the selected index of a [`RadioGroup`] changes.
pub type RadioChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// Layout axis for [`RadioGroup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RadioGroupAxis {
    #[default]
    Horizontal,
    Vertical,
}

/// Single option item rendered inside a [`RadioGroup`].
pub struct Radio {
    id: ElementId,
    label: SharedString,
    disabled: bool,
    small: bool,
}

impl Radio {
    /// Creates a radio option with `id`.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: SharedString::default(),
            disabled: false,
            small: false,
        }
    }

    /// Sets the visible text label for this radio option.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Disables user interaction on this radio option.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Uses compact indicator and typography sizing.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
}

/// Exclusive selection group of [`Radio`] items rendered with glass styling.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    axis: RadioGroupAxis,
    items: Vec<Radio>,
    selected_index: Option<usize>,
    disabled: bool,
    gap: Option<gpui::Pixels>,
    on_change: Option<RadioChangeHandler>,
}

impl RadioGroup {
    /// Creates a horizontal radio group with `id`.
    pub fn horizontal(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: RadioGroupAxis::Horizontal,
            items: Vec::new(),
            selected_index: None,
            disabled: false,
            gap: None,
            on_change: None,
        }
    }

    /// Creates a vertical radio group with `id`.
    pub fn vertical(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            axis: RadioGroupAxis::Vertical,
            items: Vec::new(),
            selected_index: None,
            disabled: false,
            gap: None,
            on_change: None,
        }
    }

    /// Sets the currently selected zero-based item index.
    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    /// Disables every item in the radio group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the spacing between items in pixels.
    pub fn gap(mut self, gap: gpui::Pixels) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Appends a single [`Radio`] option.
    pub fn child(mut self, item: Radio) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`Radio`] options.
    pub fn children(mut self, items: impl IntoIterator<Item = Radio>) -> Self {
        self.items.extend(items);
        self
    }

    /// Registers a callback invoked with the newly selected index when an option is clicked.
    pub fn on_change(
        mut self,
        handler: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let gap = self.gap.unwrap_or(theme.spacing.md);

        let mut container = div().id(self.id).flex().gap(gap);
        container = match self.axis {
            RadioGroupAxis::Horizontal => container.flex_row().flex_wrap().items_center(),
            RadioGroupAxis::Vertical => container.flex_col().items_start(),
        };

        for (idx, item) in self.items.into_iter().enumerate() {
            let selected = self.selected_index == Some(idx);
            let disabled = self.disabled || item.disabled;
            let ring_size = if item.small { px(14.0) } else { px(16.0) };
            let dot_size = if item.small { px(6.0) } else { px(7.0) };

            let ring_border = if disabled {
                theme.control_border()
            } else if selected {
                theme.accent.accent
            } else {
                theme.border.strong
            };
            let ring_bg = if selected && !disabled {
                rgba_hex(0xffffff, if theme.is_dark { 0.08 } else { 0.65 })
            } else {
                TRANSPARENT_RGBA
            };
            let label_color = if disabled {
                theme.text.disabled
            } else {
                theme.text.primary
            };

            let ring = div()
                .w(ring_size)
                .h(ring_size)
                .rounded_full()
                .border_1()
                .border_color(ring_border)
                .bg(ring_bg)
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .when(selected, |el| {
                    el.child(
                        div()
                            .w(dot_size)
                            .h(dot_size)
                            .rounded_full()
                            .bg(if disabled {
                                theme.text.disabled
                            } else {
                                theme.accent.accent
                            }),
                    )
                });

            let label_step = if item.small {
                theme.typography.size_xs
            } else {
                theme.typography.size_sm
            };

            let mut row = div()
                .id(item.id)
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.xs)
                .child(ring)
                .child(
                    apply_text_step(div(), label_step)
                        .font(theme.typography.ui_font(if selected {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        }))
                        .text_color(label_color)
                        .child(item.label),
                );

            if disabled {
                row = row.cursor_default();
            } else {
                row = row.cursor_pointer();
                if let Some(on_change) = self.on_change.clone() {
                    row = row.on_click(move |_event, window, cx| {
                        on_change(&idx, window, cx);
                    });
                }
            }

            container = container.child(row);
        }

        container
    }
}
