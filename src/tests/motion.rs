use gpui::TestAppContext;

use super::{
    HoverHighlight, HoverHighlightPhase, HoverHighlightRect, MotionClock, MotionConfig,
    MotionPreference, MotionSpeed, OverlayPhase, OverlayTransition, SpringCharacter, SpringConfig,
    SpringValue, lerp, lerp_rgba,
};
use crate::theme::rgba_u8;

#[test]
fn test_spring_settles_smoothly_to_exact_target() {
    let mut spring = SpringValue::new(0.0, SpringConfig::SMOOTH);
    assert!(spring.is_settled());

    spring.set_target(100.0);
    assert!(!spring.is_settled());

    let mut frames = 0;
    while spring.advance(1.0 / 60.0) {
        frames += 1;
        assert!(frames < 300, "spring failed to settle within 5 seconds");
    }

    assert!(spring.is_settled());
    assert_eq!(spring.value(), 100.0);
    assert_eq!(spring.velocity(), 0.0);
}

#[test]
fn test_spring_interrupt_preserves_momentum_without_position_jump() {
    let mut spring = SpringValue::new(0.0, SpringConfig::SNAPPY);
    spring.set_target(100.0);

    // Advance partway toward 100.0 so velocity is strongly positive.
    for _ in 0..6 {
        spring.advance(1.0 / 60.0);
    }
    let mid_pos = spring.value();
    let mid_vel = spring.velocity();
    assert!(mid_pos > 10.0 && mid_pos < 95.0);
    assert!(mid_vel > 0.0);

    // Interrupt mid-flight back to 0.0: position & velocity must stay continuous.
    spring.set_target(0.0);
    assert_eq!(spring.value(), mid_pos);
    assert_eq!(spring.velocity(), mid_vel);

    // Immediately after retargeting, positive momentum carries it slightly further
    // before decelerating smoothly back to 0.0.
    spring.advance(1.0 / 120.0);
    assert!(spring.value() > mid_pos - 5.0);

    let mut frames = 0;
    while spring.advance(1.0 / 60.0) {
        frames += 1;
        assert!(frames < 300);
    }
    assert_eq!(spring.value(), 0.0);
}

#[test]
fn test_bouncy_preset_overshoots_while_smooth_stays_controlled() {
    let mut bouncy = SpringValue::new(0.0, SpringConfig::BOUNCY);
    bouncy.set_target(1.0);

    let mut max_bouncy = 0.0_f32;
    for _ in 0..120 {
        bouncy.advance(1.0 / 60.0);
        max_bouncy = max_bouncy.max(bouncy.value());
    }
    assert!(
        max_bouncy > 1.04,
        "BOUNCY preset should exhibit visible overshoot (got {max_bouncy})"
    );

    let mut smooth = SpringValue::new(0.0, SpringConfig::SMOOTH);
    smooth.set_target(1.0);
    let mut max_smooth = 0.0_f32;
    for _ in 0..120 {
        smooth.advance(1.0 / 60.0);
        max_smooth = max_smooth.max(smooth.value());
    }
    assert!(
        max_smooth < 1.03,
        "SMOOTH preset should stay tightly damped (got {max_smooth})"
    );
}

#[test]
fn test_spring_handles_extreme_and_malformed_inputs_safely() {
    let mut spring = SpringValue::new(0.0, SpringConfig::SNAPPY);
    spring.set_target(f32::NAN);
    assert_eq!(spring.target(), 0.0);

    spring.set_target(f32::INFINITY);
    assert_eq!(spring.target(), 0.0);

    spring.set_target(10.0);
    // Zero, negative, and NaN dt must not produce NaN or panic.
    assert!(spring.advance(0.0));
    assert!(spring.advance(-1.0));
    assert!(spring.advance(f32::NAN));
    assert!(spring.value().is_finite());

    // Huge stall dt (e.g., 10 seconds after OS wake) must stay clamped and finite.
    spring.advance(10.0);
    assert!(spring.value().is_finite());
    assert!(spring.velocity().is_finite());
    assert!(spring.value() >= 0.0 && spring.value() <= 20.0);

    // Impulse wakes a settled spring cleanly.
    spring.snap(0.0);
    assert!(spring.is_settled());
    spring.impulse(50.0);
    assert!(!spring.is_settled());
    assert!(spring.advance(1.0 / 60.0));
    assert!(spring.value() > 0.0);
}

