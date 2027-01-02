use std::rc::Rc;

use gpui::{AnyElement, App, FontWeight, SharedString, Window, div, prelude::*, px};
use orbit_ui::{
    Badge, Button, ButtonSize, ButtonVariant, CommandGroup, CommandItem, CommandList, GlassSurface,
    GlassTier, HoverHighlightGroup, MotionPreference, MotionSpeed, OrbitTheme, SegmentOption,
    SegmentedControl, SettingRow, Slider, SliderVariant, SpringCharacter, StatusTone, Switch,
    apply_text_step, lerp, rgba_hex,
};

use crate::pages::{FloatValueHandler, PageContext};
use crate::snippets::render_usage_section;

pub fn render_glass(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let accent = theme.accent.accent;

    let hero = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.md)
        .child(
            GlassSurface::with_tier(GlassTier::Subtle)
                .px(px(16.0))
                .py(px(12.0))
                .child(tier_tile("Subtle", "Setting rows & recessed wells", theme)),
        )
        .child(
            GlassSurface::with_tier(GlassTier::Floating)
                .px(px(16.0))
                .py(px(12.0))
                .child(tier_tile("Floating", "Primary cards & panels", theme)),
        )
        .child(
            GlassSurface::with_tier(GlassTier::Elevated)
                .px(px(16.0))
                .py(px(12.0))
                .child(tier_tile("Elevated", "Overlays, tooltips & docks", theme)),
        )
        .child(
            GlassSurface::with_tier(GlassTier::Pill)
                .px(px(18.0))
                .py(px(10.0))
                .child(
                    apply_text_step(div(), theme.typography.size_xs)
                        .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                        .text_color(theme.text.primary)
                        .child("GlassTier::Pill"),
                ),
        )
        .into_any_element();

    let tiers = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(theme.spacing.md)
        .child(
            GlassSurface::with_tier(GlassTier::Subtle)
                .w(px(180.0))
                .p(px(14.0))
                .child(tier_tile("Subtle", "Gentle outer halo", theme)),
        )
        .child(
            GlassSurface::with_tier(GlassTier::Floating)
                .w(px(180.0))
                .p(px(14.0))
                .child(tier_tile("Floating", "Balanced elevation", theme)),
        )
        .child(
            GlassSurface::with_tier(GlassTier::Elevated)
                .w(px(180.0))
                .p(px(14.0))
                .child(tier_tile("Elevated", "Deep outer halo", theme)),
        )
        .into_any_element();

    let lift_and_tint = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(theme.spacing.md)
        .child(
            GlassSurface::with_tier(GlassTier::Floating)
                .lift(0.0)
                .w(px(210.0))
                .p(px(14.0))
                .child(tier_tile("Rest (lift = 0.0)", "Default optical state", theme)),
        )
        .child(
            GlassSurface::with_tier(GlassTier::Floating)
                .lift(1.0)
                .w(px(210.0))
                .p(px(14.0))
                .child(tier_tile("Lifted (lift = 1.0)", "Hover specular & halo", theme)),
        )
        .child(
            GlassSurface::with_tier(GlassTier::Floating)
                .lift(0.6)
                .accent_tint(accent)
                .w(px(210.0))
                .p(px(14.0))
                .child(tier_tile("Accent Tinted", "Blends active theme accent", theme)),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "glass-hero",
            "GlassSurface::with_tier(GlassTier::Floating)\n    .p(px(16.0))\n    .child(\"Frosted Card\")",
            hero,
        ),
        render_usage_section(
            "glass-import",
            "use orbit_ui::{GlassConfig, GlassSurface, GlassTier};",
            "glass-basic",
            "GlassSurface::with_tier(GlassTier::Floating)\n    .lift(hover_spring.value())\n    .p(px(16.0))\n    .child(content)",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Elevation Tiers",
            Some("All tiers render outer-only halo shadows with zero darkening inside the translucent fill."),
            "glass-tiers",
            "GlassSurface::with_tier(GlassTier::Subtle)\nGlassSurface::with_tier(GlassTier::Floating)\nGlassSurface::with_tier(GlassTier::Elevated)",
            tiers,
        ),
        pctx.example_section(
            "Spring Lift & Accent Tint",
            Some("Drive `.lift(0.0..=1.0)` from a `SpringValue` and optionally blend `.accent_tint(Rgba)`."),
            "glass-lift-tint",
            "GlassSurface::with_tier(GlassTier::Floating)\n    .lift(1.0)\n    .accent_tint(theme.accent.accent)",
            lift_and_tint,
        ),
    ]
}

