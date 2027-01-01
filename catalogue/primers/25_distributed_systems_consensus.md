# Primer 25: Distributed Systems — Replication, Consensus, Consistency & Failure

> From RPC and failure models to replication, quorum consensus, Raft, clocks, transactions, CRDTs, sharding, and observability — the mental models and the Rust ecosystem for building systems that keep working when machines and networks fail.

---

## 0. Roadmap and how to use this primer

A distributed system is several computers cooperating over an unreliable network. The hard part is not making it work when everything is up — it is making it behave predictably when messages are delayed, dropped, duplicated, reordered, or a machine dies at the worst moment.

| Stage | Concept | You can explain… |
| :---: | :--- | :--- |
| 1 | Failure models & RPC | at-most/at-least/exactly-once, idempotency, timeouts, partial failure |
| 2 | Consistency models | linearizability, sequential, causal, read-your-writes, eventual |
| 3 | Replication | leader-follower, quorums, log replication, read-after-write |
| 4 | Consensus | Paxos, Raft election, log matching, commit, membership change |
| 5 | Time & clocks | Lamport/vector/HLC clocks, clock skew, lease vs fencing tokens |
| 6 | Distributed transactions | 2PC, sagas, outbox, distributed snapshots, idempotency keys |
| 7 | Convergence | CRDTs, gossip, anti-entropy, Merkle trees, last-write-wins pitfalls |
| 8 | Sharding & routing | consistent hashing, rendezvous hashing, rebalancing, hotspots |
| 9 | Observation & testing | tracing, SLOs, fault injection, Jepsen, linearizability checking |
| 10 | Frontier | Spanner/TrueTime, Calvin, BFT, actor frameworks, serverless state |

Companion reading in this repo: [Primer 22 — Networking Crash Course](22_networking_crash_course.md), [Primer 26 — Database Internals](26_database_internals.md), [Primer 04 — CS Theory & Complexity](04_cs_theory_and_complexity.md), and [Primer 06 — Systems, Memory & Concurrency](06_systems_memory_and_concurrency.md).

---

## 1. Failure models, RPC, and the end-to-end problem

Distributed programming is single-machine programming plus **partial failure**: some components fail while others continue, and you cannot distinguish a crashed node from a slow one or a partitioned one without timeouts.

- **Failure classes:** crash-stop (stops forever), crash-recovery (restarts with durable state), omission (drops messages), Byzantine (arbitrary/malicious behavior, requires f < n/3). Real networks also duplicate, reorder, and delay messages.
- **The two-generals / FLP intuition:** with an asynchronous network and even one crash failure, deterministic consensus cannot guarantee termination. Real systems escape by assuming partial synchrony (timeouts eventually work) and using randomized election timeouts.
- **RPC semantics under retries:**
  - *at-most-once*: never retry; may drop the call.
  - *at-least-once*: retry until acknowledged; may execute twice unless **idempotent**.
  - *exactly-once* is not a transport property; it is achieved by *effectively-once* processing: deduplicate with idempotency keys and transactional outbox/inbox tables.
- **Timeouts and backoff:** always set timeouts; retry with exponential backoff plus jitter to avoid retry storms; cap retries; use circuit breakers and load shedding. Distinguish retryable errors (timeouts, 503, connection reset) from deterministic failures.
- **Request identity:** attach a client-generated request ID; the server stores results keyed by ID for the dedup window. This is how payment APIs avoid double charges.
- **Queues and brokers:** decouple producers and consumers (Kafka, NATS JetStream, RabbitMQ, Redis Streams). At-least-once delivery + idempotent consumers is the usual pattern.
- **Backpressure:** bounded queues, credits/flow control (HTTP/2, QUIC, gRPC), and load shedding are mandatory; unbounded queues turn overload into latency collapse.

```rust
// Idempotent retry loop sketch
async fn call_with_retry<F, T, E>(mut op: F, max: u32) -> Result<T, E>
where
    F: FnMut(u32) -> Result<T, E>,
{
    let mut attempt = 0;
    loop {
        attempt += 1;
        match op(attempt) {
            Ok(v) => return Ok(v),
            Err(e) if attempt >= max || !is_retryable(&e) => return Err(e),
            Err(_) => {
                let base = 50u64 << attempt.min(6);
                let jitter = rand_jitter(base / 2);
                std::thread::sleep(std::time::Duration::from_millis(base + jitter));
            }
        }
    }
}
fn is_retryable<E>(_: &E) -> bool { true } // refine per error type
fn rand_jitter(max: u64) -> u64 { max / 3 }
```

