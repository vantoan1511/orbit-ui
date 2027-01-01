use gpui::{AnyElement, App, IntoElement, Pixels, RenderOnce, Window, div, prelude::*, px};

/// Simple controlled collapsible section that renders its header trigger and conditionally
/// mounts its content body when `open` is `true`.
#[derive(IntoElement)]
pub struct Collapsible {
    open: bool,
    gap: Pixels,
    header_children: Vec<AnyElement>,
    content: Option<AnyElement>,
}

impl Default for Collapsible {
    fn default() -> Self {
        Self::new()
    }
}

impl Collapsible {
    /// Creates a closed [`Collapsible`] container.
    pub fn new() -> Self {
        Self {
            open: false,
            gap: px(8.0),
            header_children: Vec::new(),
            content: None,
        }
    }

    /// Sets whether the collapsible body is expanded.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets the vertical gap between the header trigger and expanded body.
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.gap = gap;
        self
    }

    /// Appends a header / trigger child that is always rendered.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.header_children.push(child.into_any_element());
        self
    }

    /// Sets the expandable body element rendered only when `open` is `true`.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

impl RenderOnce for Collapsible {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut root = div().w_full().flex().flex_col().gap(self.gap);
        for child in self.header_children {
            root = root.child(child);
        }
        if self.open
            && let Some(content) = self.content
        {
            root = root.child(content);
        }
        root
    }
}