pub fn render_motion(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let pos = pctx.demos.motion_lab_value;
    let vel = pctx.demos.motion_lab_velocity;
    let target = pctx.demos.motion_lab_target;
    let on_target = Rc::clone(&pctx.callbacks.on_motion_target);
    let on_impulse = Rc::clone(&pctx.callbacks.on_motion_impulse);

    let track_w = 460.0_f32;
    let orb_size = 38.0_f32;
    let orb_x = lerp(8.0, track_w - orb_size - 8.0, pos).clamp(0.0, track_w - orb_size);
    let track_bg = if theme.is_dark {
        rgba_hex(0xffffff, 0.07)
    } else {
        rgba_hex(0x0f172a, 0.07)
    };

    let playground = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.md)
        .child(
            div()
                .w(px(track_w))
                .h(px(58.0))
                .rounded(theme.pill_radius())
                .bg(track_bg)
                .border_1()
                .border_color(theme.control_border())
                .relative()
                .flex()
                .items_center()
                .child(
                    div()
                        .absolute()
                        .left(px(orb_x))
                        .w(px(orb_size))
                        .h(px(orb_size))
                        .rounded(theme.radius.pill)
                        .bg(theme.accent.accent),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(theme.spacing.sm)
                .child(motion_target_btn("0%", 0.0, target, Rc::clone(&on_target)))
                .child(motion_target_btn("35%", 0.35, target, Rc::clone(&on_target)))
                .child(motion_target_btn("70%", 0.70, target, Rc::clone(&on_target)))
                .child(motion_target_btn("100%", 1.0, target, on_target))
                .child(
                    Button::new("motion-lab-impulse", "Impulse +6")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .on_click(move |_e, w, cx| on_impulse(w, cx)),
                )
                .child(
                    Badge::new(format!("x {:.2}  v {:+.1}", pos, vel))
                        .tone(StatusTone::Info)
                        .tabular(true),
                ),
        )
        .into_any_element();

    let presets = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap(theme.spacing.sm)
        .child(Badge::new("SpringConfig::SNAPPY — stiffness 520 · damping 34").tone(StatusTone::Info))
        .child(Badge::new("SpringConfig::SMOOTH — stiffness 320 · damping 28").tone(StatusTone::Success))
        .child(Badge::new("SpringConfig::BOUNCY — stiffness 400 · damping 20").tone(StatusTone::Warning))
        .child(Badge::new("SpringConfig::GENTLE — stiffness 180 · damping 22").tone(StatusTone::Neutral))
        .into_any_element();

    vec![
        pctx.showcase_card(
            "motion-hero",
            "let mut spring = SpringValue::new(0.0, motion_cfg.resolve_spring());\nspring.set_target(1.0);\nclock.tick(&mut [&mut spring], window, cx);",
            playground,
        ),
        render_usage_section(
            "motion-import",
            "use orbit_ui::{MotionClock, MotionConfig, SpringConfig, SpringValue};",
            "motion-basic",
            "let mut clock = MotionClock::new();\nlet mut lift = SpringValue::new(0.0, SpringConfig::SNAPPY);\nlift.set_target(1.0);\nclock.tick(&mut [&mut lift], window, cx);",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Spring Presets",
            Some("Switch Character (Springy / Calm) and Speed (Relaxed / Normal / Snappy) inside Appearance to tune live physics."),
            "motion-presets",
            "let cfg = MotionConfig {\n    animations: MotionPreference::System,\n    character: SpringCharacter::Springy,\n    speed: MotionSpeed::Normal,\n}.resolve_spring();",
            presets,
        ),
        pctx.example_section(
            "Gliding Hover Highlight",
            Some("Reusable spring-gliding highlight pill backed by HoverHighlightGroup — works across scrollable custom lists, PopupMenu, Select, CommandList, and SettingsLayout."),
            "motion-hover-highlight",
            "let highlight = HoverHighlightGroup::use_keyed(\"nav-list\", window, cx)\n    .color(theme.surface.bg_hover)\n    .radius(theme.radius.control);\nlet mut inner = highlight.container(div().id(\"items\").flex().flex_col().gap(px(2.0)));\nfor (idx, label) in items.iter().enumerate() {\n    inner = inner.child(highlight.track_item(idx as u64, row(label)));\n}",
            render_hover_highlight_demo(pctx),
        ),
    ]
}