#[test]
fn test_lerp_and_lerp_rgba_clamp_color_channels_under_overshoot() {
    assert!((lerp(10.0, 20.0, 1.5) - 25.0).abs() < 1e-5);

    let a = rgba_u8(0, 0, 0, 0.0);
    let b = rgba_u8(255, 255, 255, 1.0);
    let overshoot = lerp_rgba(a, b, 1.4);
    assert_eq!(overshoot, b);

    let undershoot = lerp_rgba(a, b, -0.3);
    assert_eq!(undershoot, a);
}

#[gpui::test]
fn test_motion_clock_respects_reduce_motion(cx: &mut TestAppContext) {
    let (_view, cx) = cx.add_window_view(|_window, _cx| gpui::Empty);

    cx.update(|window, cx| {
        cx.set_reduce_motion(true);
        let mut clock = MotionClock::new();
        let mut spring = SpringValue::new(0.0, SpringConfig::SMOOTH);
        spring.set_target(42.0);

        let still_active = clock.tick(&mut [&mut spring], window, cx);
        assert!(!still_active);
        assert!(spring.is_settled());
        assert_eq!(spring.value(), 42.0);
    });
}

#[test]
fn test_motion_config_resolves_springy_vs_calm_and_speed_tiers() {
    let relaxed = MotionConfig {
        animations: MotionPreference::On,
        character: SpringCharacter::Calm,
        speed: MotionSpeed::Relaxed,
    }
    .resolve_spring();
    let snappy = MotionConfig {
        animations: MotionPreference::On,
        character: SpringCharacter::Springy,
        speed: MotionSpeed::Snappy,
    }
    .resolve_spring();

    assert!(snappy.stiffness > relaxed.stiffness);

    let mut calm_spring = SpringValue::new(0.0, relaxed);
    calm_spring.set_target(1.0);
    let mut max_calm = 0.0_f32;
    for _ in 0..180 {
        calm_spring.advance(1.0 / 60.0);
        max_calm = max_calm.max(calm_spring.value());
    }
    assert!(
        max_calm <= 1.005,
        "Calm character should have virtually zero overshoot (got {max_calm})"
    );

    let mut springy = SpringValue::new(0.0, snappy);
    springy.set_target(1.0);
    let mut max_springy = 0.0_f32;
    for _ in 0..180 {
        springy.advance(1.0 / 60.0);
        max_springy = max_springy.max(springy.value());
    }
    assert!(
        max_springy > 1.05,
        "Springy character should exhibit tactile overshoot (got {max_springy})"
    );

    assert!(!MotionPreference::On.should_reduce(true));
    assert!(MotionPreference::Off.should_reduce(false));
    assert!(MotionPreference::System.should_reduce(true));
    assert!(!MotionPreference::System.should_reduce(false));
}

