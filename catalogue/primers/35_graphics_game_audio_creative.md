# Primer 35: Graphics, Game Development & Audio — Rendering, Simulation & Real-Time Creative Coding

> Coordinate systems, rasterization and ray tracing, wgpu/WebGPU and WASM, ECS game loops, physics, animation, DSP, synthesis, and Rust crates for creative real-time software.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Math, transforms, color, rasterization | [Primer 31 — Mathematics & Numerical Computing](31_mathematics_numerical_computing.md) |
| 2 | GPU pipeline, shaders, wgpu/WebGPU/WASM | [Primer 30 — Physics & Simulation](30_physics_scientific_simulation.md) |
| 3 | Game loops, ECS, physics, animation | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |
| 4 | Audio DSP, synthesis, creative pipelines | `ALG-89`, `ALG-90`, `ALG-91` |

Real-time creative software must hit frame or audio deadlines every time. Prefer predictable latency, bounded allocations, and deterministic simulations over clever but unbounded work.

## Math and rendering fundamentals

2D/3D graphics uses vectors, matrices, quaternions, and homogeneous coordinates. Model -> world -> view -> clip -> NDC -> screen transforms apply projective matrices; right-/left-handed conventions and row-/column-major layouts must be consistent. Perspective division and near-plane clipping prevent artifacts. Color spaces (linear vs sRGB), premultiplied alpha, and HDR tone mapping affect visual correctness.

**Rasterization** projects triangles, interpolates attributes with perspective correction, performs clipping/culling, and resolves visibility with a Z-buffer plus pixel shaders. Key details: top-left fill rule, depth precision/reversed-Z, MSAA, texture filtering, mipmaps, and barycentric interpolation. **Ray tracing** intersects rays with analytic primitives or triangles; acceleration structures (BVH with SAH, `ALG-89`) make it practical. Ray-AABB slab tests, Möller-Trumbore, and shadow/reflection bounces are core building blocks.

```rust
// Minimal WGSL vertex/fragment shader pair (illustrative).
const SHADER: &str = r#"
struct VertexOut { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs(@builtin(vertex_index) i: u32) -> VertexOut {
  var p = array<vec2<f32>, 3>(vec2(-0.5, -0.5), vec2(0.5, -0.5), vec2(0.0, 0.5));
  var o: VertexOut; o.pos = vec4<f32>(p[i], 0.0, 1.0); o.uv = p[i] + 0.5; return o;
}
@fragment fn fs(in: VertexOut) -> @location(0) vec4<f32> { return vec4<f32>(in.uv, 0.5, 1.0); }
"#;
```

**GPU pipelines** (`wgpu`, WebGPU, Vulkan/Metal/DX12 backends) separate resource creation, pipeline state, bind groups, command encoding, and queue submission. Avoid per-frame allocation and pipeline creation; reuse buffers via ring allocators. On the web, WASM runs CPU logic while WebGPU renders. Compute shaders enable particles, culling, post-processing, and ML inference; respect workgroup sizes, shared memory, and memory coalescing.

## Games: ECS, loops, physics, animation

A fixed-timestep simulation with interpolated rendering gives deterministic physics:
`accumulator += frame_dt; while accumulator >= dt { step(dt); accumulator -= dt; } render(alpha)`. Cap frame spike catch-up and avoid spiral of death.

Entity Component System (ECS) architectures store components in archetype/columnar arrays for cache-friendly batch queries. Bevy is the main Rust ECS engine; alternatives include `hecs`, `legion`, and `specs`. Keep deterministic ordering for gameplay logic, use seeded RNG, and separate input, simulation, and rendering state.

Physics engines (`rapier`) provide rigid bodies, colliders, joints, and CCD. Learn the math: integrators, constraint solvers, collision detection (broadphase + narrowphase), and stability. Animation: keyframe interpolation, skinning matrices, inverse kinematics, blend trees, and root motion. Pathfinding uses A*/navmeshes, and networking requires client prediction/reconciliation (see [Primer 22 — Networking](22_networking_crash_course.md)).

## Audio DSP and synthesis

Audio is a sampled signal `x[n]` at sample rate `fs`. Time domain: gain envelopes, filters (biquad, FIR/IIR), delay lines, convolution reverb; frequency domain: STFT, overlapping windows, phase vocoder (`ALG-91`) for time-stretch/pitch-shift. Block processing keeps latency low; avoid allocations and locks on the audio callback thread.

Synthesis: subtractive (oscillators + filters + envelopes), FM, wavetable, physical modeling (Karplus-Strong), and granular. MIDI represents control events; WebAudio/MIDI and `cpal`/`midir` connect to devices. Always handle sample-rate conversion, clipping/limiting, denormals, and real-time-safe buffers. Test with synthetic tones and YIN/FFT peak checks.

## Rust ecosystem & crates

| Crate | Use |
|---|---|
| `wgpu` | Cross-platform WebGPU/Metal/Vulkan/DX12 abstraction |
| `winit` | Cross-platform windowing/input event loop |
| `bevy` | ECS game engine with rendering/audio/UI ecosystem |
| `rapier2d` / `rapier3d` | 2D/3D rigid-body physics |
| `glam` | Fast vector/matrix/quaternion math |
| `image` / `png` / `jpeg-decoder` | Image decoding/encoding |
| `cpal` / `rodio` / `symphonia` | Audio device I/O, playback, decoding |
| `egui` | Immediate-mode GUI for tools and editors |
| `wasm-bindgen` / `web-sys` | Browser/WebGL/WebAudio bindings from Rust/WASM |

## Performance, correctness, and testing

Profile with `tracy`, `puffin`, or vendor GPU captures before optimizing. Watch draw calls, state changes, bandwidth, overdraw, and CPU-GPU sync stalls. Use instancing and batching; avoid readback except for debugging. For determinism, pin floating-point behavior and use fixed-point for lockstep network simulation where needed.

Tests: headless rendering to textures, golden image hashes with tolerance, deterministic physics traces, audio DSP impulse responses/FFT checks, property tests for transform roundtrips and collision invariants, and fuzzing asset parsers. Validate limits (NaN/Inf, malformed meshes, extreme sample rates).

## Hands-on exercises

1. Write a software rasterizer for triangles with perspective-correct interpolation and a Z-buffer; compare to `wgpu` output.
2. Build a SAH BVH ray tracer with shadows and compare traversal to brute force (`ALG-89`).
3. Implement a fixed-timestep ECS game loop with interpolation and deterministic replay.
4. Implement a biquad filter and a wavetable synthesizer; render WAV output and analyze spectrum.
5. Implement the phase vocoder and pitch shifter on real audio; validate with YIN (`ALG-91`).
6. Port a small CPU demo to WASM + WebGPU and profile frame time.

## Further reading

- [WebGPU specification](https://www.w3.org/TR/webgpu/)
- [Rust `wgpu` documentation](https://docs.rs/wgpu/latest/wgpu/)
- [Rust `bevy` documentation](https://docs.rs/bevy/latest/bevy/)
- [Rust `rapier` documentation](https://docs.rs/rapier3d/latest/rapier3d/)
- [Rust `cpal` documentation](https://docs.rs/cpal/latest/cpal/)