#[derive(IntoElement)]
struct MotionHighlightListDemo;

impl RenderOnce for MotionHighlightListDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = OrbitTheme::get(cx).clone();
        let highlight = HoverHighlightGroup::use_keyed("motion-demo-list", window, cx)
            .color(theme.accent.selection)
            .radius(theme.radius.control)
            .clear_on_leave(true);

        let items = [
            ("Cluster Overview", "12 nodes healthy"),
            ("Pods & Workloads", "48 running"),
            ("Services & Ingress", "9 routes"),
            ("ConfigMaps & Secrets", "24 entries"),
            ("Persistent Volumes", "6 bound"),
            ("Node Metrics", "CPU 34%"),
            ("Events & Audit Log", "Live tail"),
            ("RBAC & Policies", "3 roles"),
        ];

        let mut inner = highlight.container(
            div()
                .id("gallery-motion-hover-list-inner")
                .w_full()
                .flex()
                .flex_col()
                .gap(px(2.0)),
        );

        for (idx, (title, meta)) in items.into_iter().enumerate() {
            let row = div()
                .id(("gallery-motion-hover-row", idx))
                .w_full()
                .px(px(10.0))
                .py(px(7.0))
                .rounded(theme.radius.control)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .child(
                    apply_text_step(div(), theme.typography.size_xs)
                        .font(theme.typography.ui_font(FontWeight::MEDIUM))
                        .text_color(theme.text.primary)
                        .child(title),
                )
                .child(
                    apply_text_step(div(), theme.typography.size_2xs)
                        .text_color(theme.text.muted)
                        .child(meta),
                );
            inner = inner.child(highlight.track_item(idx as u64, row));
        }

        GlassSurface::with_tier(GlassTier::Subtle)
            .p(px(6.0))
            .w(px(280.0))
            .child(
                div()
                    .id("gallery-motion-hover-list")
                    .debug_selector(|| "gallery-motion-hover-list".to_string())
                    .w_full()
                    .h(px(196.0))
                    .overflow_y_scroll()
                    .child(inner),
            )
    }
}

