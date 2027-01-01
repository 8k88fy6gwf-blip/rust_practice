# Healthcare, Medicine & Health Informatics — Active Recall Q&A Bank

Companion to [Primer 39 — Healthcare, Medicine & Health Informatics](../catalogue/primers/39_healthcare_medical_informatics.md). Covers EHR standards, FHIR/HL7, terminologies, DICOM, biosignals, privacy, device safety, and Rust tooling.

<details><summary>What is the difference between HL7 v2 and FHIR?</summary>
HL7 v2 uses segment/field-delimited messages (e.g., ADT, ORU) widely deployed in hospitals. FHIR is a resource-oriented RESTful standard using JSON/XML with typed resources, references, profiles, and terminology bindings.
</details>

<details><summary>What is a FHIR Bundle and how are resources linked?</summary>
A Bundle is a container of entries (resources or history) used for searchsets, transactions, and documents. Resources reference each other via relative/absolute URLs or identifiers within the Bundle.
</details>

<details><summary>Name common healthcare terminologies and their purposes.</summary>
SNOMED CT for clinical concepts, LOINC for laboratory/observations, ICD-10 for diagnoses/billing, CPT for procedures, and RxNorm for medications. Maps between them are versioned and can be lossy.
</details>

<details><summary>Why are units and timestamps high-risk in clinical software?</summary>
Wrong unit conversion (e.g., mg/dL vs mmol/L) or time zone/order errors can cause incorrect dosing or temporal ordering. Always store units explicitly, validate ranges, and preserve timestamp precision/time zone.
</details>

<details><summary>What is CDS Hooks and SMART on FHIR?</summary>
CDS Hooks lets EHRs invoke external clinical decision support services at workflow points. SMART on FHIR provides OAuth2-based launch context and authorization for apps embedding in EHRs.
</details>

<details><summary>What does DICOM store besides pixel data?</summary>
Patient/study/series/SOP UIDs, modality, acquisition parameters, pixel spacing/orientation, rescale slope/intercept, windowing, annotations, and transfer syntax metadata needed to interpret image pixels correctly.
</details>

<details><summary>Why can de-identifying DICOM headers be insufficient?</summary>
Burned-in text inside pixel data (ultrasound/screenshots), private tags, unique device/protocol details, and face reconstruction from 3D imaging can re-identify patients. Pixel redaction and expert review may be required.
</details>

<details><summary>What preprocessing is typical for ECG analysis?</summary>
Band-pass/notch filtering for baseline wander and power-line noise, QRS detection (e.g., Pan-Tompkins), beat segmentation, and rhythm/interval measurement, evaluated across sampling rates and leads.
</details>

<details><summary>What are common artifacts in EEG and how are they handled?</summary>
Eye blinks/movements (EOG), muscle activity (EMG), electrode pops, and line noise. Filtering, ICA/regression, and artifact rejection remove them while preserving neural signal; report montage/reference.
</details>

<details><summary>What is differential privacy in health data?</summary>
A formal guarantee bounding the influence of any single patient's record on outputs by adding calibrated noise (or using privacy mechanisms). It reduces re-identification risk while managing utility loss.
</details>

<details><summary>What is a linkage attack on de-identified health data?</summary>
Combining quasi-identifiers (age, ZIP, dates, rare diagnoses) with external datasets to re-identify individuals even when direct identifiers were removed.
</details>

<details><summary>What are common pitfalls in clinical machine learning?</summary>
Label leakage, shortcut features, treatment/selection bias, distribution shift across sites/devices, miscalibration, class imbalance, and subgroup performance disparities. Evaluate calibration and prospective utility.
</details>

<details><summary>What is IEC 62304 and what are its software safety classes?</summary>
A medical-device software lifecycle standard covering planning through maintenance. Classes A (no injury possible), B (non-serious injury possible), C (death or serious injury possible) determine process rigor.
</details>

<details><summary>What does ISO 14971 require?</summary>
Risk management for medical devices: identify hazards/hazardous situations, estimate and evaluate risk, implement risk controls, verify effectiveness, and monitor residual risk across the lifecycle.
</details>

<details><summary>Why must software changes be controlled for medical devices?</summary>
Changes can introduce new hazards or invalidate verification evidence. Configuration management, impact analysis, regression testing, and approval ensure the marketed device remains validated.
</details>

<details><summary>What is HIPAA and what does it require for software handling health data?</summary>
US regulation protecting PHI with administrative, physical, and technical safeguards: access control, audit controls, integrity, transmission security, de-identification rules, and minimum necessary use/disclosure.
</details>

<details><summary>How can Rust improve health software safety, and what remains risky?</summary>
Memory and thread safety reduce buffer overflows and data races. Risks remain in unsafe/FFI, dependency supply chain, panics, numeric/unit errors, concurrency behavior, and regulatory/clinical validation, which tools alone cannot provide.
</details>

<details><summary>Which Rust crates help with DICOM and health standards?</summary>
`dicom-rs` crates parse DICOM objects, dictionaries, and pixel data; FHIR/HL7 crates exist with varying maturity, so verify maintenance and completeness; `quick-xml`/`serde` help with XML/JSON interchange.
</details>

<details><summary>What should tests cover for a medical-data parser?</summary>
Valid/invalid messages, encoding/escaping, missing optional fields, unknown codes, unit edge cases, huge/truncated payloads, and fuzzing. Parsers should fail safely with explicit errors and never silently drop critical fields.
</details>

<details><summary>What is the role of clinical validation before deployment?</summary>
Prospective evaluation in the intended population/workflow, calibration and subgroup analysis, comparison to standard of care, safety monitoring, and regulatory/ethics review. Algorithmic accuracy alone is insufficient for clinical benefit.
</details>
