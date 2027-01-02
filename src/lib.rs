pub mod components;
pub mod motion;
pub mod theme;

pub use components::alert::{
    Alert, AlertCloseHandler, AlertSize, AlertStyle, AlertVariant, resolve_alert_style,
};
pub use components::badge::{
    Badge, BadgeSize, BadgeStyle, BadgeVariant, StatusDot, StatusTone, resolve_badge_style,
    resolve_status_shade,
};
pub use components::button::{
    Button, ButtonClickHandler, ButtonSize, ButtonStyle, ButtonVariant, resolve_button_style,
};
pub use components::checkbox::{
    Checkbox, CheckboxChangeHandler, CheckboxSize, CheckboxStyle, resolve_checkbox_style,
};
pub use components::code_editor::{
    CodeEditor, CodeEditorState, HighlightKind, HighlightSpan, PlainTextHighlighter,
    SyntaxHighlighter, TabSize, Textarea, TextareaState, compute_line_starts,
    find_case_insensitive_matches, resolve_highlight_color,
};
pub use components::collapsible::Collapsible;
pub use components::command::{
    CommandCancelHandler, CommandConfirmHandler, CommandGroup, CommandIndexPath, CommandItem,
    CommandItemRenderer, CommandList, CommandState,
};
pub use components::copy_button::{
    CopyButton, CopyCallback, CopyValueResolver, resolve_copy_payload,
};
pub use components::description_list::{DescriptionItem, DescriptionList};
pub use components::empty_state::EmptyState;
pub use components::form::{Form, FormField, field, v_form};
pub use components::glass::GlassSurface;
pub use components::hover_highlight::{HoverHighlightGroup, HoverHighlightGroupState};
pub use components::input::{
    Input, InputClearHandler, InputEvent, InputSize, InputState, InputStyle, NumberInput,
    NumberInputEvent, SearchInput, StepAction, TextInputState, clear_input, create_input_state,
    focus_input, input_focus_handle, resolve_input_style,
};
pub use components::kbd::{Kbd, format_keystroke_parts};
pub use components::menu::{
    MenuClickHandler, MenuElementBuilder, MenuEntry, MenuItem, PopupMenu,
};
pub use components::overlay::{
    CancelOverlay, ConfirmOverlay, OverlayLayer, OverlayRoot, OverlayState, OverlayWindowExt,
    dialog::{
        AlertDialog, AlertDialogBuilder, Dialog, DialogBuilder, DialogCloseHandler,
        DialogDecisionHandler, DialogFooter, DialogHeader, DialogTitle,
    },
    sheet::{Sheet, SheetBuilder, SheetCloseHandler, SheetSide},
    toast::{DEFAULT_TOAST_DURATION, Toast, ToastSnapshot, ToastVariant},
};
pub use components::pagination::{
    Pagination, PaginationClickHandler, PaginationSlot, resolve_pagination_slots,
};
pub use components::popover::{
    DropdownMenu, DropdownMenuBuilder, Popover, PopoverContentBuilder, PopoverOpenChangeHandler,
    PopoverState, resolve_popover_anchor_position, resolve_popover_motion_offset,
};
pub use components::progress::{ProgressBar, ProgressRing, ProgressSize, clamp_progress_percent};
pub use components::radio::{Radio, RadioChangeHandler, RadioGroup, RadioGroupAxis};
pub use components::scrollbar::{
    ScrollableHandle, Scrollbar, ScrollbarAxis, compute_scrollbar_thumb,
    scroll_offset_from_thumb_origin,
};
pub use components::segmented::{SegmentOption, SegmentSelectHandler, SegmentedControl};
pub use components::select::{Select, SelectEvent, SelectState};
pub use components::setting_row::SettingRow;
pub use components::settings::{
    NumberFieldOptions, SettingsDefaultValue, SettingsElementDecorator, SettingsField,
    SettingsGroup, SettingsItem, SettingsLayout, SettingsPage, SettingsRenderOptions,
};
pub use components::skeleton::Skeleton;
pub use components::slider::{
    Slider, SliderChangeHandler, SliderVariant, normalize_slider_position,
};
pub use components::spinner::{Spinner, SpinnerSize};
pub use components::split_pane::{
    SplitAxis, SplitPane, SplitPanel, h_split, normalize_split_ratios,
    resize_adjacent_split_ratios, split_panel, v_split,
};
pub use components::switch::{Switch, SwitchToggleHandler};
pub use components::table::{
    Column, ColumnFixed, ColumnSort, DataTable, TableDelegate, TableEvent, TableState,
};
pub use components::tabs::{
    TabItem, TabSelectHandler, TabStyle, TabVariant, Tabs, resolve_tab_style,
};
pub use components::text_view::{
    InlineSpan, MarkdownBlock, TextView, parse_inline_spans, parse_markdown_blocks,
    plain_text_from_blocks,
};
pub use components::tooltip::{Tooltip, tooltip_view};
pub use motion::{
    HoverHighlight, HoverHighlightPhase, HoverHighlightRect, MotionClock, MotionConfig,
    MotionPreference, MotionSpeed, OverlayPhase, OverlayTransition, SpringCharacter, SpringConfig,
    SpringValue, lerp, lerp_rgba,
};
pub use theme::{
    AccentTokens, BorderTokens, BorderWidthTokens, DEFAULT_UI_FONT_FAMILY, GlassBackgroundMode,
    GlassBorderStyle, GlassConfig, GlassOuterShadow, GlassSurfaceStyle, GlassTier, GlassTokens,
    OrbitTheme, OuterShadowRing, RadiusTokens, SemanticShade, SemanticTokens, SpacingTokens,
    SurfaceTokens, TextTokens, ThemeMode, TypographyScaleStep, TypographyTokens, WallpaperBackdrop,
    WallpaperViewportRect, apply_text_step, build_wallpaper_backdrop_from_bytes,
    compute_outer_shadow_rings, compute_wallpaper_viewport_rect, detect_image_format,
    ensure_default_fonts_registered, load_system_wallpaper_backdrop,
    load_wallpaper_backdrop_from_path, paint_outer_glass_shadow, resolve_accent_tokens_from_hex,
    resolve_glass_surface_style, resolve_glass_tokens, resolve_glass_window_tint,
    resolve_on_accent_color, resolve_overlay_scrim, rgb_hex, rgba_hex, rgba_u8, system_wallpaper_path, tabular_features,
    wallpaper_viewport_rect_for_window,
};

