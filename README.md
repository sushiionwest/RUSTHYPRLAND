# RUSTHYPRLAND

I loved how Hyprland looked on Linux, with frosted glass everywhere, and I wanted to know how a compositor actually draws that blur and refraction on a GPU instead of just pasting somebody else's dotfiles. So I wrote a small frosted-glass renderer from scratch in Rust with `wgpu` and my own WGSL shader.

I also learned something funny along the way: I liked how Linux looked way more than I liked using Linux every day, and I'm on a MacBook now.

## Current state of this repo

This repository is a source snapshot of the Rust library modules and WGSL shader from July 2025. Notice that `Cargo.toml` is **not** committed here yet, so you can't run `cargo test` straight out of a fresh clone without dropping in a small `Cargo.toml` declaring `wgpu`, `winit`, `glam`, and `bytemuck`.

## What's in here

```text
lib.rs              Public API: GlassProperties presets (status_bar, notification,
                    modal, overlay, window_decoration), LiquidMotion, and unit tests
glass.rs            Subdivided vertex surface mesh (LiquidGlass) with vertex deformation
renderer.rs         wgpu surface, swapchain, render pipeline, and 16-byte aligned uniforms
effects.rs          EffectManager with pooled RippleEffect / FadeEffect updates
animation.rs        Keyframe AnimationCurve and CSS cubic-bezier easing functions
shaders/glass.wgsl  WGSL vertex + fragment shader with Schlick Fresnel and 4-octave FBM noise
```

## Two things that taught me the most

- **GPU struct alignment:** Rust compiles fine with zero warnings while your shader draws garbage if a uniform buffer doesn't match WGSL's 16-byte alignment rules. `renderer.rs` marks `Uniforms` with `#[repr(C)]`, `bytemuck::Pod`, `bytemuck::Zeroable`, and an explicit `_padding: [f32; 3]` tail so the bytes line up cleanly.
- **Deforming a real mesh:** Instead of faking everything on one flat 2-triangle quad, `glass.rs` builds a subdivided grid mesh and deforms its vertices so the fragment shader gets real surface normals to refract against. It does more vertex work than a screen-space post pass, and it taught me way more about how vertex and fragment stages talk to each other.

---

Built by [William Victor](https://sushiionwest.com).
