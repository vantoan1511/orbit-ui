use std::time::Instant;

use gpui::{App, Rgba, Window};

const MAX_FRAME_DT_SECS: f32 = 0.05;
const MAX_SUBSTEP_SECS: f32 = 1.0 / 240.0;
const INITIAL_FRAME_DT_SECS: f32 = 1.0 / 60.0;
const MIN_MASS: f32 = 1e-3;
const MIN_EPSILON: f32 = 1e-5;

/// Physical parameters for a damped harmonic oscillator driving UI motion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringConfig {
    /// Hooke's law spring constant (higher = faster acceleration toward target).
    pub stiffness: f32,
    /// Viscous damping coefficient (higher = less oscillation / overshoot).
    pub damping: f32,
    /// Effective mass attached to the spring.
    pub mass: f32,
    /// Position tolerance below which the spring snaps cleanly to `target`.
    pub epsilon: f32,
}

impl SpringConfig {
    /// Crisp, high-responsiveness spring for tactile buttons, toggles, and hover lifts.
    pub const SNAPPY: Self = Self {
        stiffness: 420.0,
        damping: 32.0,
        mass: 1.0,
        epsilon: 0.001,
    };

    /// Near-critically damped spring for sliding tab pills, drawers, and surface transitions.
    pub const SMOOTH: Self = Self {
        stiffness: 260.0,
        damping: 28.0,
        mass: 1.0,
        epsilon: 0.001,
    };

    /// Relaxed spring for floating cards, ambient depth shifts, and large layout morphs.
    pub const GENTLE: Self = Self {
        stiffness: 170.0,
        damping: 22.0,
        mass: 1.0,
        epsilon: 0.001,
    };

    /// Playful underdamped spring for expandable islands and dock magnification.
    pub const BOUNCY: Self = Self {
        stiffness: 340.0,
        damping: 20.0,
        mass: 1.0,
        epsilon: 0.001,
    };

    /// Constructs a custom spring with mass `1.0` and default settling epsilon.
    pub const fn new(stiffness: f32, damping: f32) -> Self {
        Self {
            stiffness,
            damping,
            mass: 1.0,
            epsilon: 0.001,
        }
    }
}

impl Default for SpringConfig {
    fn default() -> Self {
        Self::SMOOTH
    }
}

/// Interruptible 1D spring value that preserves velocity across mid-flight target changes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringValue {
    value: f32,
    velocity: f32,
    target: f32,
    config: SpringConfig,
}

impl SpringValue {
    /// Creates a settled spring initialized at `initial`.
    pub const fn new(initial: f32, config: SpringConfig) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
            config,
        }
    }

    /// Current simulated position.
    pub const fn value(&self) -> f32 {
        self.value
    }

    /// Current simulated velocity in units per second.
    pub const fn velocity(&self) -> f32 {
        self.velocity
    }

    /// Current target position.
    pub const fn target(&self) -> f32 {
        self.target
    }

    /// Active physical parameters.
    pub const fn config(&self) -> SpringConfig {
        self.config
    }

    /// Returns `true` when the spring has come to rest at `target`.
    pub fn is_settled(&self) -> bool {
        let eps = self.config.epsilon.max(MIN_EPSILON);
        (self.value - self.target).abs() <= eps && self.velocity.abs() <= eps * 10.0
    }

    /// Updates the spring's target while preserving current position and momentum.
    pub fn set_target(&mut self, target: f32) {
        if target.is_finite() {
            self.target = target;
        }
    }

    /// Replaces spring parameters without resetting current position or velocity.
    pub fn set_config(&mut self, config: SpringConfig) {
        self.config = config;
    }

    /// Immediately settles the spring at `value` with zero velocity.
    pub fn snap(&mut self, value: f32) {
        if value.is_finite() {
            self.value = value;
            self.target = value;
            self.velocity = 0.0;
        }
    }

    /// Immediately settles the spring at its current target with zero velocity.
    pub fn snap_to_target(&mut self) {
        self.value = self.target;
        self.velocity = 0.0;
    }

    /// Adds an instantaneous velocity kick (useful for tactile click/press bounce).
    pub fn impulse(&mut self, delta_velocity: f32) {
        if delta_velocity.is_finite() {
            self.velocity += delta_velocity;
        }
    }

    /// Advances the simulation by `dt_secs` seconds.
    ///
    /// Returns `true` if the spring is still in motion and needs another frame.
    pub fn advance(&mut self, dt_secs: f32) -> bool {
        if self.is_settled() {
            self.snap_to_target();
            return false;
        }

        if !dt_secs.is_finite() || dt_secs <= 0.0 {
            return true;
        }

        let stiffness = self.config.stiffness.max(0.0);
        let damping = self.config.damping.max(0.0);
        let mass = self.config.mass.max(MIN_MASS);

        // Clamp long stalls (e.g. window drag or sleep) and substep at 240Hz for unconditional stability.
        let mut remaining = dt_secs.min(MAX_FRAME_DT_SECS);
        while remaining > 0.0 {
            let step = remaining.min(MAX_SUBSTEP_SECS);
            let displacement = self.value - self.target;
            let force = -stiffness * displacement - damping * self.velocity;
            let accel = force / mass;
            self.velocity += accel * step;
            self.value += self.velocity * step;
            remaining -= step;
        }

        if self.is_settled() {
            self.snap_to_target();
            false
        } else {
            true
        }
    }
}

