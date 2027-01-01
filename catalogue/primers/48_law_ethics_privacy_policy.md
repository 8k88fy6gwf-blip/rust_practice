# Primer 48: Law, Ethics, Privacy & Technology Policy — Building Accountable Software

> Data protection, privacy engineering, intellectual property, regulation of AI/medical/financial software, security law, accessibility law, and practical governance/audit workflows for Rust teams.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Ethics frameworks, human rights, professional responsibility | [Primer 40 — Education, Accessibility & HCI](40_education_accessibility_hci.md) |
| 2 | Privacy engineering, GDPR/CCPA/HIPAA, consent, de-identification | [Primer 27 — Cryptography & Security](27_cryptography_security.md) |
| 3 | Sector regulation: health, finance, automotive, safety-critical | [Primer 39 — Health Informatics](39_healthcare_medical_informatics.md), [Primer 37 — Aerospace & Control](37_aerospace_automotive_control.md) |
| 4 | IP/open source, audits, incident response, AI governance | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |

**This primer is educational, not legal advice.** Laws vary by jurisdiction and change frequently; consult qualified counsel for actual compliance decisions. Engineering teams should still understand the core obligations because many legal requirements are implemented in code, logs, data pipelines, and operational processes.

## Ethics and professional responsibility

Ethical frameworks: consequentialism (outcomes), deontology (duties/rights), virtue ethics (character), and justice/equity (fair distribution). Applied tech ethics asks who benefits, who is harmed, who is excluded, what power asymmetries exist, and whether users can meaningfully consent. Professional codes (ACM, IEEE) emphasize honest reporting, safety, privacy, conflict-of-interest disclosure, and avoiding harm.

Practical tools: ethics review boards, impact assessments (privacy impact assessment, algorithmic impact assessment, DPIA), stakeholder mapping, value-sensitive design, red-teaming, and whistleblowing channels. "Move fast and break things" is unacceptable for safety-critical or rights-impacting systems. Document decisions and residual risks; avoid ethics washing.

## Privacy engineering and data protection

Core privacy principles (GDPR Art.5, OECD): lawfulness/fairness/transparency, purpose limitation, data minimization, accuracy, storage limitation, integrity/confidentiality, accountability. GDPR also grants data subject rights: access, rectification, erasure, restriction, portability, objection, and automated-decision rights. Legal bases include consent (specific, informed, revocable), contract, legal obligation, vital interests, public task, legitimate interests (with balancing test). **Data Protection Impact Assessments (DPIAs)** are required for high-risk processing.

Technical privacy controls:
- **Data mapping/inventory** and classification (PII/PHI/PCI/sensitive).
- **Consent and preference management** tied to actual data flows.
- **Minimization and retention automation** (TTL deletion pipelines, tombstones, backups).
- **Pseudonymization/encryption** with key separation; never treat hashes of low-entropy identifiers as anonymization.
- **Differential privacy** for aggregate statistics/ML; formal epsilon budgets and privacy accounting.
- **De-identification/aggregation** with re-identification risk assessment (quasi-identifiers, linkage attacks).
- **Access control, audit logging, breach detection**, DSAR (data subject access request) automation, and deletion verification.

GDPR international transfers need safeguards (adequacy decisions, SCCs); CCPA/CPRA in California adds opt-out of sale/sharing, correction/deletion, and limits on sensitive data use. Sector laws (HIPAA in US health, GLBA finance, FERPA education) add stricter controls. Implement privacy by design and by default: defaults minimal, no dark patterns, granular consent, and privacy-preserving telemetry.

## Sector regulation and standards

- **Health:** FDA/EU MDR medical-device rules, IEC 62304 software lifecycle, ISO 14971 risk management, HIPAA privacy/security, FHIR/HL7 interoperability; clinical decision support may be regulated depending on claims.
- **Finance:** SEC/FINRA/MiFID II/EMIR/Basel market-risk and conduct rules, KYC/AML, audit trails, best execution, record retention, model risk management, and consumer lending discrimination (fair-lending) rules. Algorithmic trading has market-abuse/manipulation prohibitions.
- **Automotive/aviation/industrial:** ISO 26262/21448, DO-178C/DO-254, IEC 61508, machinery/radio/emissions rules; product liability applies to software defects.
- **AI:** EU AI Act risk tiers (prohibited, high-risk, transparency, GPAI obligations) and NIST AI RMF (govern/map/measure/manage); prohibited practices and high-risk conformity assessment; transparency for chatbots/synthetic content. US state/federal rules evolve; sector discrimination/civil-rights and consumer-protection laws still apply.
- **Accessibility:** ADA (US), European Accessibility Act, Section 508, WCAG 2.2 as technical benchmark ([Primer 40](40_education_accessibility_hci.md)). Accessibility is often a legal requirement, not optional polish.
- **Cybersecurity:** NIS2, DORA (financial sector), SEC disclosure rules, breach notification timelines, product-security obligations; supply-chain/SBOM requirements.