fn render_hover_highlight_demo(pctx: &PageContext<'_>) -> AnyElement {
    let theme = pctx.theme;
    let motion = theme.motion;

    let anim_id = match motion.animations {
        MotionPreference::System => "system",
        MotionPreference::On => "on",
        MotionPreference::Off => "off",
    };
    let char_id = match motion.character {
        SpringCharacter::Springy => "springy",
        SpringCharacter::Calm => "calm",
    };
    let speed_id = match motion.speed {
        MotionSpeed::Relaxed => "relaxed",
        MotionSpeed::Normal => "normal",
        MotionSpeed::Snappy => "snappy",
    };

    let on_anim_change = Rc::clone(&pctx.callbacks.on_motion_config_change);
    let on_char_change = Rc::clone(&pctx.callbacks.on_motion_config_change);
    let on_speed_change = Rc::clone(&pctx.callbacks.on_motion_config_change);

    let motion_strip = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.sm)
        .child(
            apply_text_step(div(), theme.typography.size_xs)
                .font(theme.typography.ui_font(FontWeight::MEDIUM))
                .text_color(theme.text.secondary)
                .child("Motion:"),
        )
        .child(
            SegmentedControl::new(
                "gallery-motion-pill-anim",
                anim_id,
                [
                    SegmentOption::new("system", "System"),
                    SegmentOption::new("on", "On"),
                    SegmentOption::new("off", "Off"),
                ],
            )
            .on_select(move |id: &SharedString, window, cx| {
                let mut next = motion;
                next.animations = match id.as_ref() {
                    "on" => MotionPreference::On,
                    "off" => MotionPreference::Off,
                    _ => MotionPreference::System,
                };
                on_anim_change(next, window, cx);
            }),
        )
        .child(
            SegmentedControl::new(
                "gallery-motion-pill-char",
                char_id,
                [
                    SegmentOption::new("springy", "Springy"),
                    SegmentOption::new("calm", "Calm"),
                ],
            )
            .on_select(move |id: &SharedString, window, cx| {
                let mut next = motion;
                next.character = match id.as_ref() {
                    "calm" => SpringCharacter::Calm,
                    _ => SpringCharacter::Springy,
                };
                on_char_change(next, window, cx);
            }),
        )
        .child(
            SegmentedControl::new(
                "gallery-motion-pill-speed",
                speed_id,
                [
                    SegmentOption::new("relaxed", "Relaxed"),
                    SegmentOption::new("normal", "Normal"),
                    SegmentOption::new("snappy", "Snappy"),
                ],
            )
            .on_select(move |id: &SharedString, window, cx| {
                let mut next = motion;
                next.speed = match id.as_ref() {
                    "relaxed" => MotionSpeed::Relaxed,
                    "snappy" => MotionSpeed::Snappy,
                    _ => MotionSpeed::Normal,
                };
                on_speed_change(next, window, cx);
            }),
        );

    let command_demo = div()
        .debug_selector(|| "gallery-motion-command-list".to_string())
        .child(
            CommandList::new(&pctx.demos.motion_command)
                .id("gallery-motion-command")
                .w(px(300.0))
                .max_h(px(172.0))
                .group(
                    CommandGroup::new()
                        .label("Workloads")
                        .item(CommandItem::new().label("Scale Deployment").keywords(["replicas", "pods"]))
                        .item(CommandItem::new().label("Restart Rollout").keywords(["deploy", "rollout"])),
                )
                .group(
                    CommandGroup::new()
                        .label("Diagnostics")
                        .item(CommandItem::new().label("Stream Pod Logs").keywords(["logs", "tail"]))
                        .item(CommandItem::new().label("Port Forward Service").keywords(["tunnel", "net"])),
                ),
        );

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.md)
        .child(motion_strip)
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_start()
                .gap(theme.spacing.md)
                .child(MotionHighlightListDemo)
                .child(command_demo),
        )
        .into_any_element()
}

pub fn render_segmented(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let selected = pctx.demos.segmented_choice.clone();
    let progress = pctx.demos.segmented_spring_value;
    let on_select = Rc::clone(&pctx.callbacks.on_segmented_control);

    let hero = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.md)
        .child(
            SegmentedControl::new(
                "demo-seg-hero",
                selected.clone(),
                [
                    SegmentOption::new("live", "Live"),
                    SegmentOption::new("wallpaper", "Wallpaper"),
                    SegmentOption::new("solid", "Solid"),
                ],
            )
            .item_width(px(104.0))
            .indicator_progress(progress)
            .accent_active(true)
            .on_select({
                let cb = Rc::clone(&on_select);
                move |id: &SharedString, w, cx| cb(id.clone(), w, cx)
            }),
        )
        .child(Badge::new(format!("Selected: {selected}")).tone(StatusTone::Info))
        .into_any_element();

    let compact = SegmentedControl::new(
        "demo-seg-compact",
        selected,
        [
            SegmentOption::new("live", "Live"),
            SegmentOption::new("wallpaper", "Wallpaper"),
            SegmentOption::new("solid", "Solid"),
        ],
    )
    .on_select(move |id: &SharedString, w, cx| on_select(id.clone(), w, cx))
    .into_any_element();

    vec![
        pctx.showcase_card(
            "segmented-hero",
            "SegmentedControl::new(\"bg\", selected, [\n    SegmentOption::new(\"live\", \"Live\"),\n    SegmentOption::new(\"wallpaper\", \"Wallpaper\"),\n    SegmentOption::new(\"solid\", \"Solid\"),\n])\n.item_width(px(104.0))\n.indicator_progress(spring.value())\n.accent_active(true)",
            hero,
        ),
        render_usage_section(
            "segmented-import",
            "use orbit_ui::{SegmentOption, SegmentedControl};",
            "segmented-basic",
            "SegmentedControl::new(\"mode\", current, [\n    SegmentOption::new(\"a\", \"Alpha\"),\n    SegmentOption::new(\"b\", \"Beta\"),\n])\n.on_select(cx.listener(|this, id: &SharedString, _w, cx| { ... }))",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Auto-Width Compact Segments",
            Some("Omit `.item_width(...)` for compact preference controls sized to each label."),
            "segmented-compact",
            "SegmentedControl::new(\"border\", selected, options)",
            compact,
        ),
    ]
}

