use gpui::TestAppContext;

use super::{
    MotionClock, MotionConfig, MotionPreference, MotionSpeed, SpringCharacter, SpringConfig,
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
