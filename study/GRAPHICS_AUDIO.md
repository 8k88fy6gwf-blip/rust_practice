# Graphics, Game Development & Audio — Active Recall Q&A Bank

Companion to [Primer 35 — Graphics, Game Development & Audio](../catalogue/primers/35_graphics_game_audio_creative.md). Covers transforms, rendering, GPU pipelines, ECS, physics, animation, audio DSP, and Rust crates.

<details><summary>Why should transform matrices be consistent in row/column layout and handedness?</summary>
Matrix multiplication is non-commutative and layout conventions determine whether `M * v` or `v * M` applies. Mixing handedness or transpose conventions flips winding, depth, and lighting; pick one convention and validate with known camera projections.
</details>

<details><summary>What is perspective-correct interpolation and why is it needed?</summary>
Screen-space linear interpolation of attributes is wrong under perspective projection; interpolate barycentrics divided by clip-space w and divide by interpolated 1/w to recover perspective-correct values.
</details>

<details><summary>How does a Z-buffer resolve visibility, and what is reversed-Z?</summary>
Each pixel stores nearest depth; fragments with smaller depth replace it. Reverse-Z maps near plane to 1 and far to 0, making better use of floating-point precision across large depth ranges.
</details>

<details><summary>What is the Sutherland-Hodgman clipping algorithm?</summary>
It clips a polygon against each edge half-plane of a convex clip polygon in turn, outputting intersection vertices when edges cross and dropping outside portions.
</details>

<details><summary>Why does BVH quality matter for ray tracing?</summary>
A good bounding-volume hierarchy (e.g., SAH splits) reduces the number of ray-triangle tests from O(N) to logarithmic average. Poor splits increase traversal cost and memory traffic.
</details>

<details><summary>What is the slab method for ray-AABB intersection?</summary>
For each axis compute entry/exit t where the ray crosses the two slab planes; intersect the axis intervals and keep the overlapping [t_min, t_max]. Handle zero direction components carefully.
</details>

<details><summary>What is the Möller-Trumbore algorithm?</summary>
A direct ray-triangle intersection that solves the barycentric equations using cross products and a scalar determinant, avoiding explicit plane construction and giving barycentric u, v and ray t.
</details>

<details><summary>How does a fixed-timestep game loop prevent physics instability?</summary>
Accumulate real frame time and step simulation in fixed increments dt, limiting catch-up steps to avoid spiral of death. Render with interpolation between previous and current states.
</details>

<details><summary>What is an ECS architecture?</summary>
Entities are IDs, components are data arrays keyed by component type, and systems iterate queries over components. Columnar storage improves cache locality and allows parallelism across independent systems.
</details>

<details><summary>What is the role of a GPU command encoder and pipeline?</summary>
Pipelines bake shader stages, vertex layouts, blend/depth state, and bind group layouts. Command encoders record render/compute passes and resource transitions, then a queue submission schedules them on GPU.
</details>

<details><summary>Why minimize pipeline and bind-group creation per frame?</summary>
Pipeline compilation and allocation are expensive on CPU/GPU; reusing pipelines, buffers, and bind groups keeps frame time stable and avoids driver stalls.
</details>

<details><summary>What is the difference between CPU and GPU workloads in a wgpu/WASM app?</summary>
WASM executes CPU logic (gameplay, simulation, input) in the browser sandbox; wgpu translates WebGPU calls to the browser GPU API for rasterization/compute. Data crosses via buffers/textures with explicit upload/download.
</details>

<details><summary>What is a biquad filter?</summary>
A second-order recursive IIR filter defined by feed-forward and feedback coefficients. It is a building block for shelving, peaking, low/high-pass filters in audio DSP; stability requires poles inside the unit circle.
</details>

<details><summary>Why must audio callback threads avoid allocations and locks?</summary>
Audio callbacks run under strict real-time deadlines; allocation or blocking can cause dropouts/glitches. Use preallocated lock-free ring buffers and communicate with UI threads via atomics/channels.
</details>

<details><summary>What is a phase vocoder used for?</summary>
Time-stretching and pitch-shifting by computing STFT frames, propagating phase increments according to instantaneous frequency, and overlap-adding with a synthesis hop different from analysis hop.
</details>

<details><summary>How does additive vs subtractive synthesis differ?</summary>
Additive synthesis sums sinusoids/partials directly; subtractive synthesis starts with harmonically rich waveforms (saw/square) and shapes them with filters and envelopes.
</details>

<details><summary>How do you make physics deterministic for replay or lockstep networking?</summary>
Use a fixed timestep, seeded RNG, deterministic iteration order, and identical numeric behavior across machines; avoid unordered parallel reductions and floating-point variability (or use fixed-point).
</details>

<details><summary>How can graphics output be tested automatically?</summary>
Render headless to offscreen textures, compare pixels against golden images with tolerance, test shader math via CPU reference implementations, and validate asset parsers with fuzz tests.
</details>

<details><summary>Name key Rust graphics/game/audio crates.</summary>
`wgpu` (GPU abstraction), `winit` (windowing), `bevy`/`hecs` (ECS), `rapier` (physics), `glam` (math), `image` (images), `cpal`/`rodio`/`symphonia` (audio), `egui` (tools UI), and `wasm-bindgen` (browser bindings).
</details>

<details><summary>What is overdraw and how do you reduce it?</summary>
Overdraw is shading pixels multiple times because fragments later fail depth test. Draw opaque geometry front-to-back, use early-Z, cull occluded objects, and avoid translucent full-screen overdraw.
</details>