/// User preference for whether motion simulations animate or snap immediately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MotionPreference {
    /// Follow the operating system's reduce-motion accessibility setting.
    #[default]
    System,
    /// Always animate springs regardless of OS reduce-motion.
    On,
    /// Always snap immediately to targets with zero animation frames.
    Off,
}

impl MotionPreference {
    /// Returns `true` when animations should be suppressed for the current platform state.
    pub const fn should_reduce(self, os_reduce_motion: bool) -> bool {
        match self {
            Self::System => os_reduce_motion,
            Self::On => false,
            Self::Off => true,
        }
    }
}

/// Qualitative spring feel (damping ratio).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SpringCharacter {
    /// Playful underdamped spring with subtle tactile overshoot.
    #[default]
    Springy,
    /// Critically damped glide with zero overshoot.
    Calm,
}

/// Overall spring response pace (stiffness scale).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MotionSpeed {
    Relaxed,
    #[default]
    Normal,
    Snappy,
}

/// High-level user-configurable motion settings matching Smooth's 2-axis spring model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MotionConfig {
    pub animations: MotionPreference,
    pub character: SpringCharacter,
    pub speed: MotionSpeed,
}

impl MotionConfig {
    /// Resolves a physically tuned [`SpringConfig`] from `character` (damping ratio) and `speed` (stiffness).
    pub fn resolve_spring(self) -> SpringConfig {
        let stiffness = match self.speed {
            MotionSpeed::Relaxed => 170.0_f32,
            MotionSpeed::Normal => 290.0_f32,
            MotionSpeed::Snappy => 460.0_f32,
        };
        let damping_ratio = match self.character {
            SpringCharacter::Springy => 0.62_f32,
            SpringCharacter::Calm => 1.02_f32,
        };
        let damping = 2.0 * damping_ratio * stiffness.sqrt();
        SpringConfig::new(stiffness, damping)
    }

    /// Resolves a critically damped exit spring matching `self.speed` so exiting overlays
    /// fade out cleanly without oscillating back into visibility under `SpringCharacter::Springy`.
    pub fn resolve_exit_spring(self) -> SpringConfig {
        let stiffness = match self.speed {
            MotionSpeed::Relaxed => 200.0_f32,
            MotionSpeed::Normal => 340.0_f32,
            MotionSpeed::Snappy => 520.0_f32,
        };
        let damping = 2.0 * 1.04_f32 * stiffness.sqrt();
        SpringConfig::new(stiffness, damping)
    }
}