#[test]
fn test_overlay_transition_enter_exit_and_duplicate_close_guard() {
    let springy_normal = MotionConfig {
        animations: MotionPreference::On,
        character: SpringCharacter::Springy,
        speed: MotionSpeed::Normal,
    };
    let mut transition = OverlayTransition::closed(springy_normal.resolve_spring());
    assert_eq!(transition.phase(), OverlayPhase::Closed);
    assert!(!transition.is_logical_open());
    assert!(!transition.is_mounted());
    assert!(!transition.close(springy_normal, false));

    transition.open(springy_normal, false);
    assert_eq!(transition.phase(), OverlayPhase::Entering);
    assert!(transition.is_logical_open());
    assert!(transition.is_mounted());

    let mut enter_frames = 0;
    while transition.advance(1.0 / 60.0, springy_normal, false) {
        enter_frames += 1;
        assert!(enter_frames < 300, "enter spring failed to settle");
    }
    assert_eq!(transition.phase(), OverlayPhase::Open);
    assert_eq!(transition.progress(), 1.0);
    assert!(transition.is_logical_open());

    assert!(transition.close(springy_normal, false));
    assert_eq!(transition.phase(), OverlayPhase::Exiting);
    assert!(!transition.is_logical_open());
    assert!(transition.is_mounted());
    assert!(transition.is_exiting());

    // Duplicate close while exiting must be blocked.
    assert!(!transition.close(springy_normal, false));

    let mut exit_frames = 0;
    let mut min_exit_progress = 1.0_f32;
    while transition.advance(1.0 / 60.0, springy_normal, false) {
        exit_frames += 1;
        min_exit_progress = min_exit_progress.min(transition.progress());
        assert!(
            transition.progress() >= -0.005,
            "critically damped exit must not bounce visibly negative (got {})",
            transition.progress()
        );
        assert!(exit_frames < 300, "exit spring failed to settle");
    }
    assert_eq!(transition.phase(), OverlayPhase::Closed);
    assert_eq!(transition.progress(), 0.0);
    assert!(!transition.is_mounted());
    assert!(min_exit_progress >= -0.005);

    // MotionSpeed::Snappy must settle faster than MotionSpeed::Relaxed.
    let relaxed = MotionConfig {
        animations: MotionPreference::On,
        character: SpringCharacter::Calm,
        speed: MotionSpeed::Relaxed,
    };
    let snappy = MotionConfig {
        animations: MotionPreference::On,
        character: SpringCharacter::Calm,
        speed: MotionSpeed::Snappy,
    };

    let mut t_relaxed = OverlayTransition::opening(relaxed, false);
    let mut relaxed_frames = 0;
    while t_relaxed.advance(1.0 / 60.0, relaxed, false) {
        relaxed_frames += 1;
    }

    let mut t_snappy = OverlayTransition::opening(snappy, false);
    let mut snappy_frames = 0;
    while t_snappy.advance(1.0 / 60.0, snappy, false) {
        snappy_frames += 1;
    }
    assert!(
        snappy_frames < relaxed_frames,
        "snappy ({snappy_frames}) should settle faster than relaxed ({relaxed_frames})"
    );
}

#[test]
fn test_overlay_transition_mid_exit_reopen_preserves_momentum_without_jump() {
    let motion = MotionConfig {
        animations: MotionPreference::On,
        character: SpringCharacter::Springy,
        speed: MotionSpeed::Normal,
    };
    let mut transition = OverlayTransition::opening(motion, false);
    while transition.advance(1.0 / 60.0, motion, false) {}
    assert_eq!(transition.phase(), OverlayPhase::Open);

    assert!(transition.close(motion, false));
    // Advance into the middle of the exit curve.
    for _ in 0..4 {
        transition.advance(1.0 / 60.0, motion, false);
    }
    let mid_progress = transition.progress();
    let mid_velocity = transition.velocity();
    assert!(
        mid_progress > 0.2 && mid_progress < 0.85,
        "expected mid-exit progress, got {mid_progress}"
    );
    assert!(mid_velocity < 0.0, "expected negative exit velocity");

    // Re-open mid-exit: position & velocity must remain continuous with zero jump.
    transition.open(motion, false);
    assert_eq!(transition.phase(), OverlayPhase::Entering);
    assert!(transition.is_logical_open());
    assert_eq!(transition.progress(), mid_progress);
    assert_eq!(transition.velocity(), mid_velocity);

    let mut frames = 0;
    while transition.advance(1.0 / 60.0, motion, false) {
        frames += 1;
        assert!(frames < 300);
    }
    assert_eq!(transition.phase(), OverlayPhase::Open);
    assert_eq!(transition.progress(), 1.0);
}

#[test]
fn test_overlay_transition_reduced_motion_snaps_immediately() {
    let off = MotionConfig {
        animations: MotionPreference::Off,
        character: SpringCharacter::Springy,
        speed: MotionSpeed::Relaxed,
    };
    let mut t_off = OverlayTransition::closed(off.resolve_spring());
    t_off.open(off, false);
    assert_eq!(t_off.phase(), OverlayPhase::Open);
    assert_eq!(t_off.progress(), 1.0);
    assert!(t_off.close(off, false));
    assert_eq!(t_off.phase(), OverlayPhase::Closed);
    assert_eq!(t_off.progress(), 0.0);

    let system = MotionConfig {
        animations: MotionPreference::System,
        character: SpringCharacter::Springy,
        speed: MotionSpeed::Relaxed,
    };
    let mut t_sys = OverlayTransition::opening(system, true);
    assert_eq!(t_sys.phase(), OverlayPhase::Open);
    assert_eq!(t_sys.progress(), 1.0);
    assert!(t_sys.close(system, true));
    assert_eq!(t_sys.phase(), OverlayPhase::Closed);
    assert_eq!(t_sys.progress(), 0.0);
}

