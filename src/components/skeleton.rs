use gpui::{App, DefiniteLength, IntoElement, Pixels, RenderOnce, Window, div, prelude::*, px};

use crate::theme::{OrbitTheme, rgba_hex};

/// Placeholder bar displayed while content or table rows are loading.
#[derive(IntoElement)]
pub struct Skeleton {
    width: Option<DefiniteLength>,
    height: DefiniteLength,
    radius: Option<Pixels>,
    secondary: bool,
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl Skeleton {
    /// Creates a skeleton placeholder bar with a default `12px` height.
    pub fn new() -> Self {
        Self {
            width: None,
            height: DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(12.0))),
            radius: None,
            secondary: false,
        }
    }

    /// Sets the skeleton width.
    pub fn w(mut self, width: impl Into<DefiniteLength>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Sets the skeleton height.
    pub fn h(mut self, height: impl Into<DefiniteLength>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets an explicit corner radius (defaults to `theme.radius.control`).
    pub fn rounded(mut self, radius: Pixels) -> Self {
        self.radius = Some(radius);
        self
    }

    /// Renders the skeleton as a full circle/pill.
    pub fn circle(mut self) -> Self {
        self.radius = Some(px(9999.0));
        self
    }

    /// Uses a softer, lower-contrast fill suitable for secondary metadata placeholders.
    pub fn secondary(mut self, secondary: bool) -> Self {
        self.secondary = secondary;
        self
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let fill = match (theme.is_dark, self.secondary) {
            (true, false) => rgba_hex(0xffffff, 0.10),
            (true, true) => rgba_hex(0xffffff, 0.06),
            (false, false) => rgba_hex(0x0f172a, 0.10),
            (false, true) => rgba_hex(0x0f172a, 0.06),
        };
        let border = if theme.is_dark {
            rgba_hex(0xffffff, 0.06)
        } else {
            rgba_hex(0x0f172a, 0.05)
        };
        let radius = self.radius.unwrap_or(theme.radius.control);

        let mut bar = div()
            .h(self.height)
            .rounded(radius)
            .bg(fill)
            .border_1()
            .border_color(border)
            .flex_shrink_0();

        bar = match self.width {
            Some(width) => bar.w(width),
            None => bar.w_full(),
        };

        bar
    }
}
