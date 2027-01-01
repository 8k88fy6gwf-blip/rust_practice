# Law, Ethics, Privacy & Technology Policy — Active Recall Q&A Bank

Companion to [Primer 48 — Law, Ethics, Privacy & Technology Policy](../catalogue/primers/48_law_ethics_privacy_policy.md). Covers ethics, GDPR/CCPA privacy engineering, sector regulation, IP/licensing, and accountable engineering.

<details><summary>What are the GDPR data processing principles?</summary>
Lawfulness, fairness and transparency; purpose limitation; data minimization; accuracy; storage limitation; integrity and confidentiality; and accountability.
</details>

<details><summary>Name the GDPR data subject rights.</summary>
Access, rectification, erasure, restriction of processing, data portability, objection, and rights related to automated decision-making/profiling (plus withdrawal of consent where applicable).
</details>

<details><summary>What makes consent valid under GDPR?</summary>
Freely given, specific, informed, unambiguous indication of wishes, revocable at any time, and distinguishable from other matters. Pre-ticked boxes and dark patterns don't qualify.
</details>

<details><summary>What is a DPIA and when is it needed?</summary>
A Data Protection Impact Assessment documents processing purposes, necessity/proportionality, risks to rights, and mitigations. It is required for high-risk processing (e.g., large-scale sensitive data, systematic monitoring, profiling).
</details>

<details><summary>What is pseudonymization vs anonymization?</summary>
Pseudonymization replaces identifiers while keeping a re-identification key, so data remains personal under GDPR. Anonymization irreversibly prevents re-identification; it must withstand linkage attacks, not just remove names.
</details>

<details><summary>Why is hashing low-entropy identifiers not anonymization?</summary>
Small identifier spaces (e.g., ZIP+DOB) can be brute-forced or linked to external datasets, so hashes remain identifying or pseudonymous; proper de-identification requires analysis and safeguards.
</details>

<details><summary>What is differential privacy and why is epsilon important?</summary>
A formal guarantee that one record's presence changes output distribution by at most a bounded factor/noise scale; epsilon budgets trade privacy loss against utility and must be accounted across queries.
</details>

<details><summary>Name key CCPA/CPRA obligations for businesses.</summary>
Consumer rights to know/access, delete, correct, opt out of sale/sharing (and limit use of sensitive data), non-discrimination for exercising rights, privacy notices, and reasonable security.
</details>

<details><summary>What is the difference between deontology and consequentialism?</summary>
Deontology judges actions by duties/rules and rights regardless of consequences; consequentialism judges by outcomes (e.g., maximizing welfare). Tech ethics uses both alongside virtue and justice perspectives.
</details>

<details><summary>What are the main open-source license categories?</summary>
Permissive (MIT/Apache-2.0/BSD), weak copyleft (LGPL/MPL), strong copyleft (GPL/AGPL), and proprietary/source-available. Obligations cover notices, source release, modification disclosure, and patent grants.
</details>

<details><summary>Why can AGPL matter for network services?</summary>
AGPL's network clause generally requires providing corresponding source to users who interact over a network with modified AGPL-covered software, making SaaS use a compliance consideration.
</details>

<details><summary>What is an SBOM and how does it relate to regulation?</summary>
A Software Bill of Materials lists components/versions/licenses; it supports vulnerability response, license compliance, and emerging cybersecurity/supply-chain regulations.
</details>

<details><summary>How does the EU AI Act classify risk?</summary>
It prohibits certain practices, imposes heavy obligations on high-risk AI systems (risk management, data governance, technical documentation, human oversight, conformity assessment), and adds transparency/GPAI obligations for other systems.
</details>

<details><summary>What is the NIST AI RMF structure?</summary>
Four functions: Govern (culture, policies, accountability), Map (context/risks), Measure (analysis/metrics), Manage (response, monitoring), with trustworthiness characteristics like validity, safety, security, accountability, transparency, and fairness.
</details>

<details><summary>How should a software team implement privacy by design in Rust services?</summary>
Maintain data maps/classification, enforce minimization/retention jobs, encrypt and separate keys, redact sensitive fields in logs, implement access control/policy-as-code, audit actions tamper-evidently, and test DSAR/deletion flows.
</details>

<details><summary>What belongs in a security incident response plan?</summary>
Preparation/roles, detection and triage, containment, evidence preservation, legal/notification timelines (e.g., GDPR 72h where required), communication, eradication, recovery, and blameless postmortem with regulatory documentation.
</details>