#[test]
fn test_hover_highlight_first_entry_snaps_geometry_and_fades_in() {
    let motion = MotionConfig {
        animations: MotionPreference::On,
        character: SpringCharacter::Springy,
        speed: MotionSpeed::Normal,
    };
    let mut highlight = HoverHighlight::new(motion);
    assert_eq!(highlight.phase(), HoverHighlightPhase::Hidden);
    assert!(!highlight.is_visible());
    assert!(highlight.is_settled());
    assert_eq!(highlight.target_rect(), None);

    let target = HoverHighlightRect::new(10.0, 80.0, 200.0, 32.0);
    highlight.set_target(target, motion, false);

    // Geometry must snap immediately on first entry (never flying in from (0, 0)),
    // while opacity fades smoothly from 0 -> 1.
    assert_eq!(highlight.phase(), HoverHighlightPhase::Visible);
    assert_eq!(highlight.rect(), target);
    assert_eq!(highlight.target_rect(), Some(target));
    assert_eq!(highlight.opacity(), 0.0);
    assert!(!highlight.is_settled());

    let mut frames = 0;
    let mut max_opacity = 0.0_f32;
    while highlight.advance(1.0 / 60.0, motion, false) {
        frames += 1;
        max_opacity = max_opacity.max(highlight.opacity());
        assert!(
            highlight.opacity() <= 1.005,
            "exit-damped opacity must not overshoot visibly above 1.0 (got {})",
            highlight.opacity()
        );
        assert!(frames < 300, "first-entry fade-in failed to settle");
    }

    assert!(frames > 0);
    assert!(highlight.is_settled());
    assert_eq!(highlight.phase(), HoverHighlightPhase::Visible);
    assert_eq!(highlight.rect(), target);
    assert_eq!(highlight.opacity(), 1.0);
    assert!(max_opacity <= 1.005);
}

#[test]
fn test_hover_highlight_glide_preserves_momentum_on_mid_flight_interrupt() {
    let motion = MotionConfig {
        animations: MotionPreference::On,
        character: SpringCharacter::Springy,
        speed: MotionSpeed::Normal,
    };
    let mut highlight = HoverHighlight::new(motion);
    let item_a = HoverHighlightRect::new(0.0, 40.0, 220.0, 32.0);
    let item_b = HoverHighlightRect::new(0.0, 120.0, 220.0, 32.0);
    let item_top = HoverHighlightRect::new(0.0, 0.0, 220.0, 32.0);

    highlight.set_target(item_a, motion, false);
    while highlight.advance(1.0 / 60.0, motion, false) {}
    assert_eq!(highlight.rect(), item_a);
    assert_eq!(highlight.opacity(), 1.0);

    // Glide from y = 40 toward y = 120.
    highlight.set_target(item_b, motion, false);
    for _ in 0..4 {
        highlight.advance(1.0 / 60.0, motion, false);
    }
    let mid_y = highlight.rect().y;
    let mid_vy = highlight.velocity_y();
    assert!(
        mid_y > 45.0 && mid_y < 115.0,
        "expected mid-flight y between 45 and 115, got {mid_y}"
    );
    assert!(mid_vy > 0.0, "expected positive downward velocity, got {mid_vy}");

    // Interrupt mid-flight back to y = 0: position and velocity must stay continuous.
    highlight.set_target(item_top, motion, false);
    assert_eq!(highlight.rect().y, mid_y);
    assert_eq!(highlight.velocity_y(), mid_vy);

    let mut frames = 0;
    while highlight.advance(1.0 / 60.0, motion, false) {
        frames += 1;
        assert!(frames < 300, "mid-flight reversal failed to settle");
    }
    assert!(highlight.is_settled());
    assert_eq!(highlight.rect(), item_top);
    assert_eq!(highlight.opacity(), 1.0);
}

