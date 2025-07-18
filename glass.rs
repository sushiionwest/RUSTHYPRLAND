use crate::{GlassProperties, LiquidMotion};
use glam::{Vec2, Vec3};
use std::time::Instant;

pub struct LiquidGlass {
    properties: GlassProperties,
    motion: LiquidMotion,
    vertices: Vec<GlassVertex>,
    time: f32,
    start_time: Instant,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GlassVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub distortion: [f32; 2],
}

impl GlassVertex {
    pub fn new(position: Vec3, normal: Vec3, uv: Vec2, distortion: Vec2) -> Self {
        Self {
            position: position.to_array(),
            normal: normal.to_array(),
            uv: uv.to_array(),
            distortion: distortion.to_array(),
        }
    }
}

impl LiquidGlass {
    pub fn new(properties: GlassProperties, motion: LiquidMotion) -> Self {
        Self {
            properties,
            motion,
            vertices: Vec::new(),
            time: 0.0,
            start_time: Instant::now(),
        }
    }

    pub fn create_surface(&mut self, width: f32, height: f32, resolution: u32) {
        self.vertices.clear();
        
        let step = 1.0 / resolution as f32;
        
        for y in 0..=resolution {
            for x in 0..=resolution {
                let u = x as f32 * step;
                let v = y as f32 * step;
                
                let pos_x = (u - 0.5) * width;
                let pos_y = (v - 0.5) * height;
                let pos_z = self.calculate_liquid_height(u, v);
                
                let position = Vec3::new(pos_x, pos_y, pos_z);
                let normal = self.calculate_normal(u, v);
                let uv = Vec2::new(u, v);
                let distortion = self.calculate_distortion(u, v);
                
                self.vertices.push(GlassVertex::new(position, normal, uv, distortion));
            }
        }
    }

    fn calculate_liquid_height(&self, u: f32, v: f32) -> f32 {
        let wave1 = (u * 8.0 + self.time * self.motion.flow_speed).sin();
        let wave2 = (v * 6.0 + self.time * self.motion.flow_speed * 0.7).sin();
        let ripple = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt() * 10.0 - self.time * 2.0;
        
        let height = wave1 * 0.1 + wave2 * 0.08 + ripple.sin() * self.motion.ripple_intensity * 0.05;
        height * self.motion.surface_tension
    }

    fn calculate_normal(&self, u: f32, v: f32) -> Vec3 {
        let epsilon = 0.01;
        let h_center = self.calculate_liquid_height(u, v);
        let h_right = self.calculate_liquid_height(u + epsilon, v);
        let h_up = self.calculate_liquid_height(u, v + epsilon);
        
        let tangent_x = Vec3::new(epsilon, 0.0, h_right - h_center);
        let tangent_y = Vec3::new(0.0, epsilon, h_up - h_center);
        
        tangent_x.cross(tangent_y).normalize()
    }

    fn calculate_distortion(&self, u: f32, v: f32) -> Vec2 {
        let distort_x = (u * 4.0 + self.time * 0.5).sin() * 0.02;
        let distort_y = (v * 3.0 + self.time * 0.3).cos() * 0.015;
        Vec2::new(distort_x, distort_y)
    }

    pub fn update(&mut self, delta_time: f32) {
        self.time += delta_time;
        
        // Update vertices with new liquid motion
        let resolution = (self.vertices.len() as f32).sqrt() as u32 - 1;
        let step = 1.0 / resolution as f32;
        
        // Store current time and motion parameters to avoid borrowing issues
        let current_time = self.time;
        let motion = &self.motion;
        
        for (i, vertex) in self.vertices.iter_mut().enumerate() {
            let x = i % (resolution + 1) as usize;
            let y = i / (resolution + 1) as usize;
            let u = x as f32 * step;
            let v = y as f32 * step;
            
            vertex.position[2] = Self::calculate_liquid_height_static(u, v, current_time, &motion);
            let normal = Self::calculate_normal_static(u, v, current_time, &motion);
            vertex.normal = normal.to_array();
            let distortion = Self::calculate_distortion_static(u, v, current_time);
            vertex.distortion = distortion.to_array();
        }
    }

    // Static helper methods to avoid borrowing issues
    fn calculate_liquid_height_static(u: f32, v: f32, time: f32, motion: &LiquidMotion) -> f32 {
        let wave1 = (u * 8.0 + time * motion.flow_speed).sin();
        let wave2 = (v * 6.0 + time * motion.flow_speed * 0.7).sin();
        let ripple = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt() * 10.0 - time * 2.0;
        
        let height = wave1 * 0.1 + wave2 * 0.08 + ripple.sin() * motion.ripple_intensity * 0.05;
        height * motion.surface_tension
    }

    fn calculate_normal_static(u: f32, v: f32, time: f32, motion: &LiquidMotion) -> Vec3 {
        let epsilon = 0.01;
        let h_center = Self::calculate_liquid_height_static(u, v, time, motion);
        let h_right = Self::calculate_liquid_height_static(u + epsilon, v, time, motion);
        let h_up = Self::calculate_liquid_height_static(u, v + epsilon, time, motion);
        
        let tangent_x = Vec3::new(epsilon, 0.0, h_right - h_center);
        let tangent_y = Vec3::new(0.0, epsilon, h_up - h_center);
        
        tangent_x.cross(tangent_y).normalize()
    }

    fn calculate_distortion_static(u: f32, v: f32, time: f32) -> Vec2 {
        let distort_x = (u * 4.0 + time * 0.5).sin() * 0.02;
        let distort_y = (v * 3.0 + time * 0.3).cos() * 0.015;
        Vec2::new(distort_x, distort_y)
    }

    pub fn vertices(&self) -> &[GlassVertex] {
        &self.vertices
    }

    pub fn properties(&self) -> &GlassProperties {
        &self.properties
    }

    pub fn set_properties(&mut self, properties: GlassProperties) {
        self.properties = properties;
    }

    pub fn motion(&self) -> &LiquidMotion {
        &self.motion
    }

    pub fn set_motion(&mut self, motion: LiquidMotion) {
        self.motion = motion;
    }
}