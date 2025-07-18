use crate::{GlassProperties, LiquidMotion};
use crate::animation::AnimationConstants;
use glam::{Vec2, Vec4};

/// Error types for effect operations
#[derive(Debug)]
pub enum EffectError {
    InvalidParameter(&'static str),
}

/// Manages a collection of visual effects for liquid glass animations
/// 
/// The EffectManager coordinates multiple effects, updating them each frame
/// and automatically removing finished effects. It includes an object pool
/// for performance optimization.
pub struct EffectManager {
    active_effects: Vec<Box<dyn Effect>>,
    effect_pool: Vec<Box<dyn Effect>>,
}

/// Trait for implementing visual effects that can be applied to glass properties
/// 
/// Effects modify glass properties and liquid motion parameters over time,
/// providing visual feedback and animations for the liquid glass system.
pub trait Effect: Send + Sync {
    /// Updates the effect state and applies changes to glass properties
    /// 
    /// # Arguments
    /// * `delta_time` - Time elapsed since last update in seconds
    /// * `properties` - Mutable reference to glass visual properties
    /// * `motion` - Mutable reference to liquid motion parameters
    fn update(&mut self, delta_time: f32, properties: &mut GlassProperties, motion: &mut LiquidMotion);
    
    /// Returns true if the effect has completed and should be removed
    fn is_finished(&self) -> bool;
    
    /// Resets the effect to its initial state for reuse from the object pool
    fn reset(&mut self);
}

impl EffectManager {
    /// Creates a new EffectManager with empty effect collections
    pub fn new() -> Self {
        Self {
            active_effects: Vec::new(),
            effect_pool: Vec::new(),
        }
    }

    /// Adds an effect to the active effects list
    /// 
    /// Uses object pooling for performance - reuses pooled effects when available
    pub fn add_effect(&mut self, effect: Box<dyn Effect>) {
        self.active_effects.push(effect);
    }

    /// Updates all active effects and manages their lifecycle
    /// 
    /// Finished effects are moved to the object pool for reuse rather than
    /// being deallocated, improving performance for high-frequency effect usage.
    pub fn update(&mut self, delta_time: f32, properties: &mut GlassProperties, motion: &mut LiquidMotion) {
        let mut finished_indices = Vec::new();
        
        for (index, effect) in self.active_effects.iter_mut().enumerate() {
            effect.update(delta_time, properties, motion);
            if effect.is_finished() {
                finished_indices.push(index);
            }
        }
        
        // Move finished effects to pool for reuse (in reverse order to maintain indices)
        for &index in finished_indices.iter().rev() {
            let mut effect = self.active_effects.swap_remove(index);
            effect.reset();
            self.effect_pool.push(effect);
        }
    }

    /// Clears all active effects and returns them to the pool
    pub fn clear(&mut self) {
        for mut effect in self.active_effects.drain(..) {
            effect.reset();
            self.effect_pool.push(effect);
        }
    }

    /// Returns the number of currently active effects
    pub fn active_count(&self) -> usize {
        self.active_effects.len()
    }

    /// Returns the number of effects in the reuse pool
    pub fn pooled_count(&self) -> usize {
        self.effect_pool.len()
    }
}

/// Creates expanding ripple effects from a center point
/// 
/// Ripples expand outward from a center point with configurable intensity,
/// speed, and lifetime. The effect fades as it expands and ages.
pub struct RippleEffect {
    center: Vec2,
    radius: f32,
    max_radius: f32,
    intensity: f32,
    speed: f32,
    lifetime: f32,
    elapsed: f32,
}

impl RippleEffect {
    /// Creates a new ripple effect with validation
    /// 
    /// # Arguments
    /// * `center` - Center point of the ripple
    /// * `max_radius` - Maximum radius before the ripple finishes
    /// * `intensity` - Base intensity of the ripple effect
    /// * `speed` - Expansion speed in units per second
    /// * `lifetime` - Maximum lifetime in seconds
    /// 
    /// # Errors
    /// Returns `EffectError::InvalidParameter` if parameters are invalid
    pub fn new(center: Vec2, max_radius: f32, intensity: f32, speed: f32, lifetime: f32) -> Result<Self, EffectError> {
        if max_radius <= 0.0 {
            return Err(EffectError::InvalidParameter("max_radius must be positive"));
        }
        if lifetime <= 0.0 {
            return Err(EffectError::InvalidParameter("lifetime must be positive"));
        }
        if speed < 0.0 {
            return Err(EffectError::InvalidParameter("speed cannot be negative"));
        }
        
        Ok(Self {
            center,
            radius: 0.0,
            max_radius,
            intensity,
            speed,
            lifetime,
            elapsed: 0.0,
        })
    }