#[test]
fn test_hover_highlight_leave_fades_in_place_and_reentry_behavior() {
    let motion = MotionConfig {
        animations: MotionPreference::On,
        character: SpringCharacter::Calm,
        speed: MotionSpeed::Normal,
    };
    let mut highlight = HoverHighlight::new(motion);
    let item_1 = HoverHighlightRect::new(4.0, 40.0, 180.0, 32.0);
    let item_2 = HoverHighlightRect::new(4.0, 120.0, 180.0, 32.0);

    highlight.set_target(item_1, motion, false);
    while highlight.advance(1.0 / 60.0, motion, false) {}

    // Leave container: rect must stay stationary while opacity fades out to Hidden.
    highlight.clear(motion, false);
    assert_eq!(highlight.phase(), HoverHighlightPhase::FadingOut);
    assert_eq!(highlight.target_rect(), None);

    for _ in 0..2 {
        highlight.advance(1.0 / 60.0, motion, false);
    }
    assert_eq!(highlight.rect(), item_1);
    let partial_opacity = highlight.opacity();
    assert!(
        partial_opacity > 0.2 && partial_opacity < 0.95,
        "expected partial fade-out opacity, got {partial_opacity}"
    );

    // Quick re-entry while still visibly fading (> 0.02): glides from item_1 toward item_2
    // and reverses opacity smoothly back to 1.0 without snapping.
    highlight.set_target(item_2, motion, false);
    assert_eq!(highlight.phase(), HoverHighlightPhase::Visible);
    assert_eq!(highlight.rect(), item_1);
    assert_eq!(highlight.opacity(), partial_opacity);

    while highlight.advance(1.0 / 60.0, motion, false) {}
    assert_eq!(highlight.rect(), item_2);
    assert_eq!(highlight.opacity(), 1.0);

    // Full fade-out to Hidden, then re-enter item_1: must snap to item_1 (no fly-in from item_2).
    highlight.clear(motion, false);
    let mut fade_frames = 0;
    while highlight.advance(1.0 / 60.0, motion, false) {
        fade_frames += 1;
        assert_eq!(highlight.rect(), item_2);
        assert!(fade_frames < 300, "fade-out failed to settle");
    }
    assert_eq!(highlight.phase(), HoverHighlightPhase::Hidden);
    assert_eq!(highlight.opacity(), 0.0);
    assert!(!highlight.is_visible());

    highlight.set_target(item_1, motion, false);
    assert_eq!(highlight.phase(), HoverHighlightPhase::Visible);
    assert_eq!(highlight.rect(), item_1);
    assert_eq!(highlight.opacity(), 0.0);
}

#[test]
fn test_hover_highlight_reduced_motion_and_malformed_rects() {
    let off = MotionConfig {
        animations: MotionPreference::Off,
        character: SpringCharacter::Springy,
        speed: MotionSpeed::Relaxed,
    };
    let mut h_off = HoverHighlight::new(off);
    let r1 = HoverHighlightRect::new(0.0, 20.0, 160.0, 28.0);
    let r2 = HoverHighlightRect::new(0.0, 80.0, 160.0, 28.0);

    // Malformed rects must be ignored safely.
    assert!(!HoverHighlightRect::new(f32::NAN, 0.0, 100.0, 20.0).is_valid());
    assert!(!HoverHighlightRect::new(0.0, 0.0, 0.0, 20.0).is_valid());
    assert!(!HoverHighlightRect::new(0.0, 0.0, 100.0, -4.0).is_valid());
    h_off.set_target(HoverHighlightRect::new(f32::NAN, 0.0, 100.0, 20.0), off, false);
    assert_eq!(h_off.phase(), HoverHighlightPhase::Hidden);

    // MotionPreference::Off snaps in 0 frames on both set_target and clear.
    h_off.set_target(r1, off, false);
    assert!(h_off.is_settled());
    assert_eq!(h_off.phase(), HoverHighlightPhase::Visible);
    assert_eq!(h_off.rect(), r1);
    assert_eq!(h_off.opacity(), 1.0);

    h_off.set_target(r2, off, false);
    assert!(h_off.is_settled());
    assert_eq!(h_off.rect(), r2);

    h_off.clear(off, false);
    assert!(h_off.is_settled());
    assert_eq!(h_off.phase(), HoverHighlightPhase::Hidden);
    assert_eq!(h_off.opacity(), 0.0);

    // MotionPreference::System + os_reduce_motion = true also snaps in 0 frames.
    let system = MotionConfig {
        animations: MotionPreference::System,
        character: SpringCharacter::Springy,
        speed: MotionSpeed::Relaxed,
    };
    let mut h_sys = HoverHighlight::new(system);
    h_sys.set_target(r1, system, true);
    assert!(h_sys.is_settled());
    assert_eq!(h_sys.rect(), r1);
    assert_eq!(h_sys.opacity(), 1.0);
    h_sys.clear(system, true);
    assert!(h_sys.is_settled());
    assert_eq!(h_sys.phase(), HoverHighlightPhase::Hidden);

    // MotionSpeed::Snappy settles faster than MotionSpeed::Relaxed.
    let relaxed = MotionConfig {
        animations: MotionPreference::On,
        character: SpringCharacter::Calm,
        speed: MotionSpeed::Relaxed,
    };
    let snappy = MotionConfig {
        animations: MotionPreference::On,
        character: SpringCharacter::Calm,
        speed: MotionSpeed::Snappy,
    };

    let mut h_relaxed = HoverHighlight::new(relaxed);
    h_relaxed.set_target(r1, relaxed, false);
    while h_relaxed.advance(1.0 / 60.0, relaxed, false) {}
    h_relaxed.set_target(r2, relaxed, false);
    let mut relaxed_frames = 0;
    while h_relaxed.advance(1.0 / 60.0, relaxed, false) {
        relaxed_frames += 1;
    }

    let mut h_snappy = HoverHighlight::new(snappy);
    h_snappy.set_target(r1, snappy, false);
    while h_snappy.advance(1.0 / 60.0, snappy, false) {}
    h_snappy.set_target(r2, snappy, false);
    let mut snappy_frames = 0;
    while h_snappy.advance(1.0 / 60.0, snappy, false) {
        snappy_frames += 1;
    }
    assert!(
        snappy_frames < relaxed_frames,
        "snappy ({snappy_frames}) should settle faster than relaxed ({relaxed_frames})"
    );
}