/// Registers the bundled Inter Variable font (when missing from the runtime), binds overlay
/// dismissal shortcuts, and initializes the default `OrbitTheme` global on `cx` if not already set.
pub fn init(cx: &mut gpui::App) {
    cx.bind_keys([gpui::KeyBinding::new(
        "escape",
        CancelOverlay,
        Some("OrbitOverlay"),
    )]);

    let resolved_ui_family = match ensure_default_fonts_registered(cx.text_system()) {
        Ok((family, _registered_bundled)) => Some(family),
        Err(err) => {
            eprintln!("orbit-ui: failed to register bundled {DEFAULT_UI_FONT_FAMILY} font: {err}");
            None
        }
    };

    if !cx.has_global::<OrbitTheme>() {
        let mut theme = OrbitTheme::default();
        if let Some(family) = resolved_ui_family {
            theme.typography.ui_family = family;
        }
        cx.set_global(theme);
    }
}

/// Replaces the active `OrbitTheme` global on `cx`.
pub fn set_theme(theme: OrbitTheme, cx: &mut gpui::App) {
    cx.set_global(theme);
}

#[cfg(test)]
#[path = "tests/cargo_isolation.rs"]
mod cargo_isolation_tests;

#[cfg(test)]
#[path = "tests/primitives.rs"]
mod primitives_tests;

#[cfg(test)]
#[path = "tests/phase2_interactive.rs"]
mod phase2_interactive_tests;

#[cfg(test)]
#[path = "tests/phase3_overlays_settings.rs"]
mod phase3_overlays_settings_tests;

#[cfg(test)]
#[path = "tests/phase4_table_split_scroll.rs"]
mod phase4_table_split_scroll_tests;

#[cfg(test)]
#[path = "tests/phase5_editor_forms.rs"]
mod phase5_editor_forms_tests;
