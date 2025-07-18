struct Uniforms {
    view_proj: mat4x4<f32>,
    time: f32,
    opacity: f32,
    blur_radius: f32,
    refraction_index: f32,
    tint: vec4<f32>,
    thickness: f32,
}

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) distortion: vec2<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) distortion: vec2<f32>,
}

@vertex
fn vs_main(model: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    
    // Apply liquid distortion
    var distorted_pos = model.position;
    distorted_pos.x += model.distortion.x;
    distorted_pos.y += model.distortion.y;
    
    out.world_position = distorted_pos;
    out.clip_position = uniforms.view_proj * vec4<f32>(distorted_pos, 1.0);
    out.normal = model.normal;
    out.uv = model.uv;
    out.distortion = model.distortion;
    
    return out;
}

fn fresnel(cos_theta: f32, n1: f32, n2: f32) -> f32 {
    let r0 = pow((n1 - n2) / (n1 + n2), 2.0);
    return r0 + (1.0 - r0) * pow(1.0 - cos_theta, 5.0);
}

fn noise(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453);
}

fn fbm(p: vec2<f32>) -> f32 {
    var value = 0.0;
    var amplitude = 0.5;
    var frequency = 1.0;
    
    for (var i = 0; i < 4; i++) {
        value += amplitude * noise(p * frequency);
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    
    return value;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let view_dir = normalize(-in.world_position);
    let normal = normalize(in.normal);
    
    // Calculate fresnel effect
    let cos_theta = max(dot(view_dir, normal), 0.0);
    let fresnel_factor = fresnel(cos_theta, 1.0, uniforms.refraction_index);
    
    // Add liquid surface noise
    let noise_uv = in.uv + in.distortion + uniforms.time * 0.1;
    let surface_noise = fbm(noise_uv * 8.0) * 0.1;
    
    // Calculate refraction distortion
    let refraction_offset = normal.xy * uniforms.thickness * 0.01 + in.distortion;
    let distorted_uv = in.uv + refraction_offset + vec2<f32>(surface_noise);
    
    // Create glass-like color with depth
    let depth_factor = 1.0 - cos_theta;
    let glass_color = mix(
        vec3<f32>(0.9, 0.95, 1.0), // Light glass
        vec3<f32>(0.6, 0.8, 0.9),  // Deeper glass
        depth_factor
    );
    
    // Add liquid shimmer
    let shimmer = sin(uniforms.time * 3.0 + in.world_position.x * 10.0) * 
                  cos(uniforms.time * 2.0 + in.world_position.y * 8.0) * 0.1 + 0.9;
    
    // Combine effects
    var final_color = glass_color * shimmer;
    final_color = mix(final_color, uniforms.tint.rgb, uniforms.tint.a);
    
    // Apply fresnel-based opacity
    let final_opacity = uniforms.opacity * (0.3 + fresnel_factor * 0.7);
    
    return vec4<f32>(final_color, final_opacity);
}