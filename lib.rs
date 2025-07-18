pub mod glass;
pub mod animation;
pub mod effects;
pub mod renderer;

pub use glass::*;
pub use animation::*;
pub use effects::*;
pub use renderer::*;

use glam::Vec4;

#[derive(Debug, Clone, Copy)]
pub struct GlassProperties {
    pub opacity: f32,
    pub blur_radius: f32,
    pub refraction_index: f32,
    pub tint: Vec4,
    pub thickness: f32,
}

impl Default for GlassProperties {
    fn default() -> Self {
        Self {
            opacity: 0.8,
            blur_radius: 10.0,
            refraction_index: 1.5,
            tint: Vec4::new(1.0, 1.0, 1.0, 0.1),
            thickness: 2.0,
        }
    }
}

impl GlassProperties {
    /// Glass properties optimized for status bars
    pub fn status_bar() -> Self {
        Self {
            opacity: 0.85,
            blur_radius: 20.0,
            refraction_index: 1.52,
            tint: Vec4::new(0.95, 0.98, 1.0, 0.12),
            thickness: 3.0,
        }
    }
    
    /// Glass properties for notification panels
    pub fn notification() -> Self {
        Self {
            opacity: 0.90,
            blur_radius: 15.0,
            refraction_index: 1.45,
            tint: Vec4::new(0.9, 0.95, 1.0, 0.15),
            thickness: 2.0,
        }
    }
    
    /// Glass properties for modal dialogs
    pub fn modal() -> Self {
        Self {
            opacity: 0.95,
            blur_radius: 25.0,
            refraction_index: 1.6,
            tint: Vec4::new(0.92, 0.96, 1.0, 0.18),
            thickness: 4.0,
        }
    }
    
    /// Glass properties for subtle overlays
    pub fn overlay() -> Self {
        Self {
            opacity: 0.75,
            blur_radius: 12.0,
            refraction_index: 1.4,
            tint: Vec4::new(0.98, 0.99, 1.0, 0.08),
            thickness: 1.5,
        }
    }
    
    /// Glass properties for window decorations
    pub fn window_decoration() -> Self {
        Self {
            opacity: 0.88,
            blur_radius: 18.0,
            refraction_index: 1.48,
            tint: Vec4::new(0.93, 0.97, 1.0, 0.14),
            thickness: 2.5,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LiquidMotion {
    pub viscosity: f32,
    pub surface_tension: f32,
    pub flow_speed: f32,
    pub ripple_intensity: f32,
}

impl Default for LiquidMotion {
    fn default() -> Self {
        Self {
            viscosity: 0.8,
            surface_tension: 0.3,
            flow_speed: 1.0,
            ripple_intensity: 0.5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;

    #[test]
    fn test_glass_properties_creation() {
        let props = GlassProperties::default();
        assert_eq!(props.opacity, 0.8);
        assert_eq!(props.blur_radius, 10.0);
        
        let status_bar = GlassProperties::status_bar();
        assert_eq!(status_bar.opacity, 0.85);
        assert_eq!(status_bar.blur_radius, 20.0);
    }

    #[test]
    fn test_liquid_motion_creation() {
        let motion = LiquidMotion::default();
        assert_eq!(motion.viscosity, 0.8);
        assert_eq!(motion.surface_tension, 0.3);
    }

    #[test]
    fn test_liquid_glass_creation() {
        let props = GlassProperties::default();
        let motion = LiquidMotion::default();
        let mut glass = LiquidGlass::new(props, motion);
        
        // Test surface creation
        glass.create_surface(2.0, 2.0, 4);
        assert_eq!(glass.vertices().len(), 25); // 5x5 grid
        
        // Test property updates
        let new_props = GlassProperties::status_bar();
        glass.set_properties(new_props);
        assert_eq!(glass.properties().opacity, 0.85);
    }

    #[test]
    fn test_animation_curve() {
        let mut curve = AnimationCurve::new(std::time::Duration::from_secs(1));
        curve.add_keyframe(0.0, 0.0, EasingFunction::Linear);
        curve.add_keyframe(1.0, 1.0, EasingFunction::Linear);
        
        assert_eq!(curve.evaluate(0.0), 0.0);
        assert_eq!(curve.evaluate(0.5), 0.5);
        assert_eq!(curve.evaluate(1.0), 1.0);
    }

    #[test]
    fn test_effect_manager() {
        let mut manager = EffectManager::new();
        assert_eq!(manager.active_count(), 0);
        
        let ripple = RippleEffect::new(
            Vec2::new(0.5, 0.5),
            1.0,
            1.0,
            1.0,
            1.0
        ).unwrap();
        
        manager.add_effect(Box::new(ripple));
        assert_eq!(manager.active_count(), 1);
        
        // Test update
        let mut props = GlassProperties::default();
        let mut motion = LiquidMotion::default();
        manager.update(0.1, &mut props, &mut motion);
        
        // Effect should still be active
        assert_eq!(manager.active_count(), 1);
    }

    #[test]
    fn test_ripple_effect_validation() {
        // Valid ripple
        let ripple = RippleEffect::new(Vec2::ZERO, 1.0, 1.0, 1.0, 1.0);
        assert!(ripple.is_ok());
        
        // Invalid max_radius
        let ripple = RippleEffect::new(Vec2::ZERO, 0.0, 1.0, 1.0, 1.0);
        assert!(ripple.is_err());
        
        // Invalid lifetime
        let ripple = RippleEffect::new(Vec2::ZERO, 1.0, 1.0, 1.0, 0.0);
        assert!(ripple.is_err());
    }

    #[test]
    fn test_fade_effect_validation() {
        // Valid fade
        let fade = FadeEffect::new(0.0, 1.0, 1.0);
        assert!(fade.is_ok());
        
        // Invalid opacity values
        let fade = FadeEffect::new(-0.1, 1.0, 1.0);
        assert!(fade.is_err());
        
        let fade = FadeEffect::new(0.0, 1.1, 1.0);
        assert!(fade.is_err());
        
        // Invalid duration
        let fade = FadeEffect::new(0.0, 1.0, 0.0);
        assert!(fade.is_err());
    }

    #[test]
    fn test_animation_constants() {
        assert_eq!(AnimationConstants::DURATION_FAST.as_millis(), 150);
        assert_eq!(AnimationConstants::DURATION_NORMAL.as_millis(), 300);
        assert!(AnimationConstants::TWO_PI > 6.0);
        assert!(AnimationConstants::HALF_PI > 1.5);
    }
}