/// Lifecycle phase for an animated overlay surface (`Dialog`, `AlertDialog`, `Sheet`, `Popover`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OverlayPhase {
    #[default]
    Closed,
    Entering,
    Open,
    Exiting,
}

/// Interruptible spring-backed enter/exit state machine for overlays.
///
/// Tracks `Closed → Entering → Open → Exiting → Closed`, blocks duplicate close triggers
/// while exiting, preserves velocity across mid-exit re-open interruptions, and snaps
/// cleanly when reduced motion is active.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OverlayTransition {
    phase: OverlayPhase,
    spring: SpringValue,
}

impl OverlayTransition {
    /// Creates a settled closed transition initialized at `0.0`.
    pub const fn closed(config: SpringConfig) -> Self {
        Self {
            phase: OverlayPhase::Closed,
            spring: SpringValue::new(0.0, config),
        }
    }

    /// Creates a transition that immediately begins opening under `motion` and `os_reduce_motion`.
    pub fn opening(motion: MotionConfig, os_reduce_motion: bool) -> Self {
        let mut transition = Self::closed(motion.resolve_spring());
        transition.open(motion, os_reduce_motion);
        transition
    }

    pub const fn phase(&self) -> OverlayPhase {
        self.phase
    }

    pub const fn progress(&self) -> f32 {
        self.spring.value()
    }

    pub const fn velocity(&self) -> f32 {
        self.spring.velocity()
    }

    pub const fn is_logical_open(&self) -> bool {
        matches!(self.phase, OverlayPhase::Entering | OverlayPhase::Open)
    }

    pub const fn is_mounted(&self) -> bool {
        !matches!(self.phase, OverlayPhase::Closed)
    }

    pub const fn is_exiting(&self) -> bool {
        matches!(self.phase, OverlayPhase::Exiting)
    }

    pub fn spring_mut(&mut self) -> &mut SpringValue {
        &mut self.spring
    }

    /// Updates the underlying spring parameters to match `motion` for the active phase.
    pub fn sync_config(&mut self, motion: MotionConfig) {
        let config = if self.phase == OverlayPhase::Exiting {
            motion.resolve_exit_spring()
        } else {
            motion.resolve_spring()
        };
        self.spring.set_config(config);
    }

    /// Transitions to `Entering` (or `Open` immediately when reduced motion is active).
    /// When called during `Exiting`, preserves current position and velocity for smooth reversal.
    pub fn open(&mut self, motion: MotionConfig, os_reduce_motion: bool) {
        if motion.animations.should_reduce(os_reduce_motion) {
            self.spring.set_config(motion.resolve_spring());
            self.spring.snap(1.0);
            self.phase = OverlayPhase::Open;
            return;
        }

        self.spring.set_config(motion.resolve_spring());
        if self.phase == OverlayPhase::Closed {
            self.spring.snap(0.0);
        }
        self.spring.set_target(1.0);
        self.phase = if self.spring.is_settled() {
            OverlayPhase::Open
        } else {
            OverlayPhase::Entering
        };
    }

    /// Transitions an open/entering overlay into `Exiting` (or `Closed` when reduced motion is active).
    /// Returns `false` if already `Exiting` or `Closed` (blocking duplicate dismiss triggers).
    pub fn close(&mut self, motion: MotionConfig, os_reduce_motion: bool) -> bool {
        if !self.is_logical_open() {
            return false;
        }

        if motion.animations.should_reduce(os_reduce_motion) {
            self.spring.set_config(motion.resolve_exit_spring());
            self.spring.snap(0.0);
            self.phase = OverlayPhase::Closed;
            return true;
        }

        self.spring.set_config(motion.resolve_exit_spring());
        self.spring.set_target(0.0);
        self.phase = if self.spring.is_settled() {
            OverlayPhase::Closed
        } else {
            OverlayPhase::Exiting
        };
        true
    }

