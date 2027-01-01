# Cloud, DevOps & Platform Engineering — Active Recall Q&A Bank

Companion to [Primer 33 — Cloud, DevOps & Platform Engineering](../catalogue/primers/33_cloud_devops_platform_engineering.md). Drill containers, Kubernetes, IaC, delivery, SRE, observability, and supply-chain security.

<details><summary>What Linux primitives implement containers?</summary>
Namespaces isolate process/PID, mount, network, user, UTS, and IPC views; cgroups limit and account CPU, memory, and I/O; capabilities/seccomp restrict privileges. Containers share the host kernel rather than virtualizing hardware.
</details>

<details><summary>What is a Kubernetes controller/reconciler loop?</summary>
A controller watches desired objects and actual cluster state, then performs idempotent steps to converge actual state to desired state. CRDs plus custom controllers form operators.
</details>

<details><summary>Why are readiness and liveness probes different?</summary>
Readiness controls whether a pod receives traffic and can recover without restarting; liveness restarts a stuck process. Misusing liveness can cause crash loops under temporary load or dependency failures.
</details>

<details><summary>What is Infrastructure as Code and what makes it safe?</summary>
Declarative resource definitions stored in version control, reviewed, and applied idempotently. Remote state with locking, least-privilege credentials, plan review, drift detection, and secret managers make it safe.
</details>

<details><summary>Why should secrets never live in Terraform state or Git?</summary>
State files often contain plaintext secrets and are widely readable; Git history is permanent. Use a secret manager and reference secret IDs with short-lived, workload-identity credentials.
</details>

<details><summary>What is progressive delivery?</summary>
Releasing changes gradually with canary/blue-green deployments, feature flags, automated analysis, and rollback so blast radius is limited and measurable.
</details>

<details><summary>Define SLI, SLO, and error budget.</summary>
An SLI is a measured reliability signal (e.g., success rate, p99 latency); an SLO is the target for that SLI; the error budget is the allowed unreliability (1 - SLO) used to balance risk and feature velocity.
</details>

<details><summary>Why alert on multi-window burn rates instead of raw thresholds?</summary>
Burn-rate alerts detect fast and slow consumption of the error budget with good precision/recall, reducing alert fatigue compared with alerting on every transient error spike.
</details>

<details><summary>What are the three pillars of observability?</summary>
Metrics (aggregated numeric time series), logs (discrete structured events), and traces (causally linked request paths across services via propagated context). Profiling is often called a fourth pillar.
</details>

<details><summary>Why is high-cardinality telemetry dangerous?</summary>
Per-user or per-request labels explode time-series count, memory, and query cost. Keep metric labels bounded; put high-cardinality detail in traces/logs and sample.
</details>

<details><summary>What is OpenTelemetry and why use it?</summary>
A vendor-neutral standard and SDK/API for traces, metrics, and logs with context propagation (W3C Trace Context), letting services export to multiple backends without lock-in.
</details>

<details><summary>What does an SBOM contain and why is it useful?</summary>
A Software Bill of Materials lists components and dependencies with versions and identifiers. It speeds vulnerability response, license compliance, and supply-chain audits.
</details>

<details><summary>What is SLSA provenance?</summary>
Signed metadata describing how an artifact was built (source, builder, inputs, parameters). It enables verification that an artifact came from the expected trusted build process.
</details>

<details><summary>Why are short-lived workload identities preferred over static cloud keys?</summary>
They reduce credential theft impact and remove manual rotation. OIDC federation lets CI/Kubernetes exchange its identity for short-lived scoped cloud credentials.
</details>

<details><summary>What is canary analysis and what signal should drive rollback?</summary>
A small fraction of traffic goes to the new version while SLIs/error budget burn are compared against baseline; exceeding thresholds triggers automated rollback.
</details>

<details><summary>Why do database migrations need expand/contract?</summary>
Old and new app versions run concurrently during rollout. Expand adds backward-compatible schema changes, deploy code, backfill, then contract removes old fields only after old versions drain.
</details>

<details><summary>What is the difference between requests and limits in Kubernetes?</summary>
Requests drive scheduling and guaranteed resources; limits cap usage (CPU throttling, memory OOMKill). Setting requests appropriately affects QoS and eviction behavior.
</details>

<details><summary>How does Rust fit cloud-native tooling?</summary>
Rust provides fast, memory-safe static binaries for CLI/operators/network proxies (e.g., `kube` operators, `tonic` gRPC, `axum` services, `wasmtime` plugins) with low cold-start and no GC pauses.
</details>

<details><summary>What should a blameless postmortem contain?</summary>
Timeline, impact, detection, root causes/contributing factors, what went well/poorly, and concrete action items with owners and deadlines. Focus on system fixes rather than individual blame.
</details>

<details><summary>Which checks belong in a secure CI/CD pipeline?</summary>
Lockfile and dependency audit/deny checks, SAST/secret scanning, SBOM and signed provenance, hermetic builds, least-privilege ephemeral runners, artifact signing, and deployment verification/policy gates.
</details>