#[gpui::test]
fn test_hover_highlight_group_measures_scroll_invariant_bounds(cx: &mut TestAppContext) {
    use gpui::{Context, Entity, Render, ScrollHandle, Window, div, point, prelude::*, px};

    use crate::{HoverHighlightGroup, HoverHighlightGroupState, OrbitTheme};

    struct ScrollListView {
        scroll: ScrollHandle,
        highlight_state: Entity<HoverHighlightGroupState>,
    }

    impl Render for ScrollListView {
        fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let group = HoverHighlightGroup::from_state(self.highlight_state.clone(), window);
            let mut inner = group.container(
                div()
                    .id("scroll-highlight-inner")
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(4.0)),
            );
            for i in 0..10u64 {
                inner = inner.child(group.track_item(
                    i,
                    div()
                        .id(("scroll-item", i as usize))
                        .w_full()
                        .h(px(28.0))
                        .child(format!("Row {i}")),
                ));
            }
            div()
                .id("scroll-highlight-outer")
                .w(px(240.0))
                .h(px(120.0))
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .child(inner)
        }
    }

    cx.update(|cx| {
        crate::init(cx);
        let mut theme = OrbitTheme::get(cx).clone();
        theme.motion.animations = MotionPreference::Off;
        crate::set_theme(theme, cx);
    });

    let (view, visual_cx) = cx.add_window_view(|_window, cx| {
        let highlight_state = cx.new(|cx| HoverHighlightGroupState::new(cx));
        ScrollListView {
            scroll: ScrollHandle::new(),
            highlight_state,
        }
    });

    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });

    let (rect_before_2, rect_before_5) = view.read_with(visual_cx, |v, cx| {
        let st = v.highlight_state.read(cx);
        (st.measured_rect(2), st.measured_rect(5))
    });
    let Some(r2) = rect_before_2 else {
        panic!("item 2 should be measured");
    };
    let Some(r5) = rect_before_5 else {
        panic!("item 5 should be measured");
    };
    assert!(r5.y > r2.y + 60.0, "item 5 should sit below item 2");

    // Target item 5 and scroll down by -60px.
    visual_cx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.highlight_state.update(cx, |st, cx| {
                st.set_active_key(Some(5), cx);
            });
            v.scroll.set_offset(point(px(0.0), px(-60.0)));
            cx.notify();
        });
        let _ = window.draw(cx);
    });

    let (rect_after_2, rect_after_5, pill_rect) = view.read_with(visual_cx, |v, cx| {
        let st = v.highlight_state.read(cx);
        (
            st.measured_rect(2),
            st.measured_rect(5),
            st.highlight().rect(),
        )
    });
    assert_eq!(
        rect_after_2,
        Some(r2),
        "item 2 local rect must be scroll-offset-invariant"
    );
    assert_eq!(
        rect_after_5,
        Some(r5),
        "item 5 local rect must be scroll-offset-invariant"
    );
    assert_eq!(
        pill_rect, r5,
        "highlight pill rect must match targeted item local bounds after scrolling"
    );
}

