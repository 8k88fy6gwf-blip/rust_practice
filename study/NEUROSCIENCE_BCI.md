# Neuroscience, Cognition & Brain-Computer Interfaces — Active Recall Q&A Bank

Companion to [Primer 47 — Neuroscience, Cognition & Brain-Computer Interfaces](../catalogue/primers/47_neuroscience_cognition_bci.md). Drill neurons, neural coding, cognitive models, neural signals, BCI decoding, and neuroethics.

<details><summary>What triggers an action potential and how does it propagate?</summary>
Depolarization above threshold opens voltage-gated Na+ channels causing a rapid spike, followed by K+ efflux repolarizing the membrane and a refractory period. The spike propagates along the axon regeneratively.
</details>

<details><summary>What is the difference between chemical and electrical synapses?</summary>
Chemical synapses release neurotransmitters across a synaptic cleft to bind receptors on the postsynaptic membrane (slower, modulable, usually unidirectional). Electrical synapses couple cells directly via gap junctions (fast, bidirectional).
</details>

<details><summary>What does Hebbian plasticity mean and what is STDP?</summary>
Hebbian learning: neurons that fire together wire together. Spike-timing-dependent plasticity adjusts synaptic strength based on the relative timing of pre- and postsynaptic spikes within a window.
</details>

<details><summary>Compare rate coding and temporal coding.</summary>
Rate coding represents information in average firing rate over a window. Temporal coding uses precise spike timing, phase, or patterns; both may coexist depending on brain area and timescale.
</details>

<details><summary>What is a local field potential (LFP)?</summary>
LFP is the low-frequency extracellular electrical potential from summed synaptic/transmembrane currents of nearby neurons; it reflects local population activity and oscillatory dynamics rather than single-spike timing alone.
</details>

<details><summary>Why does fMRI have high spatial but low temporal resolution?</summary>
fMRI measures the blood-oxygen-level-dependent (BOLD) hemodynamic response, which unfolds over seconds and integrates neural activity over time, unlike direct electrical measurements at millisecond scale.
</details>

<details><summary>Compare EEG, MEG, ECoG, and intracortical recordings.</summary>
EEG is noninvasive with millisecond resolution but poor spatial resolution; MEG measures magnetic fields noninvasively; ECoG places electrodes on the cortex (better spatial resolution, invasive); intracortical probes record single-unit/LFP signals with high spatial/temporal detail but are invasive.
</details>

<details><summary>What is common-average referencing and why use it?</summary>
Subtracting the average across electrodes from each channel suppresses common noise/volume-conducted activity, improving spatial specificity; it can also distort local signals, so reference choice must be reported.
</details>

<details><summary>What is an event-related potential (ERP) and how is it extracted?</summary>
ERPs are time-locked voltage changes averaged over many trials to reveal consistent components (e.g., P300, N400) buried in ongoing EEG noise; averaging requires accurate event timing and artifact rejection.
</details>

<details><summary>What is spike sorting and why is it hard?</summary>
Extracting individual neuron spike trains from extracellular recordings via waveform features and clustering. Drift, overlapping spikes, electrode movement, and similar waveforms make sorting ambiguous; manual curation/validation is often needed.
</details>

<details><summary>What is a population vector in neural decoding?</summary>
A weighted combination of preferred directions/features across recorded neurons representing a movement or stimulus direction; it can decode continuous variables from population activity.
</details>

<details><summary>What is a P300 speller?</summary>
An EEG BCI paradigm where a subject attends to a target character; rare target flashes evoke a P300 ERP that a classifier detects in the signal to identify the intended character.
</details>

<details><summary>What are the main components of a BCI closed-loop system?</summary>
Signal acquisition and synchronization, preprocessing/artifact rejection, feature extraction, decoding/classification, application/control output, and feedback to the user, often with online adaptation.
</details>

<details><summary>Why are low and deterministic latency important in BCI systems?</summary>
Delays/jitter in decoding and feedback degrade control performance and can cause oscillation/instability in closed-loop neurostimulation. Real-time buffers and bounded work per sample are essential.
</details>

<details><summary>What is closed-loop deep brain stimulation?</summary>
A neuromodulation system that measures neural biomarkers and adapts stimulation parameters in real time, rather than delivering fixed continuous stimulation; requires strict safety and verification.
</details>

<details><summary>What are the key neuroethics concerns for BCI and neural data?</summary>
Neural data can reveal sensitive health/mental-state information; concerns include privacy, consent, agency, cognitive liberty, security of implants, bias in decoding, equitable access, and risk of harm from stimulation or data misuse.
</details>
