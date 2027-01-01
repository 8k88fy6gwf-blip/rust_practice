# Primer 47: Neuroscience, Cognition & Brain-Computer Interfaces — Signals, Models & Neurotechnology

> Neurons, synapses, neural coding, cognitive architectures, EEG/ECoG/spike interfaces, decoding pipelines, neuroethics, and Rust for real-time neural signal processing.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Cellular neuroscience, action potentials, synapses, neural circuits | [Primer 30 — Physics & Simulation](30_physics_scientific_simulation.md) |
| 2 | Cognitive science, perception, memory, learning, decision-making | [Primer 31 — Mathematics & Numerical Computing](31_mathematics_numerical_computing.md) |
| 3 | Neural data acquisition: EEG, ECoG, spikes, LFP, fMRI | [Primer 39 — Health Informatics](39_healthcare_medical_informatics.md) |
| 4 | BCI decoding, real-time Rust pipelines, neuroethics & regulation | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |

Neuroscience studies how nervous systems produce behavior across scales (molecules to circuits to cognition). BCI engineering turns neural activity into control/communication signals under strict latency, calibration, and safety constraints. **Educational content only — not medical advice; clinical BCI/neurodevice work requires ethics approval, regulatory clearance, and clinical oversight.**

## Cellular and systems neuroscience

Neurons integrate synaptic inputs in dendrites, produce **action potentials** via voltage-gated Na+/K+ channels when membrane potential crosses threshold, and release neurotransmitters at synapses. Signaling is electrochemical; cable theory describes passive conduction, Hodgkin-Huxley models ion-channel dynamics, and integrate-and-fire models simplify spiking for simulation. Synaptic plasticity (LTP/LTD, spike-timing-dependent plasticity) underpins learning; neuromodulators (dopamine, serotonin, acetylcholine) shape circuits and behavior.

Circuits process information through excitation/inhibition balance, recurrence, and oscillations (theta, alpha, beta, gamma rhythms). Neural coding hypotheses include rate coding, temporal/spike-timing codes, population vectors, and sparse/distributed representations. **Connectomics** maps anatomical wiring at micro/macro scale; **fMRI** measures BOLD hemodynamics (slow, indirect), **EEG/MEG** measure electromagnetic fields with high temporal/low spatial resolution, **ECoG** offers better spatial resolution from cortical surface, and **single-unit/laminar probes** capture spikes and local field potentials (LFP).

## Cognitive science and computational models

Cognition emerges from perception, attention, memory (working, episodic, semantic, procedural), language, reasoning, decision-making, and motor control. Cognitive architectures (ACT-R, Soar, predictive processing, Bayesian brain) aim to unify mechanisms. Computational models: dynamical systems, Bayesian inference (cue combination, predictive coding), reinforcement learning (reward prediction errors, dopamine), attractor networks, and deep neural networks (with careful claims about biological plausibility).

Key experimental methods: psychophysics, reaction times, eye tracking, lesion studies, EEG/ERP components (e.g., P300, N400), eye movements, and lesion/perturbation (TMS, optogenetics in animals). Always consider variability, replication, and reverse inference limitations ("brain region X activated" does not alone imply a specific cognitive process).

## Neural interfaces and decoding pipelines

**Acquisition:** electrode arrays (Utah/Neuropixels, silicon probes), EEG caps, ECoG grids, microelectrode arrays, optical imaging, and wearable sensors. Signal conditioning includes differential amplification, band-pass/notch filtering, common-average referencing, artifact rejection (eye blinks, muscle, line noise), and synchronization.

**Feature extraction and decoding:** band power/spectral features, event-related potentials, spike sorting (template matching, clustering, drift correction), firing rates, phase/amplitude coupling, and dimensionality reduction (PCA, CSP, UMAP). Decoders: linear discriminant/ridge regression, Kalman filters, hidden Markov/systems, recurrent networks, and closed-loop adaptive decoders. **Brain-computer interfaces** can be motor/communication (P300 spellers, motor imagery, intracortical cursor/robot control), sensory (cochlear implants, retinal prostheses), or neuromodulation (deep brain stimulation, closed-loop stimulation).

Real-time constraints: deterministic latency budgets, ring buffers, bounded allocations, timestamp alignment, and safe failure modes. Rust fits well for DSP kernels, device drivers/protocol parsers, embedded firmware, and state machines; `no_std`/RTIC/Embassy for MCU-side acquisition, `ndarray`/`rustfft` for decoding, and careful real-time audio-like constraints for neural streams. Calibration drift and electrode impedance changes require online adaptation and confidence estimates.

## Neuroethics, privacy, and regulation

Neural data is among the most sensitive personal data, potentially revealing health, mental state, identity, and intentions. **Neurorights** debates address cognitive liberty, mental privacy, mental integrity, and freedom from algorithmic bias. BCI research requires informed consent (including for implant/closed-loop studies), risk-benefit analysis, cybersecurity of implants, and protection against malicious stimulation or data exfiltration. Regulation varies: medical devices (FDA/CE/MDR), implantable device standards, and data protection (GDPR/HIPAA). Avoid overclaiming mind reading or "neurohacking"; document limitations and ensure accessible, equitable deployment.

## Rust ecosystem & crates

| Crate | Use |
|---|---|
| `ndarray` / `nalgebra` | Matrix/signal processing and linear decoding |
| `rustfft` / `biquad` | Spectral features and real-time filtering |
| `embedded-hal` / `rtic` / `embassy` | Deterministic firmware for acquisition hardware |
| `serde` / `arrow` / `polars` | Dataset/metadata pipelines (e.g., BIDS-like structures) |
| `plotters` / `rerun` | Signal inspection and visualization |
| `hdf5` / `nifti` crates (verify maturity) | Neuroimaging/electrophysiology data formats |

## Testing and safety engineering

- Unit/property tests on decoders with synthetic signals of known frequency/phase; SNR and artifact rejection checks.
- Verify timestamp alignment, dropped-sample detection, and deterministic replay of recorded sessions.
- Test latency/WCET and graceful degradation on electrode disconnection; never silently emit unsafe stimulation.
- Validate decoders across sessions/users, report calibration procedures, and monitor drift/performance.

## Hands-on exercises

1. Simulate a leaky integrate-and-fire neuron and explore firing rate vs input current.
2. Implement filtering/notch/baseline correction for synthetic EEG and detect P300-like ERP averages.
3. Build a simple P300 or motor-imagery classifier with cross-session validation.
4. Implement spike sorting via PCA + clustering on synthetic waveform templates.
5. Prototype a real-time ring-buffer decoder in Rust with latency measurements.
6. Draft a neuroethics risk analysis for a toy closed-loop stimulation device.

## Further reading

- [NIH BRAIN Initiative](https://braininitiative.nih.gov/)
- [NINDS — Brain Basics](https://www.ninds.nih.gov/health-information/public-education/brain-basics)
- [Rust `ndarray` documentation](https://docs.rs/ndarray/latest/ndarray/)
- [Rust `rustfft` documentation](https://docs.rs/rustfft/latest/rustfft/)
- [Rust `plotters` documentation](https://docs.rs/plotters/latest/plotters/)
- [Brain-Computer Interface Society resources](https://bcisociety.org/)