---

## 2. Consistency models

Consistency defines which results concurrent operations may observe. Stronger models are easier to reason about and more expensive to implement.

- **Linearizability (strongest single-object model):** every operation appears to take effect atomically at some instant between its invocation and response, respecting real-time order. If a write completes before a read starts, the read must see it. It is *composable* (local property). Checking it requires histories and a linearizability checker (Knossos/Porcupine).
- **Sequential consistency:** operations appear in some total order consistent with program order per process, but not necessarily real-time.
- **Causal consistency:** writes that are causally related (read-from, program order, transitive) are seen in the same order by all processes; concurrent writes may be ordered differently. Vector clocks capture causality.
- **Session guarantees:** read-your-writes, monotonic reads, monotonic writes, writes-follow-reads — cheap properties clients actually care about, often implementable by sticking a session to a replica or tracking a version token.
- **Eventual consistency:** if updates stop, all replicas eventually converge. Weak alone; need conflict resolution (CRDTs, LWW, application merge).
- **CAP and PACELC:** during a network partition a replicated system chooses consistency or availability (CAP). Even without partitions, it trades latency and consistency (PACELC: if Partition then Availability/Consistency else Latency/Consistency).
- **Implementation levers:** single-leader replication with synchronous or quorum writes, read from leader or quorum, version tokens, read repair, lease reads, and client-side causal tokens.

Rule of thumb: pick the *weakest* model that makes the application correct, and make the remaining anomalies explicit in the API (e.g. return a version/staleness token to the user).

---

## 3. Replication

Replication keeps copies of data on multiple nodes for durability, availability, and read scaling.

- **Leader–follower (primary–backup):** all writes go to the leader, which orders them into a log and streams it to followers. Reads can be served by followers if staleness is acceptable. Failover promotes the most up-to-date follower; split-brain is avoided with leases/fencing or a consensus layer.
- **Synchronous vs asynchronous:** synchronous waits for followers (durable against leader loss, higher latency); asynchronous acknowledges at the leader (fast, risks losing recent writes on failover). Semi-synchronous requires at least one replica to ack.
- **Quorums:** with N replicas, write to W and read from R such that W + R > N ⇒ any read sees the latest completed write. With N=3, W=2, R=2 tolerates one failure. Quorum reads need version comparison and read repair. Strict quorum assumptions break under sloppy quorums/hinted handoff (Dynamo) and during reconfiguration.
- **Log replication:** the leader assigns monotonically increasing log indices/terms; followers append and acknowledge; the leader advances the *commit index* when an entry is stored on a quorum and applies entries to the state machine in order. Deterministic state machines + identical logs ⇒ identical state.
- **Change data capture (CDC):** stream the replication log to other systems (Debezium, logical replication, WAL shipping) rather than dual-writing from the app. Avoids inconsistent dual writes.
- **Failover hazards:** stale leaders (fencing tokens required), lost uncommitted writes, duplicate application, and divergent logs (resolved by consensus protocol, never ad hoc).
- **Multi-leader & leaderless:** multi-region writes reduce latency but require conflict handling; leaderless (Dynamo-style quorums) with vector clocks or CRDTs requires reconciliation on read.

