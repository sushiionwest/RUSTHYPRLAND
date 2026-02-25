# RUSTHYPRLAND

A Rust library for liquid glass rendering effects in the [Hyprland](https://hyprland.org/) Wayland compositor. RUSTHYPRLAND provides GPU-accelerated, physically-inspired glass surfaces with dynamic animations, visual effects, and AI desktop notification integration.

## Features

- **Liquid Glass Surfaces** — Generate and animate tessellated glass meshes with wave, ripple, and refraction physics
- **GPU Rendering** — wgpu-powered renderer with a custom WGSL shader (Fresnel reflectance, fractal Brownian motion noise, liquid shimmer)
- **Animation System** — Keyframe-based animation curves with multiple easing functions (Linear, EaseIn/Out, Bounce, Elastic, Back) and loop modes
- **Visual Effects** — Composable effect system including ripple, wave, fade, blur pulse, and color shift effects
- **AI Notification Effects** — Built-in presets for AI assistant desktop notifications (Processing, Success, Error, Waiting, Suggestion)
- **Glass Presets** — Ready-made `GlassProperties` configurations for status bars, notification panels, modal dialogs, overlays, and window decorations

## Modules

| Module | Description |
|---|---|
| `lib` | Core types: `GlassProperties`, `LiquidMotion`, and module re-exports |
| `glass` | `LiquidGlass` mesh — vertex generation, liquid height, normal, and distortion calculations |
| `animation` | `AnimationCurve`, `GlassAnimator`, easing functions, and `AnimationConstants` |
| `effects` | `EffectManager` and individual effects: `RippleEffect`, `WaveEffect`, `FadeEffect`, `BlurPulseEffect`, `ColorShiftEffect`, `CompositeEffect`, `AINotificationEffect` |
| `renderer` | `GlassRenderer` — wgpu surface, pipeline, uniform buffers, and draw calls |
| `shaders/glass.wgsl` | WGSL vertex/fragment shader implementing Fresnel, FBM noise, refraction, and shimmer |

## Usage

### Glass Properties

```rust
use rusthyprland::{GlassProperties, LiquidMotion};

// Default glass
let props = GlassProperties::default();

// Built-in presets
let status_bar    = GlassProperties::status_bar();
let notification  = GlassProperties::notification();
let modal         = GlassProperties::modal();
let overlay       = GlassProperties::overlay();
let decoration    = GlassProperties::window_decoration();
```

### Liquid Glass Surface

```rust
use rusthyprland::{GlassProperties, LiquidMotion};
use rusthyprland::glass::LiquidGlass;

let props  = GlassProperties::default();
let motion = LiquidMotion::default();
let mut glass = LiquidGlass::new(props, motion);

// Create a 2×2 unit surface with resolution 4 (5×5 vertex grid)
glass.create_surface(2.0, 2.0, 4);

// Advance simulation by delta time (seconds)
glass.update(0.016);

let vertices = glass.vertices();
```

### Animations

```rust
use rusthyprland::animation::{AnimationCurve, EasingFunction, AnimationConstants};
use std::time::Duration;

let mut curve = AnimationCurve::new(AnimationConstants::DURATION_NORMAL);
curve.add_keyframe(0.0, 0.0, EasingFunction::EaseOut);
curve.add_keyframe(1.0, 1.0, EasingFunction::EaseOut);

let value = curve.evaluate(0.5); // interpolated value at normalised time 0.5
```

### Effects

```rust
use rusthyprland::effects::{EffectManager, RippleEffect};
use glam::Vec2;

let mut manager = EffectManager::new();

let ripple = RippleEffect::new(
    Vec2::new(0.5, 0.5), // center
    100.0,               // max_radius
    1.0,                 // intensity
    50.0,                // speed
    2.0,                 // lifetime (seconds)
).unwrap();

manager.add_effect(Box::new(ripple));

// Each frame:
let mut props  = GlassProperties::default();
let mut motion = LiquidMotion::default();
manager.update(delta_time, &mut props, &mut motion);
```

### AI Notification Effects

```rust
use rusthyprland::effects::AIEffectPresets;
use glam::Vec2;

let processing = AIEffectPresets::processing_notification(Vec2::new(0.5, 0.5)).unwrap();
let success    = AIEffectPresets::success_notification().unwrap();
let error      = AIEffectPresets::error_notification().unwrap();
let waiting    = AIEffectPresets::waiting_notification().unwrap();
let suggestion = AIEffectPresets::suggestion_notification().unwrap();
```

## Dependencies

- [`wgpu`](https://wgpu.rs/) — Cross-platform GPU API
- [`winit`](https://github.com/rust-windowing/winit) — Window creation and event loop
- [`glam`](https://github.com/bitshifter/glam-rs) — Fast vector/matrix math
- [`bytemuck`](https://github.com/Lokathor/bytemuck) — Safe byte casting for GPU buffers

## License

See [LICENSE](LICENSE) for details.
