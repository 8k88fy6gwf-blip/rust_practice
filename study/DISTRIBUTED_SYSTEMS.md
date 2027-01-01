# Distributed Systems — Active Recall Q&A Bank

Failure models, consistency, replication, consensus (Raft/Paxos), clocks, transactions, CRDTs, sharding, and testing. Use with primer 25.

<details><summary>What are the standard failure models in distributed systems, and why does partial failure matter?</summary>
Crash-stop nodes halt permanently; crash-recovery nodes restart with durable state; omission faults drop messages; Byzantine nodes behave arbitrarily or maliciously (consensus requires f < n/3). Partial failure means some components fail while others keep running, and a client cannot tell a crashed node from a delayed one or a network partition without timeouts. Networks also reorder, duplicate, and delay messages, so all protocols must be designed for ambiguity and retries.
</details>

<details><summary>What does the FLP impossibility result say, and how do practical consensus protocols get around it?</summary>
FLP states that in a fully asynchronous network with even one crash failure, no deterministic consensus algorithm can guarantee both safety and termination. Real protocols escape by assuming partial synchrony (timeouts eventually hold in good periods), using randomized election timeouts or leader election to avoid repeated split votes, and choosing safety over liveness during partitions. Leases and clocks are used carefully with fencing tokens because they are not perfectly reliable.
</details>

<details><summary>Explain at-most-once, at-least-once, and effectively-once RPC semantics.</summary>
At-most-once never retries: it may lose a call but never executes it twice. At-least-once retries until acknowledged: it may execute a request multiple times unless the operation is idempotent. Exactly-once over an unreliable network is not a transport property; effectively-once processing is implemented with idempotency keys and a server-side dedup table storing results (often in the same transaction as the effect) so retries return the previous result without repeating side effects.
</details>

<details><summary>Why do retries need exponential backoff with jitter, plus timeouts and circuit breakers?</summary>
Timeouts bound how long a client waits and detect slow/hung dependencies. Retries handle transient errors, but immediate or synchronized retries cause retry storms and queue amplification that can keep an overloaded service down; exponential backoff with jitter spreads retries out, and caps prevent infinite loops. Circuit breakers stop sending traffic to failing dependencies to give them recovery time, while load shedding and bounded queues protect latency during overload.
</details>

<details><summary>Define linearizability and why it is composable.</summary>
Linearizability requires every operation to appear to take effect atomically at some instant between its invocation and response, respecting real-time ordering: if a write completes before a read begins, the read must observe it. It is a local (composable) property, so a system built from linearizable objects is linearizable. Checking it requires recording operation histories and running a linearizability checker (Knossos/Porcupine); strong consistency makes application reasoning simple but costs coordination latency.
</details>

<details><summary>Contrast sequential, causal, and eventual consistency, and name the session guarantees.</summary>
Sequential consistency requires a total order of operations consistent with each process's program order, but not necessarily real time. Causal consistency preserves the order of causally related operations (read-from, program order, transitive) while concurrent writes may be ordered differently; vector clocks capture causality. Eventual consistency only guarantees convergence once updates stop, requiring conflict resolution. Session guarantees bridge client needs: read-your-writes, monotonic reads, monotonic writes, and writes-follow-reads.
</details>

<details><summary>State CAP and PACELC, and what they actually tell you.</summary>
CAP: during a network partition a replicated system must sacrifice either consistency or availability (partition tolerance is mandatory in distributed systems). PACELC extends it: if there is a Partition, choose Availability or Consistency; Else (normal operation), choose Latency or Consistency. They are design trade-off frameworks, not laws proving one system is "CA"; real systems tune consistency per operation (e.g. linearizable writes with eventually consistent reads) and explain where they land.
</details>

<details><summary>How does leader–follower replication work, and what are the trade-offs of synchronous versus asynchronous replication?</summary>
All writes go to a leader, which orders them into a log and streams them to followers; reads can go to followers if staleness is acceptable. Synchronous replication waits for follower acknowledgements before committing, so a write survives leader failure at the cost of latency and availability if a follower is down. Asynchronous replication acknowledges at the leader (fast, available) but a failover may lose recent writes. Semi-synchronous waits for at least one replica; failover needs consensus or fencing to avoid split-brain.
</details>

<details><summary>Explain quorum reads and writes (W + R > N) and what breaks the guarantee.</summary>
With N replicas, a write is acknowledged after W replicas store it and a read queries R replicas; if W + R > N the read set intersects the write set, so at least one replica has the latest version. Replicas carry version numbers so the reader returns the newest value and performs read repair. The strict guarantee weakens under sloppy quorums, hinted handoff, incomplete reconfiguration, concurrent writes requiring conflict resolution, and failures where writes went to fewer than W nodes or read-repair races occur.
</details>

<details><summary>What is a replicated log, and how do a commit index and state machine use it?</summary>
The leader appends each mutation as an ordered log entry (index + term + command) and replicates it to followers. Once an entry is stored on a majority, the leader advances the commit index; entries are then applied in order to a deterministic state machine on every replica, producing identical state. Applying deterministically requires identical inputs: values like timestamps/randomness must be in the log, and map iteration order or floating-point behavior must be controlled.
</details>

<details><summary>Describe Raft's roles, terms, and leader election.</summary>
Servers are Follower, Candidate, or Leader; time is divided into monotonically increasing terms with at most one leader per term. If a follower receives no heartbeat before a randomized election timeout, it increments the term, votes for itself, and sends RequestVote with its last log term/index; it wins with a majority. A voter grants its vote only if it hasn't voted in the term and the candidate's log is at least as up-to-date (higher last term, or same term and index ≥). Any RPC with a higher term makes the receiver step down to follower.
</details>

