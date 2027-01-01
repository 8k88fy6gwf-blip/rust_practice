# Primer 39: Healthcare, Medicine & Health Informatics — Clinical Data, Imaging, Signals & Safer Software

> Clinical interoperability (HL7, FHIR, terminologies), DICOM imaging, biosignal processing, privacy/de-identification, medical-device standards, and validated Rust software.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Clinical data models, interoperability, terminologies | [Primer 34 — Data Engineering](34_data_engineering_analytics.md) |
| 2 | Imaging (DICOM), biosignals (ECG/EEG), clinical analytics | [Primer 31 — Mathematics](31_mathematics_numerical_computing.md), [Primer 30 — Physics](30_physics_scientific_simulation.md) |
| 3 | Privacy, security, de-identification, equity | [Primer 27 — Cryptography & Security](27_cryptography_security.md) |
| 4 | Medical-device software, validation, regulatory evidence | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |

**Educational primer only: do not use toy code for clinical decisions, diagnosis, treatment, or medical devices without regulatory clearance, clinical validation, and a quality management system.** Patient safety and privacy are primary.

## Clinical data and interoperability

Electronic health records (EHRs) contain demographics, encounters, notes, orders, medications, labs, problems, and imaging. Standards:
- **HL7 v2** segment-delimited messages (ADT, ORM, ORU) still dominate hospital interfaces; parsing requires escaping, segment ordering, and version handling.
- **FHIR** (Fast Healthcare Interoperability Resources) is a modern REST/JSON/XML model of typed resources (Patient, Observation, Condition, MedicationRequest, Encounter) with references, bundles, profiles, and terminology bindings. SMART on FHIR adds OAuth2 authorization and app launch context.
- **Terminologies:** ICD-10-CM/PCS for diagnoses/procedures, SNOMED CT for clinical concepts, LOINC for observations/labs, RxNorm for medications, CPT for billing, and HL7 terminology services. Maps between terminologies are lossy and versioned.
- **CDS Hooks** integrates clinical decision support into EHR workflows.

Time and units are subtle: medication doses, lab units (mg/dL vs mmol/L), timestamps/time zones, and code versions. Never silently coerce units; validate ranges and flag implausible values. Master patient index/identity matching and consent/access-control are major real-world challenges.

## Medical imaging and biosignals

**DICOM** encapsulates image data plus metadata (patient/study/series/sop UIDs, modality, pixel spacing, orientation, rescale slope/intercept, windowing, transfer syntaxes). Compressed transfer syntaxes include JPEG, JPEG 2000, RLE, and Deflated Explicit VR; orientation tags map pixel coordinates to patient coordinates (LPS). Study/series hierarchy and oncological annotations (RTSTRUCT/SEG) matter clinically. De-identification requires removing or cleaning burned-in pixel text and private tags, not just header fields.

**Biosignals**:
- **ECG**: electrode placements, sampling rate, filtering (baseline wander, 50/60 Hz notch, band-pass), QRS detection (Pan-Tompkins), heart-rate variability metrics, arrhythmia analysis.
- **EEG**: montages, reference, artifact rejection (EOG/EMG), spectral bands (delta/theta/alpha/beta/gamma), event-related potentials.
- **PPG/SpO2, respiration, EMG, wearable accelerometry**: motion artifacts, calibration, drift.

Signal processing must respect anti-aliasing, windowing for spectral analysis, and patient safety limits. Validate algorithms on diverse populations, sampling rates, lead configurations, and noisy data; report sensitivity/specificity/PPV with confidence intervals and prevalence context.

## Privacy, ethics, and health equity

Regulations: HIPAA (US) protects PHI with administrative/physical/technical safeguards; GDPR (EU) treats health data as special category; other jurisdictions vary. **De-identification** methods include Safe Harbor (remove 18 identifiers) and Expert Determination; pseudonymization and differential privacy reduce re-identification risk but must consider linkage attacks. Encrypt at rest/in transit, role-based access, audit logs, and minimum necessary access.

Clinical ML pitfalls: label leakage (e.g., using billing codes as ground truth), dataset shift across hospitals/devices, shortcut learning, class imbalance, missing-not-at-random data, and demographics bias. Evaluate calibration (Brier score, reliability curves), subgroup performance, and prospective clinical utility. Explainability and clinician workflow integration matter; never replace clinical judgment silently. Ensure accessibility and consider disparities in data collection and deployment.

## Medical-device software and regulation

**IEC 62304** defines medical device software lifecycle processes (planning, requirements, architecture, detailed design, unit/integration/system testing, release, maintenance) and safety classes A/B/C based on harm potential. Software hazard analysis (ISO 14971 risk management) identifies hazardous situations and mitigations. FDA software guidance (SaMD, AI/ML-enabled devices), EU MDR/IVDR, and cybersecurity/premarket guidance apply depending on jurisdiction and claims. Off-the-shelf software (OTS/SOUP) needs evaluation and anomaly tracking. Change control, traceability, configuration management, and post-market surveillance are required.

Safer implementation practices: avoid undefined behavior; explicit error handling; bounded memory/latency; deterministic validation; no silent failures; logging that protects PHI; human factors and usability engineering (IEC 62366). Rust helps with memory safety and concurrency, but `unsafe`, FFI, panics, integer overflow, and dependency risk still require rigorous processes. Validate third-party libraries and toolchains (e.g., qualified compilers) for high-risk systems.

## Rust ecosystem & crates

| Crate / tool | Use |
|---|---|
| `dicom-rs` (`dicom-object`, `dicom-pixeldata`, `dicom-dict`) | DICOM parsing, pixel decoding, dictionaries |
| `fhir` / `fhirclient` ecosystem | FHIR models and client tooling (check maturity/API) |
| `hl7` / custom parsers | HL7 v2 message parsing (verify crate maintenance) |
| `rustls` / `ring` / `aws-lc-rs` | TLS and cryptographic primitives |
| `ndarray` / `rustfft` | Signal/image processing |
| `plotters` | Diagnostics and signal plots |
| `serde` / `quick-xml` | JSON/XML data interchange |
| `proptest` / `cargo-fuzz` | Parser robustness and property testing |

## Verification and quality practices

- Unit/property tests on parsers with malformed/edge-case messages and fuzzing (HL7/DICOM/XML are attack surfaces).
- Golden datasets with known clinical/signal/image outcomes; test across devices, sampling rates, and languages.
- Traceability from user needs/hazards to requirements to code/tests; independent verification/validation.
- Performance and reliability testing under realistic loads and degraded conditions; alarm/failure-mode testing.
- Security threat modeling, dependency/SBOM management, vulnerability monitoring, and privacy impact assessments.

## Hands-on exercises

1. Parse HL7 v2 ADT and FHIR Observation bundles into a typed model; validate units and codes.
2. Parse DICOM headers and decode pixel data; verify orientation and rescale values on a sample phantom.
3. Implement QRS detection on ECG signals and validate against annotated beats.
4. Design a de-identification checklist for DICOM/CSV datasets, including burned-in text hazards.
5. Write a risk-management trace from a toy infusion-pump hazard to software requirements and tests.
6. Build a calibration/subgroup evaluation report for a clinical prediction model.

## Further reading

- [HL7 FHIR R4 specification](https://hl7.org/fhir/R4/)
- [DICOM standard](https://www.dicomstandard.org/)
- [dicom-rs project](https://github.com/Enet4/dicom-rs)
- [HL7 version 2 product brief](https://www.hl7.org/implement/standards/product_brief.cfm?product_id=185)
- [WHO digital health guidelines](https://www.who.int/publications/i/item/9789240020924)