pub fn render_setting_row(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let enabled = pctx.demos.switch_enabled;
    let progress = pctx.demos.switch_spring_value;
    let on_toggle = Rc::clone(&pctx.callbacks.on_switch_toggle);
    let slider_val = pctx.demos.slider_capsule;
    let on_slider = Rc::clone(&pctx.callbacks.on_slider_capsule);

    let stack = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            SettingRow::new("Reduce motion")
                .subtitle("Snaps springs immediately when system reduced motion is active")
                .control(
                    Switch::new("demo-row-switch", enabled)
                        .progress(progress)
                        .on_toggle(move |&next, w, cx| on_toggle(next, w, cx)),
                ),
        )
        .child(
            SettingRow::new("Elevation halo")
                .subtitle("Controls outer drop-shadow spread around floating glass panels")
                .control(
                    Slider::new("demo-row-slider", slider_val)
                        .variant(SliderVariant::Capsule)
                        .width(px(150.0))
                        .on_change(move |&v, w, cx| on_slider(v, w, cx)),
                ),
        )
        .child(
            SettingRow::new("Reset preferences")
                .subtitle("Restores default glass optics and spring physics")
                .control(
                    Button::new("demo-row-reset", "Reset")
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm),
                ),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "setting-row-hero",
            "SettingRow::new(\"Reduce motion\")\n    .subtitle(\"Snaps springs immediately...\")\n    .control(Switch::new(\"sw\", enabled))",
            stack,
        ),
        render_usage_section(
            "setting-row-import",
            "use orbit_ui::SettingRow;",
            "setting-row-basic",
            "SettingRow::new(\"Theme\")\n    .subtitle(\"Dark, light, or follow system\")\n    .control(SegmentedControl::new(\"theme\", current, options))",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
    ]
}

pub fn render_slider(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let knob_val = pctx.demos.slider_knob;
    let capsule_val = pctx.demos.slider_capsule;
    let on_knob = Rc::clone(&pctx.callbacks.on_slider_knob);
    let on_capsule = Rc::clone(&pctx.callbacks.on_slider_capsule);

    let hero = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(theme.spacing.md)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.md)
                .child(
                    Slider::new("demo-slider-knob", knob_val)
                        .variant(SliderVariant::Knob)
                        .width(px(236.0))
                        .on_change({
                            let cb = Rc::clone(&on_knob);
                            move |&v, w, cx| cb(v, w, cx)
                        }),
                )
                .child(
                    Badge::new(format!("Knob {}%", (knob_val * 100.0).round() as u32))
                        .tone(StatusTone::Info)
                        .tabular(true),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(theme.spacing.md)
                .child(
                    Slider::new("demo-slider-capsule", capsule_val)
                        .variant(SliderVariant::Capsule)
                        .width(px(180.0))
                        .on_change(move |&v, w, cx| on_capsule(v, w, cx)),
                )
                .child(
                    Badge::new(format!("Capsule {}%", (capsule_val * 100.0).round() as u32))
                        .tone(StatusTone::Success)
                        .tabular(true),
                ),
        )
        .into_any_element();

    let variants = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing.lg)
        .child(
            Slider::new("demo-slider-v-knob", knob_val)
                .variant(SliderVariant::Knob)
                .width(px(200.0))
                .on_change(move |&v, w, cx| on_knob(v, w, cx)),
        )
        .child(
            Slider::new("demo-slider-v-cap", capsule_val)
                .variant(SliderVariant::Capsule)
                .width(px(150.0)),
        )
        .into_any_element();

    vec![
        pctx.showcase_card(
            "slider-hero",
            "Slider::new(\"tint\", value)\n    .variant(SliderVariant::Knob)\n    .width(px(236.0))\n    .on_change(cx.listener(|this, &v, _w, cx| { ... }))",
            hero,
        ),
        render_usage_section(
            "slider-import",
            "use orbit_ui::{Slider, SliderVariant};",
            "slider-basic",
            "Slider::new(\"shadows\", 0.40)\n    .variant(SliderVariant::Capsule)\n    .width(px(150.0))\n    .on_change(move |&v, _w, _cx| { ... })",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Knob & Capsule Variants",
            Some("Click or drag continuously across the track to scrub normalized 0.0..=1.0 values."),
            "slider-variants",
            "Slider::new(\"a\", 0.35).variant(SliderVariant::Knob)\nSlider::new(\"b\", 0.65).variant(SliderVariant::Capsule)",
            variants,
        ),
    ]
}