<details><summary>How does Raft replicate logs and maintain safety across leader changes?</summary>
The leader sends AppendEntries with the previous entry's index/term and new entries; followers reject mismatches, so the leader backs up until it finds the matching prefix, then overwrites conflicting suffixes. An entry is committed once stored on a majority and the leader has committed an entry from its current term (the Figure 8 rule prevents committing old-term entries directly). The election restriction ensures a new leader has all committed entries, and the log matching property ensures identical (index, term) prefixes imply identical prefixes.
</details>

<details><summary>How do snapshots and membership changes work in Raft?</summary>
Snapshots compact the log up to an applied index, storing the state machine image + last included index/term; a leader can send InstallSnapshot to a lagging follower, and log truncation must preserve the snapshot boundary so consistency checks still work. Membership changes cannot be done naively (two disjoint majorities could elect two leaders), so Raft uses joint consensus (C_old,new requiring majorities of both) or one-server-at-a-time additions/removals with safety constraints.
</details>

<details><summary>Summarize Paxos (prepare/promise, accept/accepted) and how Multi-Paxos improves it.</summary>
In Phase 1 a proposer sends a prepare with a unique proposal number n; a majority promises not to accept proposals < n and returns any previously accepted value with the highest number. In Phase 2 the proposer sends accept(n, v) where v is the returned highest-numbered value or its own if none; once a majority accepts, v is chosen. Multi-Paxos elects a distinguished proposer (leader) to skip Phase 1 for subsequent slots, replicating a log; Raft is an understandable redesign of the same ideas with strong leader + consecutive log.
</details>

<details><summary>How do you serve linearizable reads, and why do leases need fencing tokens?</summary>
A leader cannot just read local state because it may have been deposed; it can do a ReadIndex round (confirm leadership with a quorum heartbeat) and wait until its applied index reaches the read index, or rely on a time-bounded lease (clock-dependent, risky under skew/pauses). A stalled old leader may still send writes after its lease expires, so downstream storage must check monotonically increasing fencing tokens (issued with each leadership term) and reject any token lower than the highest seen.
</details>

<details><summary>Compare Lamport clocks, vector clocks, hybrid logical clocks, and TrueTime.</summary>
Lamport clocks are scalar counters (increment on send/event, max+1 on receive) giving a total order consistent with causality but not detecting concurrency. Vector clocks keep one counter per node; V1 ≤ V2 component-wise iff causal, neither dominates if concurrent, at O(n) metadata. Hybrid logical clocks combine physical time with a logical counter bounded near wall time, giving causality plus timestamp-like values in one scalar (CockroachDB, MongoDB). TrueTime uses GPS/atomic clocks to bound clock uncertainty and waits out the interval for external consistency (Spanner).
</details>

<details><summary>Compare two-phase commit with sagas, and explain the outbox pattern and idempotency keys.</summary>
2PC atomically commits across participants via prepare then commit/abort, but blocks if the coordinator crashes after prepare. Sagas replace distributed locks with a sequence of local transactions plus compensating actions, giving eventual consistency; compensations must be idempotent and handle partial failures. The outbox pattern writes the state change and an outgoing event row in one local transaction, and a relay publishes it, avoiding inconsistent dual writes. Consumers deduplicate using an inbox or idempotency key stored with the effect, giving effectively-once processing.
</details>

<details><summary>What are CRDTs, how do state- and op-based variants differ, and why is last-write-wins risky?</summary>
CRDTs are data types whose merge is commutative, associative, and idempotent so replicas converge regardless of message order or duplication. State-based (CvRDT) types ship full state and join it (G-Counter, OR-Set); operation-based (CmRDT) broadcast commuting operations with causal delivery (PN-Counter, RGA). LWW registers resolve conflicts using timestamps or node-ID tie-breaks, which silently drop concurrent updates; fine when overwrite semantics are acceptable, dangerous for counters/text. Gossip and Merkle trees perform anti-entropy repair in background.
</details>

<details><summary>Compare consistent hashing with rendezvous (HRW) hashing and describe sharding trade-offs.</summary>
Consistent hashing places nodes and keys on a hash ring (with virtual nodes for balance); adding/removing a node moves only about 1/N of keys, but routing needs ring metadata/gossip. Rendezvous hashing assigns each key to the node maximizing hash(key, node): stateless, deterministic, and minimal movement on membership change, at the cost of computing O(N) hashes per lookup. Sharding trades range scans vs uniformity: hash sharding spreads load but breaks range scans; range sharding localizes scans but risks hotspots on monotonic keys and needs splitting/rebalancing of ranges.
</details>

<details><summary>How do you test and observe distributed systems? Mention deterministic simulation, fault injection, Jepsen, and TLA+.</summary>
Metrics (RED/USE) and distributed tracing (W3C traceparent) expose latency, retries, replication lag, and leader changes; structured logs carry correlation IDs. Tests should include deterministic simulation (seeded clocks/network/disk + fault injection, e.g. turmoil/madsim, FoundationDB, TigerBeetle), chaos experiments with bounded blast radius, and history checking with linearizability checkers (Jepsen, Porcupine). Model checking with TLA+/PlusCal or Stateright finds protocol bugs before implementation; postmortems and regression tests close the loop.
</details>