## Intellectual property, licensing, and open source

Copyright protects source code expression; patents protect inventions; trademarks protect names; trade secrets require reasonable secrecy measures. **Open-source licenses** differ materially: permissive (MIT, Apache-2.0, BSD — notice/patent terms), weak copyleft (LGPL/MPL — file/modification rules), strong copyleft (GPL/AGPL — derivative distribution/source obligations, network use for AGPL), and source-available/commercial licenses. Maintain license inventories (SBOM + license scanner), contributor license agreements (CLA/DCO), attribution files, and export-control/sanctions checks. Don't copy code from restricted sources; respect model/data licenses (LLM outputs, datasets with research-only terms, privacy/consent constraints). Patents can cover algorithms in some jurisdictions; search before commercializing.

## Security, incident response, and accountability

Security failures are legal/regulatory events under breach-notification laws. Requirements include security by design, vulnerability disclosure policies, coordinated vulnerability disclosure, patching SLAs, logging/monitoring, tabletop incident exercises, and post-incident reports. Vendor/supplier due diligence and software bills of materials (SBOM) respond to supply-chain laws. Preserve evidence; respect legal hold; avoid destroying logs during investigation. Privacy-preserving logging: never log secrets/PHI/tokens; redact and set retention.

## Rust for governance and compliance engineering

Rust can encode compliance invariants in types and tooling: policy-as-code engines (Cedar/Regorus), consent/entitlement services, audit-log signers and tamper-evident logs (hash chains/Merkle trees), data-lineage tracers, redaction pipelines, access-control decision engines, differential-privacy libraries, and SBOM/license scanners (`cargo-deny`, `cargo-about`, `cyclonedx-bom` ecosystem). Memory safety and strong types reduce vulnerabilities; still need threat modeling, dependency review, and auditability.

| Crate / tool | Use |
|---|---|
| `cedar-policy` / OPA clients | Policy-as-code authorization decisions |
| `cargo-deny` / `cargo-about` | License/dependency policy and attribution |
| `sha2` / `ed25519-dalek` | Tamper-evident audit logs and signatures |
| `serde` / `arrow` / `polars` | Lineage, retention, and DSAR processing pipelines |
| `tracing` + redaction layer | Structured audit logs without sensitive data |
| `rustls` / `zeroize` | Secure transport and secret handling |

## Hands-on exercises

1. Create a data inventory/flow map for a toy app; classify PII fields and map GDPR/CCPA obligations.
2. Implement a consent ledger and a retention/TTL deletion job with verification tests.
3. Implement a tamper-evident audit log with hash chaining and verify tampering detection.
4. Draft a DPIA and algorithmic impact assessment for a toy resume-screening model.
5. Run a license/SBOM audit on a Rust workspace and produce a notice/attribution file.
6. Build an incident-response tabletop with breach notification timeline and evidence preservation checklist.

## Further reading

- [GDPR official text (EUR-Lex)](https://eur-lex.europa.eu/eli/reg/2016/679/oj)
- [NIST AI Risk Management Framework](https://www.nist.gov/itl/ai-risk-management-framework)
- [European Commission — AI Act overview](https://digital-strategy.ec.europa.eu/en/policies/regulatory-framework-ai)
- [W3C WCAG 2.2](https://www.w3.org/TR/WCAG22/)
- [Rust `cargo-deny` documentation](https://docs.rs/cargo-deny/latest/cargo_deny/)
- [Rust `cedar-policy` documentation](https://docs.rs/cedar-policy/latest/cedar_policy/)
- [FTC data privacy and security resources](https://www.ftc.gov/business-guidance/privacy-security)