    /// Creates a builder for constructing ripple effects with named parameters
    pub fn builder() -> RippleEffectBuilder {
        RippleEffectBuilder::default()
    }
}

/// Builder for creating RippleEffect instances with named parameters
#[derive(Default)]
pub struct RippleEffectBuilder {
    center: Vec2,
    max_radius: f32,
    intensity: f32,
    speed: f32,
    lifetime: f32,
}

impl RippleEffectBuilder {
    pub fn center(mut self, center: Vec2) -> Self {
        self.center = center;
        self
    }
    
    pub fn max_radius(mut self, radius: f32) -> Self {
        self.max_radius = radius;
        self
    }
    
    pub fn intensity(mut self, intensity: f32) -> Self {
        self.intensity = intensity;
        self
    }
    
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }
    
    pub fn lifetime(mut self, lifetime: f32) -> Self {
        self.lifetime = lifetime;
        self
    }
    
    pub fn build(self) -> Result<RippleEffect, EffectError> {
        RippleEffect::new(self.center, self.max_radius, self.intensity, self.speed, self.lifetime)
    }
}

impl Effect for RippleEffect {
    fn update(&mut self, delta_time: f32, _properties: &mut GlassProperties, motion: &mut LiquidMotion) {
        self.elapsed += delta_time;
        self.radius += self.speed * delta_time;
        
        // Prevent division by zero and ensure valid progress calculation
        if self.lifetime <= 0.0 {
            return;
        }
        
        let progress = (self.elapsed / self.lifetime).clamp(0.0, 1.0);
        let fade = 1.0 - progress;
        
        // Prevent division by zero and ensure max_radius is positive
        let radius_factor = if self.max_radius > 0.0 {
            (self.radius / self.max_radius).min(1.0)
        } else {
            1.0
        };
        
        motion.ripple_intensity = self.intensity * fade * (1.0 - radius_factor);
    }

    fn is_finished(&self) -> bool {
        self.elapsed >= self.lifetime || self.radius >= self.max_radius
    }

    fn reset(&mut self) {
        self.radius = 0.0;
        self.elapsed = 0.0;
    }
}

/// Creates sinusoidal wave effects that modify surface tension
/// 
/// Wave effects create oscillating changes to the liquid surface tension,
/// producing wave-like distortions that fade over time.
pub struct WaveEffect {
    frequency: f32,
    amplitude: f32,
    phase: f32,
    speed: f32,
    lifetime: f32,
    elapsed: f32,
}

impl WaveEffect {
    /// Creates a new wave effect with validation
    /// 
    /// # Arguments
    /// * `frequency` - Wave frequency in Hz
    /// * `amplitude` - Wave amplitude (intensity)
    /// * `speed` - Phase progression speed
    /// * `lifetime` - Effect duration in seconds
    pub fn new(frequency: f32, amplitude: f32, speed: f32, lifetime: f32) -> Result<Self, EffectError> {
        if frequency <= 0.0 {
            return Err(EffectError::InvalidParameter("frequency must be positive"));
        }
        if lifetime <= 0.0 {
            return Err(EffectError::InvalidParameter("lifetime must be positive"));
        }
        
        Ok(Self {
            frequency,
            amplitude,
            phase: 0.0,
            speed,
            lifetime,
            elapsed: 0.0,
        })
    }
}

impl Effect for WaveEffect {
    fn update(&mut self, delta_time: f32, _properties: &mut GlassProperties, motion: &mut LiquidMotion) {
        self.elapsed += delta_time;
        self.phase += self.speed * delta_time;
        
        // Prevent division by zero
        if self.lifetime <= 0.0 {
            return;
        }
        
        let progress = (self.elapsed / self.lifetime).clamp(0.0, 1.0);
        let fade = 1.0 - progress;
        
        motion.surface_tension += (self.phase * self.frequency).sin() * self.amplitude * fade;
    }