#[gpui::test]
fn test_hover_highlight_group_first_entry_glide_leave_and_reduced_motion(cx: &mut TestAppContext) {
    use gpui::{Context, Entity, Render, Window, div, prelude::*, px};

    use crate::{HoverHighlightGroup, HoverHighlightGroupState, OrbitTheme};

    struct SimpleListView {
        highlight_state: Entity<HoverHighlightGroupState>,
    }

    impl Render for SimpleListView {
        fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let group = HoverHighlightGroup::from_state(self.highlight_state.clone(), window);
            let mut inner = group.container(
                div()
                    .id("simple-highlight-inner")
                    .w(px(200.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0)),
            );
            for i in 0..6u64 {
                inner = inner.child(group.track_item(
                    i,
                    div()
                        .id(("simple-item", i as usize))
                        .w_full()
                        .h(px(30.0))
                        .child(format!("Item {i}")),
                ));
            }
            div().mt(px(40.0)).ml(px(40.0)).child(inner)
        }
    }

    cx.update(|cx| {
        crate::init(cx);
        let mut theme = OrbitTheme::get(cx).clone();
        theme.motion.animations = MotionPreference::On;
        theme.motion.speed = MotionSpeed::Snappy;
        crate::set_theme(theme, cx);
    });

    let (view, visual_cx) = cx.add_window_view(|_window, cx| {
        let highlight_state = cx.new(|cx| HoverHighlightGroupState::new(cx));
        SimpleListView { highlight_state }
    });

    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
    });

    // First entry on item 2: snaps geometry directly to item 2 (never flying in from (0, 0)).
    visual_cx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.highlight_state
                .update(cx, |st, cx| st.set_active_key(Some(2), cx));
            cx.notify();
        });
        let _ = window.draw(cx);
    });

    let (item2_rect, item4_rect, pill_rect_after_entry) = view.read_with(visual_cx, |v, cx| {
        let st = v.highlight_state.read(cx);
        (
            st.measured_rect(2),
            st.measured_rect(4),
            st.highlight().rect(),
        )
    });
    let Some(item2_rect) = item2_rect else {
        panic!("item 2 measured");
    };
    let Some(item4_rect) = item4_rect else {
        panic!("item 4 measured");
    };
    assert_eq!(pill_rect_after_entry, item2_rect);

    // Let fade-in settle slightly, then retarget item 4 -> should glide (not snap).
    visual_cx.update(|window, cx| {
        for _ in 0..3 {
            let _ = window.draw(cx);
        }
        view.update(cx, |v, cx| {
            v.highlight_state
                .update(cx, |st, cx| st.set_active_key(Some(4), cx));
            cx.notify();
        });
        let _ = window.draw(cx);
    });

    let pill_mid = view.read_with(visual_cx, |v, cx| v.highlight_state.read(cx).highlight().rect());
    assert!(
        pill_mid.y < item4_rect.y,
        "retargeting while visible should glide rather than snap immediately (mid_y={}, target_y={})",
        pill_mid.y,
        item4_rect.y
    );

    // Leave container -> FadingOut.
    visual_cx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.highlight_state.update(cx, |st, cx| st.clear(cx));
            cx.notify();
        });
        let _ = window.draw(cx);
    });
    let phase_after_clear = view.read_with(visual_cx, |v, cx| {
        v.highlight_state.read(cx).highlight().phase()
    });
    assert_eq!(phase_after_clear, HoverHighlightPhase::FadingOut);

    // Reduced motion Off -> snaps immediately to item 4 and Hidden on clear.
    visual_cx.update(|window, cx| {
        let mut theme = OrbitTheme::get(cx).clone();
        theme.motion.animations = MotionPreference::Off;
        crate::set_theme(theme, cx);
        view.update(cx, |v, cx| {
            v.highlight_state
                .update(cx, |st, cx| st.set_active_key(Some(4), cx));
            cx.notify();
        });
        let _ = window.draw(cx);
    });
    let (snapped_rect, snapped_opacity) = view.read_with(visual_cx, |v, cx| {
        let h = v.highlight_state.read(cx).highlight();
        (h.rect(), h.opacity())
    });
    assert_eq!(snapped_rect, item4_rect);
    assert_eq!(snapped_opacity, 1.0);

    visual_cx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.highlight_state.update(cx, |st, cx| st.clear(cx));
            cx.notify();
        });
        let _ = window.draw(cx);
    });
    let hidden_phase = view.read_with(visual_cx, |v, cx| {
        v.highlight_state.read(cx).highlight().phase()
    });
    assert_eq!(hidden_phase, HoverHighlightPhase::Hidden);
}