Rust crates: `tokio`, `tonic` (gRPC), `tarpc`, `raft-rs` (TiKV's Raft), `openraft`, `redb`/`sled` for local state, `serde` for wire types. Build a toy replicated log on top of a simple TCP protocol before trusting a library.

---

## 4. Consensus: Paxos, Raft, and replicated state machines

Consensus lets a set of nodes agree on a sequence of values despite failures. Once you have a replicated log, a state machine is easy: apply entries in order.

### Raft in one page

Raft separates leader election, log replication, and safety:

- **Terms:** logical clock epochs with at most one leader. Servers are `Follower`, `Candidate`, or `Leader`. Each RPC carries term; a higher term causes a step-down.
- **Leader election:** followers time out after a randomized election timeout (150–300 ms typical), become candidates, increment term, vote for themselves, and send `RequestVote` (with last log index/term). A candidate with a majority of votes becomes leader. Election restriction: a voter only grants a vote if the candidate's log is at least as up-to-date (compare last term, then last index).
- **Log replication:** the leader appends client commands, sends `AppendEntries` with `prevLogIndex/prevLogTerm` and the new entries. Followers reject mismatches; the leader backs up to find the matching prefix and overwrites conflicting suffixes. Entries from previous terms are committed indirectly when a current-term entry is committed (Figure 8 subtlety).
- **Safety:** if an entry is committed in a term, every later leader contains it. Log matching property: same index+term ⇒ identical prefix.
- **Snapshots & membership:** logs are compacted via snapshots (`InstallSnapshot`). Membership changes use joint consensus or one-at-a-time additions to avoid split majorities.
- **Paxos intuition:** Phase 1 (prepare/promise) reserves a proposal number after a majority promises not to accept lower numbers; Phase 2 (accept/accepted) commits a value. Multi-Paxos elects a distinguished proposer to skip Phase 1 for subsequent slots. Raft is designed for understandability; both give the same safety guarantees.

**Linearizable reads** from a leader need more than reading local state: use ReadIndex (confirm leadership with a quorum heartbeat round), a lease (clock-dependent), or route reads through the log. Follower reads trade staleness for scalability.

**Fencing tokens:** when a leader's lease expires or a stalled leader resumes, it may still try to write. Downstream storage must reject requests carrying a lower epoch/token than the last seen (e.g. lock service returns monotonically increasing fencing tokens; storage checks them). Without fencing, "lease expired" does not prevent stale writes.

**Determinism:** the state machine must be deterministic across replicas. Randomness, wall-clock time, iteration order of hash maps, and floating-point nondeterminism all need to be controlled (e.g. values in the log, seeded RNG, sorted iteration). This is the same reason databases use logical clocks in the log.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Term(u64);

#[derive(Clone, Debug)]
struct LogEntry { term: Term, command: Vec<u8> }

#[derive(Clone, Debug)]
struct RaftState {
    current_term: Term,
    voted_for: Option<u64>,
    log: Vec<LogEntry>,
    commit_index: u64,
    last_applied: u64,
    role: Role,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role { Follower, Candidate, Leader }

impl RaftState {
    /// A candidate's log is at least as up-to-date as a voter's if its last term is
    /// higher, or the terms are equal and its last index is >= the voter's.
    fn log_up_to_date(&self, last_term: Term, last_index: u64) -> bool {
        match self.log.last() {
            None => true,
            Some(e) => {
                let my_last = self.log.len() as u64 - 1;
                e.term > last_term || (e.term == last_term && my_last >= last_index)
            }
        }
    }
}
```

---

## 5. Time, clocks, and ordering

Physical clocks are unreliable: quartz drifts (10–100 ppm), NTP adjustments can step backwards, VMs pause, and leap seconds confuse systems. Yet distributed algorithms need ordering.

- **Lamport clocks:** scalar counter; on send increment, on receive `max(local, msg)+1`. Provides a total order consistent with causality, but cannot detect concurrency.
- **Vector clocks:** per-node counters; `V1 ≤ V2` iff all components ≤. Concurrent if neither dominates. Accurate causality detection, O(n) metadata.
- **Hybrid Logical Clocks (HLC):** track physical time plus a logical component bounded close to wall time (`l = max(pt, l)`, `c++` on ties); used in CockroachDB, MongoDB, and many CRDTs. Gives causality and approximately timestamps in a compact scalar.
- **TrueTime (Spanner):** GPS/atomic clocks return an uncertainty interval `[earliest, latest]`; transactions wait out uncertainty to guarantee external consistency. Requires special hardware.
- **Clock skew hazards:** leases expire early/late; `last-write-wins` silently drops concurrent writes; TTL caches serve stale data. Avoid relying on wall-clock comparisons across machines for correctness — use fencing tokens, versions, and quorum checks instead.
- **Monotonic clocks:** measure durations (`Instant` in Rust), never use wall time (`SystemTime`) for elapsed time; wall time can jump due to NTP.
- **Versioning:** per-key version numbers, term+index pairs, and client-side session tokens are safer than timestamps for ordering updates.

---

## 6. Distributed transactions and exactly-once effects

- **Two-phase commit (2PC):** coordinator asks participants to prepare (lock + write log), then commits or aborts. Blocks if the coordinator crashes after prepare unless participants can recover or a consensus-based coordinator is used. Used inside single-database distributed transactions, XA, and Spanner.
- **Three-phase commit (3PC):** reduces blocking under synchronous assumptions but is rarely used due to network partitions.
- **Sagas:** a sequence of local transactions with compensating actions. Eventual consistency, no distributed locks; compensations must be idempotent and handle partial failures.
- **Outbox pattern:** in the same database transaction that changes state, insert the outgoing event into an `outbox` table; a relay publishes it to the broker and marks it sent. Solves the dual-write problem. The consumer applies effects with an inbox/dedup table for **effectively-once** processing.
- **Distributed snapshots:** Chandy–Lamport records consistent global states by sending markers through channels; useful for checkpointing, not needed for day-to-day OLTP.
- **Consensus-based transactions:** Spanner/CockroachDB build multi-shard transactions on replicated Paxos/Raft groups with MVCC and timestamps; FoundationDB uses a transaction manager + commit proxies on top of a replicated log.
- **Idempotency keys:** client supplies a unique key; server stores response in the same transaction as the effect and returns the stored response on retry.
- **Consistent hashing + transactions?** Keep transactions local where possible: partition by key (shard), use single-partition transactions, and reserve cross-partition coordination for rare cases.

---

## 7. Convergence without coordination: CRDTs and gossip

When concurrent writes are allowed, replicas must merge deterministically.

- **CRDTs (conflict-free replicated data types):** data types whose merge is commutative, associative, and idempotent, so replicas converge regardless of message order/duplication.
  - *State-based (CvRDT):* send full state, merge with join (e.g. G-Counter, grow-only set, LWW register).
  - *Operation-based (CmRDT):* broadcast operations that commute (e.g. OR-Set, PN-Counter). Need causal delivery or exactly-once.
  - *Text/sequences:* RGA, Yjs/YATA, Automerge (used by collaborative editors).
- **Non-CRDT LWW:** `(timestamp, node_id)` tiebreak is simple but loses concurrent updates silently. Use when semantics allow; document the loss.
- **Gossip / anti-entropy:** nodes periodically exchange digests and reconcile (Merkle trees in Cassandra/Riak, gossip membership in SWIM). Spreads updates in O(log n) rounds, tolerates loss, no central coordinator.
- **Read repair & hinted handoff:** leaderless stores repair replicas lazily on read; hinted handoff stores writes for down nodes and replays them.
- **History and provenance:** CRDT metadata grows with concurrent operations; compaction, causal stability, and delta-state CRDTs mitigate it.

---

## 8. Sharding, routing, and hotspots

- **Sharding** partitions data for horizontal scale; each shard has its own replication group/consensus. Routing maps key → shard via hash or range.
- **Hash partitioning:** uniform spread, poor range scans. **Range partitioning:** good scans/locality, risk of hotspots on monotonic keys (use key prefixing/salting or consistent hashing).
- **Consistent hashing:** hash ring where each node owns ranges; adding/removing a node moves only ~1/N of keys. Virtual nodes (vnodes) smooth load; used by Dynamo, Cassandra, ScyllaDB.
- **Rendezvous (HRW) hashing:** assign key to `argmax_node hash(key, node)`; stateless, deterministic, minimal disruption on membership change — good for caches and CDNs.
- **Rebalancing:** split/merge ranges, transfer snapshots + tail logs, then atomically switch routing metadata (itself stored in a consensus group).
- **Hot keys & tail latency:** celebrity keys, fan-out requests, and GC pauses create tail latency; techniques include request coalescing, hedged requests, per-key rate limits, and isolating large values (blob store).
- **Microservices vs monolith:** distribute for organizational and scaling boundaries, not by default. Network calls add latency, failure modes, and observability burden; start modular, split when needed.

---

## 9. Observability and testing distributed systems

You cannot debug what you cannot see, and you cannot trust what you have not fault-injected.

- **Metrics:** request rate/errors/duration (RED), resource saturation (USE), queue depth, replication lag, commit latency, leader changes, terms. Export Prometheus/OpenTelemetry metrics.
- **Distributed tracing:** propagate context (W3C Trace Context / traceparent) across RPCs; spans show critical path and retries. `tracing` + `tracing-opentelemetry` in Rust.
- **Structured logs:** correlated IDs, no secrets, rotation; log at boundaries and on state transitions, not every line.
- **SLOs and error budgets:** define SLIs (availability, p99 latency, freshness) and alert on burn rate rather than raw resources.
- **Testing methods:**
  - *Unit/property tests* for state machines.
  - *Deterministic simulation testing:* drive the whole system on a simulated clock/network/disk with seeded faults (FoundationDB, TigerBeetle, Antithesis, turmoil for Tokio). Reproduce any failure by replaying the seed.
  - *Fault injection:* partition, drop, slow, kill leaders, pause processes, corrupt disks; verify liveness and safety invariants.
  - *History checking:* log client operations and verify linearizability (Jepsen, Porcupine, Knossos) for databases and consensus implementations.
  - *Chaos in staging/production:* controlled experiments with blast-radius limits and automatic rollback.
- **Debugging incidents:** distinguish correlated slowdowns (GC/disk), cascading retries (timeout budgets), metastable failures (queues stay full), and deployment triggers. Postmortems with timelines and action items.

---

## 10. Frontier and Rust ecosystem

- **Modern systems:** Spanner/CockroachDB (external consistency via TrueTime/HLC + MVCC + Raft/Paxos), FoundationDB (decoupled transaction/consensus), Aurora (shared storage log), TigerBeetle (deterministic simulation, Zig), etcd (Raft + MVCC), TiKV (Rust, Raft + RocksDB), NATS JetStream, Kafka KRaft.
- **Byzantine fault tolerance:** PBFT, HotStuff, Tendermint, BFT-SMaRt; needs f < n/3 and signatures. Used in permissioned blockchains and critical infrastructure. Proof-of-work/stake consensus trades finality and energy for open participation.
- **Serverless state & durable execution:** Workflow engines (Temporal, Restate, Durable Functions) model workflows as event histories with deterministic replay, effectively a distributed state machine.
- **Actor model & local-first:** Erlang/OTP supervision trees, Akka, Actix/Ractor in Rust; local-first apps use CRDTs + sync engines (Automerge, ElectricSQL) to keep working offline.
- **Formal methods:** TLA+ specs (Paxos/Raft/transactions) catch design bugs before code; PlusCal, Alloy, and light-weight refinement proofs are used at AWS and Microsoft. Stateright (Rust) model-checks distributed protocols.
- **Rust crates to study:** `raft-rs`, `openraft`, `tikv`, `redb`, `slatedb`, `crdts`, `automerge`, `tonic`, `quinn`, `iroh` (QUIC + NAT traversal), `turmoil` (deterministic async network simulation), `shuttle` (concurrency model checking), `stateright`.

---

## 11. Build-your-own project ladder

1. **Idempotent RPC service:** define a request ID + dedup table, retry with backoff, verify duplicate requests return the same response.
2. **Replicated key-value store (leader-follower):** leader appends writes to a log and streams to followers; reconnect catch-up; test with killed followers.
3. **Quorum store:** N replicas, W/R configurable, version vectors, read repair; verify linearizability with a small history checker.
4. **Raft core:** election, log replication, commit, snapshots (start from the Raft paper's Figure 2; test with deterministic simulation of message loss/delay/reordering).
5. **Linearizable reads:** implement ReadIndex and leases; test stale-leader scenarios.
6. **Sharded KV:** range shards on top of your Raft groups; rebalance a shard and verify correctness during moves.
7. **CRDT collaborative text or counter:** OR-Set and PN-Counter with op-based sync; add a small editor or CLI to merge concurrent changes.
8. **Transactional outbox + saga:** an order workflow across two services with compensations and idempotency keys.
9. **Fault-injection test harness:** deterministic network simulator, failpoints, and a linearizability/safety checker in CI.

---

## 12. Common pitfalls and glossary

- **Assuming the network is reliable or fast:** every remote call can hang forever; set deadlines and propagate cancellation.
- **Retrying non-idempotent operations:** double charges, duplicate rows; use idempotency keys or dedup.
- **Trusting wall clocks for correctness:** use Lamport/HLC/version tokens and fencing.
- **Unbounded queues and retries:** overload amplification and metastable failure; bound everything and shed load.
- **Split-brain leaders:** require quorum/fencing; never let two leaders write to the same storage without checks.
- **Non-deterministic state machines:** hash-map iteration order, randomness, local clocks — log inputs or make them deterministic.
- **Ignoring partial failure in tests:** a system is only as good as the failures you have tested.

Glossary: **CAP** (Consistency/Availability/Partition tolerance), **CRC/CRDT** (conflict-free replicated data type), **HLC** (hybrid logical clock), **Idempotency** (repeat-safe operation), **Linearizability** (strong single-object consistency), **PACELC**, **Quorum** (W+R>N), **Raft** (understandable consensus), **Saga** (compensating transaction sequence), **Split-brain** (two leaders), **Vector clock** (causality metadata), **Fencing token** (monotonic epoch guarding storage).

Further reading: *Designing Data-Intensive Applications* (Kleppmann), *Distributed Systems* (van Steen & Tanenbaum, free), MIT 6.5840/6.824 labs, the Raft paper and visualization, *Paxos Made Simple*, *Time, Clocks, and the Ordering of Events* (Lamport), Jepsen analyses, and the TigerBeetle/FoundationDB deterministic-simulation talks. Direct links are in the curated [Reference Library](../../RUST_REFERENCES.md).