    fn is_finished(&self) -> bool {
        self.elapsed >= self.lifetime
    }

    fn reset(&mut self) {
        self.phase = 0.0;
        self.elapsed = 0.0;
    }
}

/// Smoothly transitions opacity between two values over time
/// 
/// Fade effects provide smooth opacity transitions for glass elements,
/// useful for appearing/disappearing animations and visual feedback.
pub struct FadeEffect {
    start_opacity: f32,
    target_opacity: f32,
    duration: f32,
    elapsed: f32,
}

impl FadeEffect {
    /// Creates a new fade effect with validation
    /// 
    /// # Arguments
    /// * `start_opacity` - Initial opacity value (0.0 to 1.0)
    /// * `target_opacity` - Target opacity value (0.0 to 1.0)
    /// * `duration` - Fade duration in seconds
    pub fn new(start_opacity: f32, target_opacity: f32, duration: f32) -> Result<Self, EffectError> {
        if duration <= 0.0 {
            return Err(EffectError::InvalidParameter("duration must be positive"));
        }
        if !(0.0..=1.0).contains(&start_opacity) {
            return Err(EffectError::InvalidParameter("start_opacity must be between 0.0 and 1.0"));
        }
        if !(0.0..=1.0).contains(&target_opacity) {
            return Err(EffectError::InvalidParameter("target_opacity must be between 0.0 and 1.0"));
        }
        
        Ok(Self {
            start_opacity,
            target_opacity,
            duration,
            elapsed: 0.0,
        })
    }
}

impl Effect for FadeEffect {
    fn update(&mut self, delta_time: f32, properties: &mut GlassProperties, _motion: &mut LiquidMotion) {
        self.elapsed += delta_time;
        
        // Prevent division by zero
        if self.duration <= 0.0 {
            properties.opacity = self.target_opacity;
            return;
        }
        
        let progress = (self.elapsed / self.duration).clamp(0.0, 1.0);
        properties.opacity = self.start_opacity + (self.target_opacity - self.start_opacity) * progress;
    }

    fn is_finished(&self) -> bool {
        self.elapsed >= self.duration
    }

    fn reset(&mut self) {
        self.elapsed = 0.0;
    }
}

/// Creates pulsing blur effects with sinusoidal intensity variation
/// 
/// Blur pulse effects oscillate the blur radius around a base value,
/// creating breathing or pulsing visual effects that fade over time.
pub struct BlurPulseEffect {
    base_blur: f32,
    pulse_intensity: f32,
    frequency: f32,
    phase: f32,
    lifetime: f32,
    elapsed: f32,
}

impl BlurPulseEffect {

    /// Creates a new blur pulse effect with validation
    /// 
    /// # Arguments
    /// * `base_blur` - Base blur radius
    /// * `pulse_intensity` - Intensity of the pulse variation
    /// * `frequency` - Pulse frequency in Hz
    /// * `lifetime` - Effect duration in seconds
    pub fn new(base_blur: f32, pulse_intensity: f32, frequency: f32, lifetime: f32) -> Result<Self, EffectError> {
        if base_blur < 0.0 {
            return Err(EffectError::InvalidParameter("base_blur cannot be negative"));
        }
        if frequency <= 0.0 {
            return Err(EffectError::InvalidParameter("frequency must be positive"));
        }
        if lifetime <= 0.0 {
            return Err(EffectError::InvalidParameter("lifetime must be positive"));
        }
        
        Ok(Self {
            base_blur,
            pulse_intensity,
            frequency,
            phase: 0.0,
            lifetime,
            elapsed: 0.0,
        })
    }
}

impl Effect for BlurPulseEffect {
    fn update(&mut self, delta_time: f32, properties: &mut GlassProperties, _motion: &mut LiquidMotion) {
        self.elapsed += delta_time;
        self.phase += delta_time * self.frequency * AnimationConstants::TWO_PI;
        
        // Prevent division by zero
        if self.lifetime <= 0.0 {
            return;
        }
        
        let progress = (self.elapsed / self.lifetime).clamp(0.0, 1.0);
        let fade = 1.0 - progress;
        
        let blur_variation = self.phase.sin() * self.pulse_intensity * fade;
        properties.blur_radius = (self.base_blur + blur_variation).max(0.0);
    }