#[gpui::test]
fn test_hover_highlight_group_resize_snaps_when_settled_and_retargets_mid_glide(
    cx: &mut TestAppContext,
) {
    use gpui::{Context, Entity, Render, Window, div, prelude::*, px};

    use crate::{HoverHighlightGroup, HoverHighlightGroupState, OrbitTheme};

    struct ResizableListView {
        width: f32,
        highlight_state: Entity<HoverHighlightGroupState>,
    }

    impl Render for ResizableListView {
        fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let group = HoverHighlightGroup::from_state(self.highlight_state.clone(), window);
            let mut inner = group.container(
                div()
                    .id("resize-highlight-inner")
                    .w(px(self.width))
                    .flex()
                    .flex_col()
                    .gap(px(4.0)),
            );
            for i in 0..4u64 {
                inner = inner.child(group.track_item(
                    i,
                    div()
                        .id(("resize-item", i as usize))
                        .w_full()
                        .h(px(30.0))
                        .child(format!("Row {i}")),
                ));
            }
            div().mt(px(40.0)).ml(px(40.0)).child(inner)
        }
    }

    cx.update(|cx| {
        crate::init(cx);
        let mut theme = OrbitTheme::get(cx).clone();
        theme.motion.animations = MotionPreference::On;
        theme.motion.character = SpringCharacter::Calm;
        theme.motion.speed = MotionSpeed::Snappy;
        crate::set_theme(theme, cx);
    });

    let (view, visual_cx) = cx.add_window_view(|_window, cx| ResizableListView {
        width: 200.0,
        highlight_state: cx.new(|cx| HoverHighlightGroupState::new(cx)),
    });

    visual_cx.update(|window, cx| {
        let _ = window.draw(cx);
        view.update(cx, |v, cx| {
            v.highlight_state
                .update(cx, |st, cx| st.set_active_key(Some(0), cx));
            cx.notify();
        });
        let _ = window.draw(cx);
    });

    // While geometry is settled at item 0, resizing the container from 200px -> 260px snaps width cleanly.
    visual_cx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.width = 260.0;
            cx.notify();
        });
        let _ = window.draw(cx);
    });
    let width_after_settled_resize = view.read_with(visual_cx, |v, cx| {
        v.highlight_state.read(cx).highlight().rect().width
    });
    assert_eq!(
        width_after_settled_resize, 260.0,
        "settled highlight must snap to resized container width without spring wobble"
    );

    // Let opacity cross threshold, start gliding to item 3, then resize to 300px mid-glide.
    visual_cx.update(|window, cx| {
        for _ in 0..3 {
            let _ = window.draw(cx);
        }
        view.update(cx, |v, cx| {
            v.highlight_state
                .update(cx, |st, cx| st.set_active_key(Some(3), cx));
            cx.notify();
        });
        let _ = window.draw(cx);
        view.update(cx, |v, cx| {
            v.width = 300.0;
            cx.notify();
        });
        let _ = window.draw(cx);
    });

    let (target_after_mid_resize, current_width) = view.read_with(visual_cx, |v, cx| {
        let h = v.highlight_state.read(cx).highlight();
        (h.target_rect(), h.rect().width)
    });
    assert_eq!(
        target_after_mid_resize.map(|r| r.width),
        Some(300.0),
        "mid-glide resize must update target width smoothly"
    );
    assert!(
        current_width < 300.0,
        "mid-glide resize should animate width smoothly rather than snapping (got {current_width})"
    );
}
