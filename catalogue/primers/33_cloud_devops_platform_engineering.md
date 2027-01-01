# Primer 33: Cloud, DevOps & Platform Engineering — Infrastructure, Observability & Reliability

> Containers, Kubernetes, infrastructure as code, CI/CD, SLOs, telemetry, supply-chain security, and Rust-based platform tooling for reliable production systems.

---

## Roadmap and how to use this primer

| Stage | Focus | Pair with |
|---|---|---|
| 1 | Linux isolation, containers, Kubernetes primitives | [Primer 24 — Operating Systems](24_operating_systems_internals.md) |
| 2 | IaC, CI/CD, progressive delivery, secrets | [Primer 28 — Testing & Verification](28_testing_and_verification.md) |
| 3 | SRE: SLIs/SLOs, observability, incident response | [Primer 25 — Distributed Systems](25_distributed_systems_consensus.md) |
| 4 | Platform engineering and Rust ecosystem | [Primer 23 — Compilers & VMs](23_compilers_interpreters_vms.md) for WASM edge |

Platform engineering is product development for internal developers: reduce cognitive load while making safe, observable, reversible deployments the path of least resistance.

## Linux, containers, and orchestration

Containers are ordinary Linux processes isolated with namespaces (PID, mount, network, user, UTS, IPC), cgroups (CPU/memory/IO limits), and capabilities/seccomp. OCI images are layered filesystems; minimize attack surface with distroless/static binaries, non-root users, read-only filesystems, and pinned base image digests.

**Kubernetes** reconciles desired state stored in the API server through controllers. Core objects: Pods (scheduling unit), Deployments/StatefulSets/DaemonSets (workload controllers), Services/Ingress/Gateway (networking), ConfigMaps/Secrets, and RBAC/service accounts. Controllers are watch-loop state machines; CRDs + operators extend the API for databases, queues, and certificates. Be explicit about resource requests/limits, pod disruption budgets, readiness/liveness probes, topology spread, and autoscaling signals.

```rust
// kube-rs style reconciler sketch (illustrative; see docs.rs/kube for exact API).
use kube::{Api, Client, ResourceExt};
use k8s_openapi::api::apps::v1::Deployment;

async fn reconcile(name: &str, client: Client) -> Result<(), kube::Error> {
    let deploys: Api<Deployment> = Api::namespaced(client, "default");
    let existing = deploys.get_opt(name).await?;
    println!("desired={name} present={}", existing.is_some());
    Ok(())
}
```

## Infrastructure as code and delivery

Infrastructure as Code (Terraform, OpenTofu, Pulumi, Crossplane) makes cloud resources versioned and reviewable. Best practices: remote state with locking, least-privilege roles, policy-as-code (OPA/Rego, Cedar), drift detection, and module boundaries aligned to ownership. Never store secrets in state or Git; inject from secret managers with short-lived credentials (OIDC federation).

CI pipelines should be hermetic, cache only trusted artifacts, run unit/integration/security checks, produce signed provenance (SLSA), and use **progressive delivery**: canary, blue/green, feature flags with kill switches, and automated rollback tied to SLOs. Database migrations require expand/contract compatibility and backup/restore drills.

## SRE, observability, and reliability

Service Level Indicators (SLIs) are measured user-facing signals (latency, error rate, availability, saturation). SLOs set targets (e.g., 99.9% of requests < 300 ms over 30 days); error budgets balance reliability work against feature velocity. Alert on **symptom burn rate**, not every CPU spike.

The three pillars of observability:
- **Metrics**: low-cardinality time series (Prometheus/OpenTelemetry); histograms for latency.
- **Logs**: structured JSON with trace/span IDs; sample high-volume logs; avoid PII.
- **Traces**: distributed context propagation (W3C Trace Context) across async services via OpenTelemetry.

Additional signals: continuous profiling (pprof/eBPF), audit trails, deploy markers, and synthetic probes. Incident response needs clear roles, blameless postmortems, runbooks, and actionable alerts. Capacity planning uses load tests and queueing theory: latency rises sharply as utilization approaches 100%.

## Security and supply chain

Threat-model the delivery pipeline: dependency confusion, typosquatting, compromised build runners, leaked tokens, and over-privileged service accounts. Mitigations: lockfiles, `cargo deny`/`cargo audit`, SBOMs (CycloneDX/SPDX), SLSA provenance, signed images (cosign/Sigstore), secret scanning, short-lived workload identity, and network policies. Runtime security: seccomp/AppArmor, admission controllers, and egress restrictions.

## Rust ecosystem & crates

| Crate / tool | Role |
|---|---|
| `kube` / `k8s-openapi` | Kubernetes client and CRD controllers/operators |
| `opentelemetry` + `tracing` | Metrics, traces, logs and structured instrumentation |
| `tonic` / `prost` | gRPC services and protobuf (cloud APIs, service mesh) |
| `axum` / `hyper` | HTTP services and gateways |
| `bollard` | Docker API client |
| `clap` / `figment` | CLIs and layered configuration |
| `cargo-audit` / `cargo-deny` | Dependency vulnerability and license policy checks |
| `wasmtime` | WASM plugins and edge/serverless isolation |

## Reliability testing

Test infrastructure with policy unit tests (`conftest`, OPA), Kubernetes dry-runs and kind/k3s clusters, chaos experiments (pod kill, network delay, zone loss), and load tests. Use golden manifests (`kubeconform`, `kustomize build`) in CI. Practice restoring backups before you need them.

## Hands-on exercises

1. Write a small Kubernetes operator in Rust using `kube` that reconciles a custom resource to a Deployment.
2. Build a multi-stage distroless Rust container and scan it for vulnerabilities and secrets in CI.
3. Define SLIs/SLOs and burn-rate alerts for an HTTP service; emit Prometheus histograms and traces.
4. Create a canary deployment workflow with automated rollback based on error budget burn.
5. Generate an SBOM and SLSA provenance attestation for a release artifact.
6. Run a chaos experiment on a local kind cluster and write a blameless postmortem.

## Further reading

- [Kubernetes architecture documentation](https://kubernetes.io/docs/concepts/architecture/)
- [OpenTelemetry documentation](https://opentelemetry.io/docs/)
- [Google SRE Book](https://sre.google/books/)
- [Rust `kube` documentation](https://docs.rs/kube/latest/kube/)
- [Rust `opentelemetry` documentation](https://docs.rs/opentelemetry/latest/opentelemetry/)
- [SLSA supply-chain security framework](https://slsa.dev/)
- [CNCF Cloud Native Landscape](https://landscape.cncf.io/)
