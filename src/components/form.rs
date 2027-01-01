use gpui::{
    AnyElement, App, FontWeight, IntoElement, Pixels, RenderOnce, SharedString, Window, div,
    prelude::*, px,
};

use crate::theme::{OrbitTheme, apply_text_step};

/// Labeled vertical form field with optional required asterisk and description text.
#[derive(IntoElement)]
pub struct FormField {
    label: Option<SharedString>,
    description: Option<SharedString>,
    required: bool,
    children: Vec<AnyElement>,
}

impl Default for FormField {
    fn default() -> Self {
        Self::new()
    }
}

impl FormField {
    /// Creates an empty [`FormField`].
    pub fn new() -> Self {
        Self {
            label: None,
            description: None,
            required: false,
            children: Vec::new(),
        }
    }

    /// Sets the field label shown above the control.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets optional helper text rendered beneath the control.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Displays a semantic danger `*` indicator beside the label.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Appends a control element to the field body.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for FormField {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let mut container = div().w_full().flex().flex_col().gap(theme.spacing.xs);

        if let Some(label) = self.label {
            let mut label_row = div().flex().items_center().gap(px(3.0)).child(
                apply_text_step(div(), theme.typography.size_xs)
                    .font(theme.typography.ui_font(FontWeight::MEDIUM))
                    .text_color(theme.text.secondary)
                    .child(label),
            );
            if self.required {
                label_row = label_row.child(
                    apply_text_step(div(), theme.typography.size_xs)
                        .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                        .text_color(theme.semantic.danger.solid)
                        .child("*"),
                );
            }
            container = container.child(label_row);
        }

        for child in self.children {
            container = container.child(child);
        }

        if let Some(description) = self.description {
            container = container.child(
                apply_text_step(div(), theme.typography.size_2xs)
                    .text_color(theme.text.muted)
                    .child(description),
            );
        }

        container
    }
}

/// Vertical form container arranging [`FormField`] items with consistent vertical rhythm.
#[derive(IntoElement)]
pub struct Form {
    gap: Option<Pixels>,
    children: Vec<AnyElement>,
}

impl Default for Form {
    fn default() -> Self {
        Self::new()
    }
}

impl Form {
    /// Creates an empty vertical [`Form`].
    pub fn new() -> Self {
        Self {
            gap: None,
            children: Vec::new(),
        }
    }

    /// Overrides the vertical gap between fields.
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Appends a field or element to the form.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    /// Appends multiple fields or elements to the form.
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.children
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl RenderOnce for Form {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let gap = self.gap.unwrap_or(theme.spacing.md);
        let mut root = div().w_full().flex().flex_col().gap(gap);
        for child in self.children {
            root = root.child(child);
        }
        root
    }
}

/// Shorthand constructor for a vertical [`Form`].
pub fn v_form() -> Form {
    Form::new()
}

/// Shorthand constructor for a [`FormField`].
pub fn field() -> FormField {
    FormField::new()
}