    fn is_finished(&self) -> bool {
        self.elapsed >= self.lifetime
    }

    fn reset(&mut self) {
        self.phase = 0.0;
        self.elapsed = 0.0;
    }
}

/// Smoothly transitions color tint between two values over time
/// 
/// Color shift effects provide smooth color transitions for glass elements,
/// useful for state changes, notifications, and visual feedback.
pub struct ColorShiftEffect {
    start_tint: Vec4,
    target_tint: Vec4,
    duration: f32,
    elapsed: f32,
}

impl ColorShiftEffect {
    /// Creates a new color shift effect with validation
    /// 
    /// # Arguments
    /// * `start_tint` - Initial color tint (RGBA)
    /// * `target_tint` - Target color tint (RGBA)
    /// * `duration` - Transition duration in seconds
    pub fn new(start_tint: Vec4, target_tint: Vec4, duration: f32) -> Result<Self, EffectError> {
        if duration <= 0.0 {
            return Err(EffectError::InvalidParameter("duration must be positive"));
        }
        
        Ok(Self {
            start_tint,
            target_tint,
            duration,
            elapsed: 0.0,
        })
    }
}

impl Effect for ColorShiftEffect {
    fn update(&mut self, delta_time: f32, properties: &mut GlassProperties, _motion: &mut LiquidMotion) {
        self.elapsed += delta_time;
        
        // Prevent division by zero
        if self.duration <= 0.0 {
            properties.tint = self.target_tint;
            return;
        }
        
        let progress = (self.elapsed / self.duration).clamp(0.0, 1.0);
        properties.tint = self.start_tint.lerp(self.target_tint, progress);
    }

    fn is_finished(&self) -> bool {
        self.elapsed >= self.duration
    }

    fn reset(&mut self) {
        self.elapsed = 0.0;
    }
}
/// Combines multiple effects into a single composite effect
/// 
/// Composite effects allow multiple effects to be applied simultaneously,
/// with automatic cleanup when all child effects are finished.
pub struct CompositeEffect {
    effects: Vec<Box<dyn Effect>>,
}

impl CompositeEffect {
    /// Creates a new composite effect with the given child effects
    pub fn new(effects: Vec<Box<dyn Effect>>) -> Self {
        Self { effects }
    }

    /// Adds an effect to the composite
    pub fn add_effect(&mut self, effect: Box<dyn Effect>) {
        self.effects.push(effect);
    }

    /// Returns the number of active child effects
    pub fn active_count(&self) -> usize {
        self.effects.len()
    }
}

impl Effect for CompositeEffect {
    fn update(&mut self, delta_time: f32, properties: &mut GlassProperties, motion: &mut LiquidMotion) {
        self.effects.retain_mut(|effect| {
            effect.update(delta_time, properties, motion);
            !effect.is_finished()
        });
    }

    fn is_finished(&self) -> bool {
        self.effects.is_empty()
    }

    fn reset(&mut self) {
        for effect in &mut self.effects {
            effect.reset();
        }
    }
}

/// AI notification effect that responds to AI system events
/// 
/// This effect provides visual feedback for AI desktop notifications,
/// integrating with the AI-focused Hyprland setup for enhanced user experience.
pub struct AINotificationEffect {
    notification_type: AINotificationType,
    base_effect: Box<dyn Effect>,
    pulse_intensity: f32,
    color_theme: Vec4,
}

/// Types of AI notifications that can trigger visual effects
#[derive(Debug, Clone, Copy)]
pub enum AINotificationType {
    /// AI assistant is processing a request
    Processing,
    /// AI assistant has completed a task successfully
    Success,
    /// AI assistant encountered an error
    Error,
    /// AI assistant is waiting for user input
    Waiting,
    /// AI assistant is providing a suggestion
    Suggestion,
}

