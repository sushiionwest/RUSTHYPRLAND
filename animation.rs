use crate::{GlassProperties, LiquidMotion};
use std::time::Duration;

/// Centralized animation constants for consistent timing across all effects
pub struct AnimationConstants;

impl AnimationConstants {
    pub const DURATION_FAST: Duration = Duration::from_millis(150);
    pub const DURATION_NORMAL: Duration = Duration::from_millis(300);
    pub const DURATION_SLOW: Duration = Duration::from_millis(500);
    pub const DURATION_EXTRA_SLOW: Duration = Duration::from_millis(800);
    
    // Standard easing curves matching CSS design tokens
    pub const EASING_STANDARD: [f32; 4] = [0.4, 0.0, 0.2, 1.0];
    pub const EASING_DECELERATE: [f32; 4] = [0.0, 0.0, 0.2, 1.0];
    pub const EASING_ACCELERATE: [f32; 4] = [0.4, 0.0, 1.0, 1.0];
    pub const EASING_SHARP: [f32; 4] = [0.4, 0.0, 0.6, 1.0];
    
    // Mathematical constants
    pub const TWO_PI: f32 = 2.0 * std::f32::consts::PI;
    pub const HALF_PI: f32 = std::f32::consts::PI * 0.5;
}

pub struct AnimationCurve {
    pub keyframes: Vec<Keyframe>,
    pub duration: Duration,
    pub loop_mode: LoopMode,
}

#[derive(Debug, Clone)]
pub struct Keyframe {
    pub time: f32,
    pub value: f32,
    pub easing: EasingFunction,
}

#[derive(Debug, Clone, Copy)]
pub enum EasingFunction {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Bounce,
    Elastic,
    Back,
}

#[derive(Debug, Clone, Copy)]
pub enum LoopMode {
    Once,
    Loop,
    PingPong,
}

impl AnimationCurve {
    pub fn new(duration: Duration) -> Self {
        Self {
            keyframes: Vec::new(),
            duration,
            loop_mode: LoopMode::Once,
        }
    }

    pub fn add_keyframe(&mut self, time: f32, value: f32, easing: EasingFunction) {
        self.keyframes.push(Keyframe { time, value, easing });
        self.keyframes.sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap());
    }

    pub fn evaluate(&self, time: f32) -> f32 {
        if self.keyframes.is_empty() {
            return 0.0;
        }

        let normalized_time = match self.loop_mode {
            LoopMode::Once => (time / self.duration.as_secs_f32()).clamp(0.0, 1.0),
            LoopMode::Loop => (time / self.duration.as_secs_f32()) % 1.0,
            LoopMode::PingPong => {
                let t = (time / self.duration.as_secs_f32()) % 2.0;
                if t <= 1.0 { t } else { 2.0 - t }
            }
        };

        if self.keyframes.len() == 1 {
            return self.keyframes[0].value;
        }

        // Find surrounding keyframes
        let mut before_idx = 0;
        let mut after_idx = self.keyframes.len() - 1;

        for i in 0..self.keyframes.len() - 1 {
            if normalized_time >= self.keyframes[i].time && normalized_time <= self.keyframes[i + 1].time {
                before_idx = i;
                after_idx = i + 1;
                break;
            }
        }

        let before = &self.keyframes[before_idx];
        let after = &self.keyframes[after_idx];

        if before.time == after.time {
            return before.value;
        }

        let local_time = (normalized_time - before.time) / (after.time - before.time);
        let eased_time = self.apply_easing(local_time, before.easing);

        before.value + (after.value - before.value) * eased_time
    }

    fn apply_easing(&self, t: f32, easing: EasingFunction) -> f32 {
        match easing {
            EasingFunction::Linear => t,
            EasingFunction::EaseIn => t * t,
            EasingFunction::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
            EasingFunction::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - 2.0 * (1.0 - t) * (1.0 - t)
                }
            }
            EasingFunction::Bounce => {
                if t < 1.0 / 2.75 {
                    7.5625 * t * t
                } else if t < 2.0 / 2.75 {
                    let t = t - 1.5 / 2.75;
                    7.5625 * t * t + 0.75
                } else if t < 2.5 / 2.75 {
                    let t = t - 2.25 / 2.75;
                    7.5625 * t * t + 0.9375
                } else {
                    let t = t - 2.625 / 2.75;
                    7.5625 * t * t + 0.984375
                }
            }
            EasingFunction::Elastic => {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    let p = 0.3;
                    let s = p / 4.0;
                    -(2.0_f32.powf(10.0 * (t - 1.0)) * ((t - 1.0 - s) * (2.0 * std::f32::consts::PI) / p).sin())
                }
            }
            EasingFunction::Back => {
                let c1 = 1.70158;
                let c3 = c1 + 1.0;
                c3 * t * t * t - c1 * t * t
            }
        }
    }
}

pub struct GlassAnimator {
    opacity_curve: Option<AnimationCurve>,
    blur_curve: Option<AnimationCurve>,
    tint_curves: [Option<AnimationCurve>; 4], // RGBA
    viscosity_curve: Option<AnimationCurve>,
    flow_speed_curve: Option<AnimationCurve>,
}

impl GlassAnimator {
    pub fn new() -> Self {
        Self {
            opacity_curve: None,
            blur_curve: None,
            tint_curves: [None, None, None, None],
            viscosity_curve: None,
            flow_speed_curve: None,
        }
    }

    pub fn animate_opacity(&mut self, curve: AnimationCurve) {
        self.opacity_curve = Some(curve);
    }

    pub fn animate_blur(&mut self, curve: AnimationCurve) {
        self.blur_curve = Some(curve);
    }

    pub fn animate_tint_channel(&mut self, channel: usize, curve: AnimationCurve) {
        if channel < 4 {
            self.tint_curves[channel] = Some(curve);
        }
    }

    pub fn animate_viscosity(&mut self, curve: AnimationCurve) {
        self.viscosity_curve = Some(curve);
    }

    pub fn animate_flow_speed(&mut self, curve: AnimationCurve) {
        self.flow_speed_curve = Some(curve);
    }

    pub fn update(&self, time: f32, properties: &mut GlassProperties, motion: &mut LiquidMotion) {
        if let Some(ref curve) = self.opacity_curve {
            properties.opacity = curve.evaluate(time);
        }

        if let Some(ref curve) = self.blur_curve {
            properties.blur_radius = curve.evaluate(time);
        }

        for (i, curve_opt) in self.tint_curves.iter().enumerate() {
            if let Some(ref curve) = curve_opt {
                properties.tint[i] = curve.evaluate(time);
            }
        }

        if let Some(ref curve) = self.viscosity_curve {
            motion.viscosity = curve.evaluate(time);
        }

        if let Some(ref curve) = self.flow_speed_curve {
            motion.flow_speed = curve.evaluate(time);
        }
    }
}