pub fn render_switch(pctx: &PageContext<'_>) -> Vec<AnyElement> {
    let theme = pctx.theme;
    let enabled = pctx.demos.switch_enabled;
    let progress = pctx.demos.switch_spring_value;
    let on_toggle = Rc::clone(&pctx.callbacks.on_switch_toggle);

    let hero = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.spacing.md)
        .child(
            Switch::new("demo-switch-hero", enabled)
                .progress(progress)
                .on_toggle(move |&next, w, cx| on_toggle(next, w, cx)),
        )
        .child(
            Badge::new(if enabled { "Enabled" } else { "Disabled" })
                .tone(if enabled {
                    StatusTone::Success
                } else {
                    StatusTone::Neutral
                })
                .with_dot(true),
        )
        .into_any_element();

    let states = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.spacing.lg)
        .child(Switch::new("demo-switch-on", true))
        .child(Switch::new("demo-switch-off", false))
        .into_any_element();

    vec![
        pctx.showcase_card(
            "switch-hero",
            "Switch::new(\"album-colour\", enabled)\n    .progress(switch_spring.value())\n    .on_toggle(cx.listener(|this, &next, _w, cx| { ... }))",
            hero,
        ),
        render_usage_section(
            "switch-import",
            "use orbit_ui::Switch;",
            "switch-basic",
            "Switch::new(\"enable-blur\", is_enabled)\n    .on_toggle(move |&next, _w, _cx| { ... })",
            pctx.copied_snippet,
            Rc::clone(&pctx.callbacks.on_copy),
            theme,
        ),
        pctx.example_section(
            "Checked & Unchecked States",
            Some("Optional `.progress(f32)` lets a `SpringValue` drive smooth knob travel."),
            "switch-states",
            "Switch::new(\"on\", true)\nSwitch::new(\"off\", false)",
            states,
        ),
    ]
}

fn tier_tile(title: &'static str, subtitle: &'static str, theme: &orbit_ui::OrbitTheme) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            apply_text_step(div(), theme.typography.size_sm)
                .font(theme.typography.ui_font(FontWeight::SEMIBOLD))
                .text_color(theme.text.primary)
                .child(title),
        )
        .child(
            apply_text_step(div(), theme.typography.size_xs)
                .text_color(theme.text.muted)
                .child(subtitle),
        )
        .into_any_element()
}

fn motion_target_btn(
    label: &'static str,
    value: f32,
    current_target: f32,
    on_target: FloatValueHandler,
) -> impl IntoElement {
    let active = (current_target - value).abs() < 0.05;
    Button::new(SharedString::from(format!("motion-target-{label}")), label)
        .variant(if active {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        })
        .size(ButtonSize::Sm)
        .on_click(move |_e, w, cx| on_target(value, w, cx))
}
