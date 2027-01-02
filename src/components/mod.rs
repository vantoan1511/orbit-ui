pub mod alert;
pub mod badge;
pub mod button;
pub mod checkbox;
pub mod code_editor;
pub mod collapsible;
pub mod command;
pub mod copy_button;
pub mod description_list;
pub mod empty_state;
pub mod form;
pub mod glass;
pub mod hover_highlight;
pub mod input;
pub mod kbd;
pub mod menu;
pub mod overlay;
pub mod pagination;
pub mod popover;
pub mod progress;
pub mod radio;
pub mod scrollbar;
pub mod segmented;
pub mod select;
pub mod setting_row;
pub mod settings;
pub mod skeleton;
pub mod slider;
pub mod spinner;
pub mod split_pane;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod text_view;
pub mod tooltip;

use gpui::{Div, FontWeight, Rgba, SharedString, div, prelude::*, px};

use crate::theme::{OrbitTheme, apply_text_step, rgba_u8};

pub(crate) const TRANSPARENT_RGBA: Rgba = rgba_u8(0, 0, 0, 0.0);

pub(crate) fn render_shortcut_chip(
    shortcut: SharedString,
    fg: Rgba,
    bg: Rgba,
    border: Option<Rgba>,
    theme: &OrbitTheme,
) -> Div {
    let mut chip = apply_text_step(div(), theme.typography.size_3xs)
        .font(theme.typography.mono_font(FontWeight::MEDIUM))
        .text_color(fg)
        .bg(bg)
        .rounded(theme.radius.control)
        .px(theme.spacing.xs)
        .py(px(1.0))
        .flex_shrink_0();

    if let Some(border_color) = border {
        chip = chip.border_1().border_color(border_color);
    }

    chip.child(shortcut)
}