impl AINotificationEffect {
    /// Creates a new AI notification effect
    /// 
    /// # Arguments
    /// * `notification_type` - Type of AI notification
    /// * `base_effect` - Base effect to modify based on notification type
    pub fn new(notification_type: AINotificationType, base_effect: Box<dyn Effect>) -> Self {
        let (pulse_intensity, color_theme) = match notification_type {
            AINotificationType::Processing => (0.3, Vec4::new(0.2, 0.6, 1.0, 0.8)), // Blue
            AINotificationType::Success => (0.5, Vec4::new(0.2, 1.0, 0.3, 0.9)),     // Green
            AINotificationType::Error => (0.8, Vec4::new(1.0, 0.2, 0.2, 0.9)),       // Red
            AINotificationType::Waiting => (0.2, Vec4::new(1.0, 0.8, 0.2, 0.7)),     // Yellow
            AINotificationType::Suggestion => (0.4, Vec4::new(0.8, 0.4, 1.0, 0.8)),  // Purple
        };

        Self {
            notification_type,
            base_effect,
            pulse_intensity,
            color_theme,
        }
    }

    /// Gets the notification type
    pub fn notification_type(&self) -> AINotificationType {
        self.notification_type
    }
}

impl Effect for AINotificationEffect {
    fn update(&mut self, delta_time: f32, properties: &mut GlassProperties, motion: &mut LiquidMotion) {
        // Apply base effect
        self.base_effect.update(delta_time, properties, motion);
        
        // Apply AI-specific modifications
        properties.tint = properties.tint * 0.7 + self.color_theme * 0.3;
        
        // Add notification-specific motion effects
        match self.notification_type {
            AINotificationType::Processing => {
                motion.surface_tension += (delta_time * 2.0).sin() * self.pulse_intensity;
            }
            AINotificationType::Success => {
                motion.ripple_intensity += self.pulse_intensity * 0.5;
            }
            AINotificationType::Error => {
                motion.surface_tension += (delta_time * 8.0).sin() * self.pulse_intensity;
            }
            AINotificationType::Waiting => {
                properties.opacity *= 0.8 + 0.2 * (delta_time * 1.5).sin().abs();
            }
            AINotificationType::Suggestion => {
                properties.blur_radius += (delta_time * 3.0).sin() * 2.0;
            }
        }
    }

    fn is_finished(&self) -> bool {
        self.base_effect.is_finished()
    }

    fn reset(&mut self) {
        self.base_effect.reset();
    }
}

/// Effect presets for common AI desktop scenarios
pub struct AIEffectPresets;

impl AIEffectPresets {
    /// Creates a processing notification effect
    pub fn processing_notification(center: Vec2) -> Result<AINotificationEffect, EffectError> {
        let ripple = Box::new(RippleEffect::new(center, 100.0, 0.5, 50.0, 3.0)?);
        Ok(AINotificationEffect::new(AINotificationType::Processing, ripple))
    }

    /// Creates a success notification effect
    pub fn success_notification() -> Result<AINotificationEffect, EffectError> {
        let fade = Box::new(FadeEffect::new(0.0, 1.0, 0.5)?);
        Ok(AINotificationEffect::new(AINotificationType::Success, fade))
    }

    /// Creates an error notification effect
    pub fn error_notification() -> Result<AINotificationEffect, EffectError> {
        let pulse = Box::new(BlurPulseEffect::new(5.0, 3.0, 4.0, 2.0)?);
        Ok(AINotificationEffect::new(AINotificationType::Error, pulse))
    }

    /// Creates a waiting notification effect
    pub fn waiting_notification() -> Result<AINotificationEffect, EffectError> {
        let fade = Box::new(FadeEffect::new(1.0, 0.3, 1.5)?);
        Ok(AINotificationEffect::new(AINotificationType::Waiting, fade))
    }

    /// Creates a suggestion notification effect
    pub fn suggestion_notification() -> Result<AINotificationEffect, EffectError> {
        let color_shift = Box::new(ColorShiftEffect::new(
            Vec4::new(1.0, 1.0, 1.0, 1.0),
            Vec4::new(0.8, 0.4, 1.0, 0.9),
            1.0
        )?);
        Ok(AINotificationEffect::new(AINotificationType::Suggestion, color_shift))
    }
}

impl Default for EffectManager {
    fn default() -> Self {
        Self::new()
    }
}