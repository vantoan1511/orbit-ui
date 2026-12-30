use std::rc::Rc;

use gpui::{
    App, BoxShadow, ElementId, Hsla, IntoElement, RenderOnce, Window, div, prelude::*, px,
};

use crate::motion::{lerp, lerp_rgba};
use crate::theme::{OrbitTheme, rgba_hex, rgba_u8};

/// Callback invoked when a [`Switch`] is toggled, receiving the new checked state.
pub type SwitchToggleHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Pill toggle switch styled via [`OrbitTheme`] with optional spring-driven thumb progress.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    progress: Option<f32>,
    disabled: bool,
    on_toggle: Option<SwitchToggleHandler>,
}

impl Switch {
    /// Creates a pill toggle switch with `id` and initial `checked` state.
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            progress: None,
            disabled: false,
            on_toggle: None,
        }
    }

    /// Supplies a spring-driven normalized progress (`0.0` = off, `1.0` = on) for smooth thumb glide.
    pub fn progress(mut self, progress: f32) -> Self {
        if progress.is_finite() {
            self.progress = Some(progress);
        }
        self
    }

    /// Disables pointer interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a toggle callback invoked with `!checked` on click.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx);
        let t = self
            .progress
            .unwrap_or(if self.checked { 1.0 } else { 0.0 });
        let t_color = t.clamp(0.0, 1.0);

        let track_off = if theme.is_dark {
            rgba_hex(0xffffff, 0.14)
        } else {
            rgba_hex(0x0f172a, 0.15)
        };
        let track_bg = lerp_rgba(track_off, theme.accent.accent, t_color);
        let knob_color = if t_color > 0.45 {
            theme.text.on_accent
        } else if theme.is_dark {
            rgba_hex(0x0b0e14, 0.88)
        } else {
            rgba_hex(0xffffff, 0.96)
        };

        // 48x26 pill track with 18px knob travelling between x=4 and x=26.
        let knob_left = lerp(4.0, 26.0, t).clamp(2.0, 28.0);
        let knob_shadow: Hsla = rgba_u8(0, 0, 0, 0.28).into();

        let mut el = div()
            .id(self.id)
            .relative()
            .w(px(48.0))
            .h(px(26.0))
            .rounded(theme.radius.pill)
            .bg(track_bg)
            .border_1()
            .border_color(if theme.is_dark {
                rgba_hex(0xffffff, 0.08)
            } else {
                rgba_hex(0x0f172a, 0.08)
            })
            .flex_shrink_0()
            .child(
                div()
                    .absolute()
                    .top(px(3.0))
                    .left(px(knob_left))
                    .w(px(18.0))
                    .h(px(18.0))
                    .rounded(theme.radius.pill)
                    .bg(knob_color)
                    .shadow(vec![
                        BoxShadow::new(px(0.0), px(1.0), knob_shadow).blur_radius(px(3.0)),
                    ]),
            );

        if self.disabled {
            el = el.opacity(0.45).cursor_default();
        } else {
            el = el.cursor_pointer();
            if let Some(handler) = self.on_toggle {
                let next = !self.checked;
                el = el.on_click(move |_ev, window, cx| handler(&next, window, cx));
            }
        }

        el
    }
}