    /// Reconciles `phase` after `MotionClock::tick_with_preference` or `SpringValue::advance`.
    /// Returns `true` iff this call transitioned `Exiting → Closed` (signal to unmount).
    pub fn sync_phase_after_tick(&mut self) -> bool {
        match self.phase {
            OverlayPhase::Entering
                if self.spring.is_settled() && self.spring.target() >= 0.5 =>
            {
                self.phase = OverlayPhase::Open;
                false
            }
            OverlayPhase::Exiting
                if self.spring.is_settled()
                    || (self.spring.value() <= 0.002 && self.spring.velocity() <= 0.0) =>
            {
                self.spring.snap(0.0);
                self.phase = OverlayPhase::Closed;
                true
            }
            _ => false,
        }
    }

    /// Deterministic single-step advance helper (syncs config, snaps on reduced motion, steps spring, syncs phase).
    /// Returns `true` while still animating.
    pub fn advance(
        &mut self,
        dt_secs: f32,
        motion: MotionConfig,
        os_reduce_motion: bool,
    ) -> bool {
        self.sync_config(motion);
        if motion.animations.should_reduce(os_reduce_motion) {
            self.spring.snap_to_target();
            self.sync_phase_after_tick();
            return false;
        }

        let still_moving = self.spring.advance(dt_secs);
        self.sync_phase_after_tick();
        still_moving && matches!(self.phase, OverlayPhase::Entering | OverlayPhase::Exiting)
    }
}

/// Frame-paced driver that advances a set of [`SpringValue`]s inside a GPUI `Render` method
/// and schedules follow-up animation frames only while at least one spring is still moving.
#[derive(Debug, Default)]
pub struct MotionClock {
    last_tick: Option<Instant>,
}

impl MotionClock {
    /// Creates an idle clock with no active animation timestamp.
    pub const fn new() -> Self {
        Self { last_tick: None }
    }

    /// Advances all `springs` for the current frame, respecting [`App::reduce_motion`].
    pub fn tick(
        &mut self,
        springs: &mut [&mut SpringValue],
        window: &Window,
        cx: &App,
    ) -> bool {
        self.tick_with_preference(springs, MotionPreference::System, window, cx)
    }

    /// Advances all `springs` using an explicit [`MotionPreference`] override.
    pub fn tick_with_preference(
        &mut self,
        springs: &mut [&mut SpringValue],
        preference: MotionPreference,
        window: &Window,
        cx: &App,
    ) -> bool {
        if preference.should_reduce(cx.reduce_motion()) {
            for spring in springs.iter_mut() {
                spring.snap_to_target();
            }
            self.last_tick = None;
            return false;
        }

        let has_pending = springs.iter().any(|spring| !spring.is_settled());
        if !has_pending {
            self.last_tick = None;
            return false;
        }

        let now = Instant::now();
        let dt = self.last_tick.map_or(INITIAL_FRAME_DT_SECS, |prev| {
            now.saturating_duration_since(prev)
                .as_secs_f32()
                .clamp(1.0 / 1000.0, MAX_FRAME_DT_SECS)
        });

        let mut any_active = false;
        for spring in springs.iter_mut() {
            if spring.advance(dt) {
                any_active = true;
            }
        }

        if any_active {
            self.last_tick = Some(now);
            window.request_animation_frame();
        } else {
            self.last_tick = None;
        }

        any_active
    }
}

/// Linearly interpolates between `from` and `to` using an unclamped factor `t`
/// (allowing spring overshoot on geometry values).
#[inline]
pub fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// Linearly interpolates two `Rgba` colors with channels safely clamped to `0.0..=1.0`.
#[inline]
pub fn lerp_rgba(from: Rgba, to: Rgba, t: f32) -> Rgba {
    let clamped = t.clamp(0.0, 1.0);
    Rgba {
        r: lerp(from.r, to.r, clamped).clamp(0.0, 1.0),
        g: lerp(from.g, to.g, clamped).clamp(0.0, 1.0),
        b: lerp(from.b, to.b, clamped).clamp(0.0, 1.0),
        a: lerp(from.a, to.a, clamped).clamp(0.0, 1.0),
    }
}

#[cfg(test)]
#[path = "../tests/motion.rs"]
mod tests;
