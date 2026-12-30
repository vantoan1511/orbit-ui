use std::rc::Rc;

use gpui::{AnyElement, App, FontWeight, ScrollHandle, SharedString, Window, div, prelude::*, px};
use orbit_ui::{
    Button, ButtonSize, ButtonVariant, DEFAULT_UI_FONT_FAMILY, GlassBackgroundMode,
    GlassBorderStyle, GlassConfig, GlassSurface, GlassTier, MotionConfig, MotionPreference,
    MotionSpeed, OrbitTheme, SegmentOption, SegmentedControl, SettingRow, Slider, SliderVariant,
    SpringCharacter, ThemeMode, apply_text_step, rgb_hex, rgba_hex,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavePowerMode {
    System,
    Always,
    Never,
}

impl SavePowerMode {
    pub const ALL: [Self; 3] = [Self::System, Self::Always, Self::Never];

    pub const fn label(self) -> &'static str {
        match self {
            Self::System => "Like Windows",
            Self::Always => "Always",
            Self::Never => "Never",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypefaceOption {
    LikeWindows,
    InterVariable,
    SegoeUi,
    GeistMono,
}

impl TypefaceOption {
    pub const ALL: [Self; 4] = [
        Self::LikeWindows,
        Self::InterVariable,
        Self::SegoeUi,
        Self::GeistMono,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::LikeWindows => "Like Windows",
            Self::InterVariable => "Inter Variable",
            Self::SegoeUi => "Segoe UI",
            Self::GeistMono => "Geist Mono",
        }
    }

    pub const fn font_family(self) -> &'static str {
        match self {
            Self::LikeWindows | Self::InterVariable => DEFAULT_UI_FONT_FAMILY,
            Self::SegoeUi => "Segoe UI",
            Self::GeistMono => "Geist Mono",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccentChoice {
    pub id: &'static str,
    pub badge: Option<&'static str>,
    pub hex: u32,
}

pub const ACCENT_CHOICES: [AccentChoice; 11] = [
    AccentChoice { id: "auto", badge: Some("A"), hex: 0x749bff },
    AccentChoice { id: "windows", badge: Some("W"), hex: 0xa66bb5 },
    AccentChoice { id: "blue", badge: None, hex: 0x749bff },
    AccentChoice { id: "lavender", badge: None, hex: 0xa88bff },
    AccentChoice { id: "pink", badge: None, hex: 0xf46eb0 },
    AccentChoice { id: "coral", badge: None, hex: 0xf66a70 },
    AccentChoice { id: "orange", badge: None, hex: 0xf59342 },
    AccentChoice { id: "yellow", badge: None, hex: 0xf9ce34 },
    AccentChoice { id: "mint", badge: None, hex: 0x4ce07c },
    AccentChoice { id: "teal", badge: None, hex: 0x36d4b8 },
    AccentChoice { id: "white", badge: None, hex: 0xffffff },
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppearanceSettings {
    pub theme_mode: ThemeMode,
    pub background: GlassBackgroundMode,
    pub glass: GlassConfig,
    pub save_power: SavePowerMode,
    pub accent_index: usize,
    pub typeface: TypefaceOption,
    pub motion: MotionConfig,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Dark,
            background: GlassBackgroundMode::Wallpaper,
            glass: GlassConfig {
                tint: 0.16,
                shadows: 0.40,
                round_corners: 0.50,
                border: GlassBorderStyle::Normal,
            },
            save_power: SavePowerMode::System,
            accent_index: 0,
            typeface: TypefaceOption::LikeWindows,
            motion: MotionConfig {
                animations: MotionPreference::System,
                character: SpringCharacter::Springy,
                speed: MotionSpeed::Normal,
            },
        }
    }
}

impl AppearanceSettings {
    pub fn effective_background(&self) -> GlassBackgroundMode {
        if self.save_power == SavePowerMode::Always && self.background == GlassBackgroundMode::Live {
            GlassBackgroundMode::Wallpaper
        } else {
            self.background
        }
    }

    pub fn effective_accent_hex(&self, wallpaper_accent: Option<u32>) -> u32 {
        if self.accent_index == 0 {
            wallpaper_accent.unwrap_or(ACCENT_CHOICES[0].hex)
        } else {
            ACCENT_CHOICES
                .get(self.accent_index)
                .map_or(ACCENT_CHOICES[0].hex, |c| c.hex)
        }
    }

    pub fn apply_preset(&mut self, preset: &str) {
        match preset {
            "crystal" => {
                self.background = GlassBackgroundMode::Wallpaper;
                self.glass = GlassConfig {
                    tint: 0.05,
                    shadows: 0.45,
                    round_corners: 0.65,
                    border: GlassBorderStyle::Off,
                };
            }
            "flat" => {
                self.background = GlassBackgroundMode::Solid;
                self.glass = GlassConfig::flat();
            }
            _ => {
                self.background = GlassBackgroundMode::Wallpaper;
                self.glass = Self::default().glass;
            }
        }
    }

    pub fn active_preset_id(&self) -> &'static str {
        if self.background == GlassBackgroundMode::Solid && self.glass.shadows <= 0.01 {
            "flat"
        } else if self.glass.tint <= 0.08 && self.glass.border == GlassBorderStyle::Off {
            "crystal"
        } else {
            "smooth"
        }
    }
}

pub type SettingsMutator = Rc<dyn Fn(&mut AppearanceSettings, &mut Window, &mut App)>;
pub type AppearanceAction = Rc<dyn Fn(&mut Window, &mut App)>;

pub struct AppearanceCallbacks {
    pub mutate: SettingsMutator,
    pub toggle_typeface_menu: AppearanceAction,
    pub close: AppearanceAction,
    pub reset: AppearanceAction,
}

pub fn render_appearance_panel(
    settings: AppearanceSettings,
    wallpaper_accent: Option<u32>,
    typeface_menu_open: bool,
    scroll: &ScrollHandle,
    callbacks: AppearanceCallbacks,
    theme: &OrbitTheme,
) -> AnyElement {
    let shadows_pct = format!("{}%", (settings.glass.shadows * 100.0).round() as u32);
    let corners_pct = format!("{}%", (settings.glass.round_corners * 100.0).round() as u32);
    let mutate = callbacks.mutate;

    let mut swatch_row = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .flex_shrink_0();

    for (idx, choice) in ACCENT_CHOICES.iter().enumerate() {
        let selected = settings.accent_index == idx;
        let swatch_hex = if idx == 0 {
            wallpaper_accent.unwrap_or(choice.hex)
        } else {
            choice.hex
        };
        let fill = rgb_hex(swatch_hex);
        let ring_color = if theme.is_dark {
            rgba_hex(0xffffff, 0.92)
        } else {
            rgba_hex(0x0f172a, 0.85)
        };
        let badge_fg = rgb_hex(0x0d1220);
        let selector_id = format!("gallery-accent-{}", choice.id);
        let m = Rc::clone(&mutate);

        let mut dot = div()
            .id(SharedString::from(selector_id.clone()))
            .debug_selector(move || selector_id.clone())
            .w(px(24.0))
            .h(px(24.0))
            .rounded(theme.radius.pill)
            .bg(fill)
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .on_click(move |_ev, w, cx| {
                m(&mut AppearanceSettings { accent_index: idx, ..settings }, w, cx);
            });

        if let Some(letter) = choice.badge {
            dot = dot.child(
                apply_text_step(div(), theme.typography.size_3xs)
                    .font(theme.typography.ui_font(FontWeight::BOLD))
                    .text_color(badge_fg)
                    .child(letter),
            );
        }

        let wrapped = if selected {
            div()
                .p(px(2.0))
                .rounded(theme.radius.pill)
                .border_2()
                .border_color(ring_color)
                .child(dot)
        } else {
            div().p(px(2.0)).child(dot)
        };
        swatch_row = swatch_row.child(wrapped);
    }

    let typeface_label = format!(
        "{}  {}",
        settings.typeface.label(),
        if typeface_menu_open { "▴" } else { "▾" }
    );
    let on_toggle_tf = callbacks.toggle_typeface_menu;
    let typeface_trigger = Button::new("gallery-typeface-trigger", typeface_label)
        .variant(ButtonVariant::Secondary)
        .size(ButtonSize::Sm)
        .on_click(move |_ev, w, cx| on_toggle_tf(w, cx));

    let theme_id = match settings.theme_mode {
        ThemeMode::Dark => "Dark",
        ThemeMode::Light => "Light",
        ThemeMode::System => "Like Windows",
    };
    let background_id = match settings.background {
        GlassBackgroundMode::Live => "Live",
        GlassBackgroundMode::Wallpaper => "Wallpaper",
        GlassBackgroundMode::Solid => "Solid",
    };
    let border_id = match settings.glass.border {
        GlassBorderStyle::Off => "Off",
        GlassBorderStyle::Normal => "Normal",
        GlassBorderStyle::Clearer => "Clearer",
    };
    let animations_id = match settings.motion.animations {
        MotionPreference::System => "Like Windows",
        MotionPreference::On => "On",
        MotionPreference::Off => "Off",
    };
    let character_id = match settings.motion.character {
        SpringCharacter::Springy => "Springy",
        SpringCharacter::Calm => "Calm",
    };
    let speed_id = match settings.motion.speed {
        MotionSpeed::Relaxed => "Relaxed",
        MotionSpeed::Normal => "Normal",
        MotionSpeed::Snappy => "Snappy",
    };

    let mut list = div()
        .id("gallery-appearance-scroll")
        .flex_1()
        .min_h_0()
        .w_full()
        .overflow_y_scroll()
        .track_scroll(scroll)
        .px(px(14.0))
        .py(px(8.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(section_label("Style Preset", theme))
        .child(
            SettingRow::new("Preset")
                .subtitle("Same configurable glass engine — from vivid wallpaper glass to flat opaque")
                .control(
                    SegmentedControl::new(
                        "gallery-seg-preset",
                        settings.active_preset_id(),
                        [
                            SegmentOption::new("smooth", "Smooth Glass"),
                            SegmentOption::new("crystal", "Crystal"),
                            SegmentOption::new("flat", "Flat Solid"),
                        ],
                    )
                    .on_select({
                        let m = Rc::clone(&mutate);
                        move |id: &SharedString, w, cx| {
                            let mut next = settings;
                            next.apply_preset(id.as_ref());
                            m(&mut next, w, cx);
                        }
                    }),
                ),
        )
        .child(section_label("Glass", theme))
        .child(
            SettingRow::new("Theme").control(
                SegmentedControl::new(
                    "gallery-seg-theme",
                    theme_id,
                    [
                        SegmentOption::new("Dark", "Dark"),
                        SegmentOption::new("Light", "Light"),
                        SegmentOption::new("Like Windows", "Like Windows"),
                    ],
                )
                .on_select({
                    let m = Rc::clone(&mutate);
                    move |id: &SharedString, w, cx| {
                        let mut next = settings;
                        next.theme_mode = match id.as_ref() {
                            "Dark" => ThemeMode::Dark,
                            "Light" => ThemeMode::Light,
                            _ => ThemeMode::System,
                        };
                        m(&mut next, w, cx);
                    }
                }),
            ),
        )
        .child(
            SettingRow::new("Background")
                .subtitle("Live blurs what is behind; wallpaper costs less")
                .control(
                    SegmentedControl::new(
                        "gallery-seg-background",
                        background_id,
                        [
                            SegmentOption::new("Live", "Live"),
                            SegmentOption::new("Wallpaper", "Wallpaper"),
                            SegmentOption::new("Solid", "Solid"),
                        ],
                    )
                    .on_select({
                        let m = Rc::clone(&mutate);
                        move |id: &SharedString, w, cx| {
                            let mut next = settings;
                            next.background = match id.as_ref() {
                                "Wallpaper" => GlassBackgroundMode::Wallpaper,
                                "Solid" => GlassBackgroundMode::Solid,
                                _ => GlassBackgroundMode::Live,
                            };
                            m(&mut next, w, cx);
                        }
                    }),
                ),
        )
        .child(
            SettingRow::new("Tint")
                .subtitle("How strongly the glass is coloured")
                .control(
                    Slider::new("gallery-slider-tint", settings.glass.tint)
                        .variant(SliderVariant::Knob)
                        .width(px(236.0))
                        .on_change({
                            let m = Rc::clone(&mutate);
                            move |&v, w, cx| {
                                let mut next = settings;
                                next.glass.tint = v;
                                m(&mut next, w, cx);
                            }
                        }),
                ),
        )
        .child(
            SettingRow::new("Shadows").control(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(16.0))
                    .child(
                        Slider::new("gallery-slider-shadows", settings.glass.shadows)
                            .variant(SliderVariant::Capsule)
                            .width(px(150.0))
                            .on_change({
                                let m = Rc::clone(&mutate);
                                move |&v, w, cx| {
                                    let mut next = settings;
                                    next.glass.shadows = v;
                                    m(&mut next, w, cx);
                                }
                            }),
                    )
                    .child(percent_readout(shadows_pct, theme)),
            ),
        )
        .child(
            SettingRow::new("Round corners").control(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(16.0))
                    .child(
                        Slider::new("gallery-slider-corners", settings.glass.round_corners)
                            .variant(SliderVariant::Capsule)
                            .width(px(150.0))
                            .on_change({
                                let m = Rc::clone(&mutate);
                                move |&v, w, cx| {
                                    let mut next = settings;
                                    next.glass.round_corners = v;
                                    m(&mut next, w, cx);
                                }
                            }),
                    )
                    .child(percent_readout(corners_pct, theme)),
            ),
        )
        .child(
            SettingRow::new("Border").control(
                SegmentedControl::new(
                    "gallery-seg-border",
                    border_id,
                    [
                        SegmentOption::new("Off", "Off"),
                        SegmentOption::new("Normal", "Normal"),
                        SegmentOption::new("Clearer", "Clearer"),
                    ],
                )
                .on_select({
                    let m = Rc::clone(&mutate);
                    move |id: &SharedString, w, cx| {
                        let mut next = settings;
                        next.glass.border = match id.as_ref() {
                            "Normal" => GlassBorderStyle::Normal,
                            "Clearer" => GlassBorderStyle::Clearer,
                            _ => GlassBorderStyle::Off,
                        };
                        m(&mut next, w, cx);
                    }
                }),
            ),
        )
        .child(
            SettingRow::new("Save power")
                .subtitle("Calmer, with the wallpaper as glass")
                .control(
                    SegmentedControl::new(
                        "gallery-seg-save-power",
                        settings.save_power.label(),
                        SavePowerMode::ALL
                            .into_iter()
                            .map(|m| SegmentOption::new(m.label(), m.label())),
                    )
                    .on_select({
                        let m = Rc::clone(&mutate);
                        move |id: &SharedString, w, cx| {
                            let mut next = settings;
                            next.save_power = match id.as_ref() {
                                "Always" => SavePowerMode::Always,
                                "Never" => SavePowerMode::Never,
                                _ => SavePowerMode::System,
                            };
                            m(&mut next, w, cx);
                        }
                    }),
                ),
        )
        .child(
            SettingRow::new("Accent")
                .subtitle("Automatic follows the wallpaper")
                .control(swatch_row),
        )
        .child(SettingRow::new("Typeface").control(typeface_trigger));

    if typeface_menu_open {
        let mut choices_bar = GlassSurface::with_tier(GlassTier::Subtle)
            .w_full()
            .px(px(14.0))
            .py(px(8.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_end()
            .gap(px(6.0));
        for option in TypefaceOption::ALL {
            let active = settings.typeface == option;
            let m = Rc::clone(&mutate);
            choices_bar = choices_bar.child(
                Button::new(
                    SharedString::from(format!("gallery-tf-{}", option.label())),
                    option.label(),
                )
                .variant(if active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Sm)
                .on_click(move |_ev, w, cx| {
                    let mut next = settings;
                    next.typeface = option;
                    m(&mut next, w, cx);
                }),
            );
        }
        list = list.child(choices_bar);
    }

    let on_reset = callbacks.reset;
    let on_close = callbacks.close;

    list = list
        .child(section_label("Motion", theme))
        .child(
            SettingRow::new("Animations").control(
                SegmentedControl::new(
                    "gallery-seg-animations",
                    animations_id,
                    [
                        SegmentOption::new("Like Windows", "Like Windows"),
                        SegmentOption::new("On", "On"),
                        SegmentOption::new("Off", "Off"),
                    ],
                )
                .on_select({
                    let m = Rc::clone(&mutate);
                    move |id: &SharedString, w, cx| {
                        let mut next = settings;
                        next.motion.animations = match id.as_ref() {
                            "On" => MotionPreference::On,
                            "Off" => MotionPreference::Off,
                            _ => MotionPreference::System,
                        };
                        m(&mut next, w, cx);
                    }
                }),
            ),
        )
        .child(
            SettingRow::new("Character").control(
                SegmentedControl::new(
                    "gallery-seg-character",
                    character_id,
                    [
                        SegmentOption::new("Springy", "Springy"),
                        SegmentOption::new("Calm", "Calm"),
                    ],
                )
                .on_select({
                    let m = Rc::clone(&mutate);
                    move |id: &SharedString, w, cx| {
                        let mut next = settings;
                        next.motion.character = match id.as_ref() {
                            "Calm" => SpringCharacter::Calm,
                            _ => SpringCharacter::Springy,
                        };
                        m(&mut next, w, cx);
                    }
                }),
            ),
        )
        .child(
            SettingRow::new("Speed").control(
                SegmentedControl::new(
                    "gallery-seg-speed",
                    speed_id,
                    [
                        SegmentOption::new("Relaxed", "Relaxed"),
                        SegmentOption::new("Normal", "Normal"),
                        SegmentOption::new("Snappy", "Snappy"),
                    ],
                )
                .on_select({
                    let m = Rc::clone(&mutate);
                    move |id: &SharedString, w, cx| {
                        let mut next = settings;
                        next.motion.speed = match id.as_ref() {
                            "Relaxed" => MotionSpeed::Relaxed,
                            "Snappy" => MotionSpeed::Snappy,
                            _ => MotionSpeed::Normal,
                        };
                        m(&mut next, w, cx);
                    }
                }),
            ),
        )
        .child(
            SettingRow::new("Reset this page")
                .subtitle("Restores default glass optics, accent, and spring physics")
                .control(
                    div()
                        .debug_selector(|| "gallery-appearance-reset".to_string())
                        .child(
                            Button::new("gallery-appearance-reset-btn", "Reset")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_click(move |_ev, w, cx| on_reset(w, cx)),
                        ),
                ),
        );

    let close_hover = if theme.is_dark {
        rgba_hex(0xffffff, 0.10)
    } else {
        rgba_hex(0x0f172a, 0.08)
    };

    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .px(px(28.0))
        .py(px(18.0))
        .child(
            div()
                .w_full()
                .max_w(px(760.0))
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .w_full()
                        .px(px(14.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            apply_text_step(div(), theme.typography.size_xl)
                                .font(theme.typography.ui_font(FontWeight::BOLD))
                                .text_color(theme.text.primary)
                                .child("Appearance"),
                        )
                        .child(
                            div()
                                .id("gallery-appearance-close")
                                .debug_selector(|| "gallery-appearance-close".to_string())
                                .w(px(28.0))
                                .h(px(28.0))
                                .rounded(theme.control_radius())
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .text_color(theme.text.secondary)
                                .hover(move |s| s.bg(close_hover))
                                .on_click(move |_ev, w, cx| on_close(w, cx))
                                .child("×"),
                        ),
                )
                .child(list),
        )
        .into_any_element()
}

fn section_label(text: &'static str, theme: &OrbitTheme) -> AnyElement {
    apply_text_step(div(), theme.typography.size_xs)
        .px(px(6.0))
        .pt(px(6.0))
        .font(theme.typography.ui_font(FontWeight::MEDIUM))
        .text_color(theme.text.secondary)
        .child(text)
        .into_any_element()
}

fn percent_readout(value: String, theme: &OrbitTheme) -> AnyElement {
    apply_text_step(div(), theme.typography.size_xs)
        .w(px(38.0))
        .text_right()
        .font(theme.typography.mono_font(FontWeight::MEDIUM))
        .text_color(theme.text.primary)
        .child(value)
        .into_any_element()
}
