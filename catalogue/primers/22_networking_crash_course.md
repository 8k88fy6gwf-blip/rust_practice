# Primer 22: Networking Crash Course — From Bits to QUIC and BBR

> One guided route from "what is a packet?" to the research frontier: wire encodings, checksums, IPv4/UDP/TCP, longest-prefix routing, ARQ reliability, Reno/RTO congestion control, HTTP/2 HPACK, DNS compression, QUIC packet numbers, BBR, and rendezvous hashing — with a 9-stage Rust lab ladder you can run offline.

---

## 0. How to use this crash course

Read one section, then open the matching lab module in [`labs/networking-crash/`](../../labs/networking-crash/src/lib.rs), read the doc comment and tests, and run it:

```bash
# Full ladder (36 tests, std only, offline)
cargo test --offline --manifest-path labs/networking-crash/Cargo.toml

# One stage
cargo test --offline --manifest-path labs/networking-crash/Cargo.toml routing
```

| Stage | Concept | Module | You can explain… |
| :---: | :--- | :--- | :--- |
| 1 | Wire encodings | [`encoding.rs`](../../labs/networking-crash/src/encoding.rs) | IPv4/CIDR, hex, LEB128 varints |
| 2 | Error detection | [`checksum.rs`](../../labs/networking-crash/src/checksum.rs) | Internet checksum, CRC-32/CRC-32C |
| 3 | Packet headers | [`packet.rs`](../../labs/networking-crash/src/packet.rs) | IPv4, UDP/TCP checksums, pseudo-header |
| 4 | Routing | [`routing.rs`](../../labs/networking-crash/src/routing.rs) | longest-prefix trie, Dijkstra |
| 5 | Reliability | [`reliability.rs`](../../labs/networking-crash/src/reliability.rs) | Go-Back-N, selective repeat, sliding window |
| 6 | Congestion control | [`congestion.rs`](../../labs/networking-crash/src/congestion.rs) | Reno, fast recovery, SRTT/RTTVAR/RTO |
| 7 | Application protocol | [`http.rs`](../../labs/networking-crash/src/http.rs) | HTTP/1.1, chunked transfer, HPACK |
| 8 | Naming | [`dns.rs`](../../labs/networking-crash/src/dns.rs) | wire-format labels, compression pointers |
| 9 | Frontier | [`frontier.rs`](../../labs/networking-crash/src/frontier.rs) | QUIC packet numbers, BBR, rendezvous hashing |

Companion reading in this repo: [Primer 06 — Systems, Memory & Concurrency](06_systems_memory_and_concurrency.md), [Primer 07 — Crypto, Compression & Frontier](07_crypto_compression_and_frontier.md), and [Primer 16 — Low-Level Rust Systems](16_low_level_rust_systems.md) for memory layout and atomics.

---

## 1. The layered model in one page

Networking is organized as **layers**, each hiding the one below and serving the one above:

| Layer | Scope | Address | Unit | Protocols |
| :--- | :--- | :--- | :--- | :--- |
| 5 Application | end-to-end semantics | hostname/URL | message | HTTP, DNS, SMTP, WebSocket, QUIC streams |
| 4 Transport | process-to-process | IP + port | segment/datagram | TCP, UDP, QUIC |
| 3 Network | host-to-host across networks | IP address | packet | IPv4, IPv6, ICMP, routing protocols |
| 2 Link | one hop | MAC/interface | frame | Ethernet, Wi-Fi, PPP |
| 1 Physical | bits on medium | none | bit | copper, fiber, radio |

Key consequences of layering:

- **Encapsulation:** each layer prepends its header (and sometimes appends a trailer). An Ethernet frame carries an IP packet, which carries a TCP segment, which carries HTTP bytes.
- **End-to-end principle:** keep the network simple; put reliability and ordering at the endpoints (TCP/QUIC), not in every router. The Internet's thin waist is IP.
- **Hourglass:** many apps over many link technologies, all through IP. IPv6 and QUIC evolve the waist without breaking the model.
- **The layers are not religious:** QUIC merges transport + parts of TLS + streams into one userspace protocol over UDP; MPLS/switching blur layer 2/3.

### Performance vocabulary

- **Bandwidth (throughput):** bits per second a link can carry.
- **Latency / RTT:** time for a packet to reach a destination and return; **propagation delay** = distance / speed in medium, **transmission delay** = packet bits / link bandwidth, **queueing delay** varies with load.
- **Bandwidth-delay product (BDP):** `bandwidth × RTT` = maximum data "in flight" to keep the pipe full (e.g., 1 Gbps × 100 ms = 12.5 MB).
- **Jitter:** variation in delay; hurts real-time audio/video.
- **Loss:** dropped packets due to congestion, bit errors, or buffer overflow.
- **MTU vs MSS:** maximum frame payload vs maximum TCP segment payload; IPv4 minimum reassembly MTU is 1500 bytes on Ethernet, so TCP MSS is often 1460 (1500 − 20 IPv4 − 20 TCP). Path MTU discovery finds the smallest MTU along a path; fragmentation is avoided where possible.

---

## 2. Wire encodings (Stage 1)

All protocols are ultimately byte layouts. **Network byte order is big-endian**: the most significant byte goes first on the wire, independent of CPU endianness. Rust's `to_be_bytes()` / `from_be_bytes()` encode this explicitly.

### 2.1 IPv4 addresses and CIDR

An IPv4 address is 32 bits, written as four decimal octets separated by dots: `192.168.1.42`. Parsers must reject leading zeros (ambiguous octal), values > 255, and wrong segment counts — [`encoding.rs`](../../labs/networking-crash/src/encoding.rs) tests exactly those cases.

**CIDR (Classless Inter-Domain Routing)** writes `network/prefix_len`. The prefix length `L` masks the top `L` bits; for `L > 0` the mask is `u32::MAX << (32 - L)`. Matching is `(ip & mask) == (network & mask)`. Examples:

```text
10.0.0.0/8        matches 10.1.2.3
10.1.0.0/16       more specific than /8
10.1.2.3/32       host route
0.0.0.0/0         default route (matches every address)
```

Address classes (A/B/C) are retired; CIDR allows arbitrary prefix lengths and route aggregation (e.g., 192.168.0.0/16 covers 65,536 addresses with one route).

### 2.2 Hex and varints

- **Hex:** two ASCII digits per byte; useful for packet dumps, keys, hashes, and MAC addresses. Decoding must be strict (even length, valid nibbles).
- **Unsigned LEB128:** little-endian base-128 varint. Each byte holds 7 payload bits and a high continuation bit (`0x80`); 0 takes 1 byte, 128 takes 2 (`0x80 0x01`), 300 takes 2 (`0xAC 0x02`), and `u64::MAX` takes 10. Used by protobuf, WebAssembly, DWARF, and (with a 2-bit prefix in the first byte) QUIC variable-length integers. A decoder must reject truncation and overflow (a 10th byte with more than 1 payload bit) — exactly what `decode_varint` checks.

---

## 3. Error detection (Stage 2)

Links can flip bits. Error detection adds redundancy so receivers can discard corrupted frames before they reach applications (and trigger retransmission or drop).

### 3.1 Internet checksum (RFC 1071)

Used by IPv4 headers, TCP, UDP, and ICMP. Interpret the data as big-endian 16-bit words, sum them in one's-complement arithmetic, fold carries, and take the bitwise complement:

```text
sum = Σ words (with carry folding)
checksum = ~sum
```

Properties: cheap in software/hardware; detects all single-bit errors and most multi-bit errors; **not cryptographic** and misses some structured errors (e.g., carrying a bit from one 16-bit word to another in a compensating way). When verifying a header that contains its own checksum, the sum over the whole header (including the checksum) is `0xFFFF` (i.e., computing the checksum again yields 0). In a real protocol the checksum field sits on an even offset, so the buffer being verified has even length; odd-length data is padded with a trailing zero when computing. `internet_checksum(&[])` returns `0xFFFF`.

### 3.2 CRC-32 and CRC-32C

Cyclic redundancy checks treat the message as a polynomial over GF(2) and compute the remainder after division by a generator polynomial. Bitwise implementation:

```text
crc = 0xFFFFFFFF
for byte in data:
    crc ^= byte
    repeat 8 times:
        crc = (crc >> 1) ^ poly if crc & 1 else crc >> 1
return ~crc
```

The reflected polynomial is `0xEDB88320` for CRC-32 (zlib, Ethernet, PNG, gzip) and `0x82F63B78` for CRC-32C (Castagnoli: iSCSI, ext4, Btrfs). Standard check value: `crc32("123456789") = 0xCBF43926`; `crc32c("123456789") = 0xE3069283`. CRCs detect all single-bit, double-bit, odd-bit, and burst errors up to the polynomial degree (32 bits); they are still not cryptographic. A production implementation uses a 256-entry table (or slicing-by-8) for speed.

### 3.3 Checksums vs hashes vs MACs

| Tool | Detects | Adversary-resistant? | Example |
| :--- | :--- | :--- | :--- |
| Internet checksum | accidental bit errors (cheap) | no | IPv4, TCP, UDP |
| CRC-32 / CRC-32C | accidental burst errors | no | Ethernet FCS, ext4 |
| Cryptographic hash (SHA-256, BLAKE3) | any change | yes (collision/2nd-preimage) | deduplication, content addressing |
| MAC (HMAC, Poly1305) | tampering by an attacker without key | yes (authenticity) | TLS record integrity, QUIC |

Error detection is for **accidents**; authentication is for **adversaries**. TCP's checksum is a sanity check, not a security boundary — TLS is the security boundary.

---

## 4. Packet headers: IPv4, UDP, TCP (Stage 3)

### 4.1 IPv4 header (20 bytes without options)

```text
 0                   1                   2                   3
 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1 2 3 4 5 6 7 8 9 0 1
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|Version|  IHL  |Type of Service|          Total Length         |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|         Identification        |Flags|      Fragment Offset    |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|  Time to Live |    Protocol   |         Header Checksum       |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                       Source Address                          |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
|                    Destination Address                        |
+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+-+
```

- **Version** 4; **IHL** header length in 32-bit words (minimum 5 = 20 bytes; options extend it).
- **Total Length** includes header + payload (max 65535); payload length = total − IHL·4.
- **Identification, flags, fragment offset:** fragmentation support. DF (Don't Fragment) bit enables path MTU discovery; MF (More Fragments) marks non-final fragments. Modern stacks strongly prefer not to fragment.
- **TTL** decremented by each router; dropped at 0 (prevents loops; `traceroute` abuses TTL expiry). **Protocol** identifies the payload (1 ICMP, 6 TCP, 17 UDP, 41 IPv6).
- **Header checksum** covers only the header, recomputed at every hop because TTL changes (incremental update possible).
- **Source/Destination** 32-bit addresses.

[`packet.rs`](../../labs/networking-crash/src/packet.rs) builds and parses this layout and rejects bad versions, short buffers, truncated `total_len`, and checksum failures.

### 4.2 UDP: best-effort datagrams

UDP adds only source port, destination port, length, and checksum (8 bytes) on top of IP. It is connectionless, preserves message boundaries, has no reliability/ordering/congestion control of its own. Uses: DNS, DHCP, NTP, QUIC (which implements its own reliability/congestion in userspace), real-time media (loss is preferable to delay), and hole punching.

The UDP checksum covers a **pseudo-header** (source IP, destination IP, zero, protocol=17, UDP length) plus the UDP header and payload, with the checksum field zeroed during computation. Including the IP addresses catches misdelivered packets. For IPv4, a computed checksum of zero is transmitted as `0xFFFF`, because `0x0000` means "no checksum computed" (optional in IPv4, mandatory in IPv6). The lab tests that tampering with either payload or source address invalidates parsing.

### 4.3 TCP: reliable byte stream

TCP is a connection-oriented, reliable, in-order **byte stream** between a pair of endpoints (4-tuple: src IP, src port, dst IP, dst port). Header (20 bytes + options):

- **Source/destination ports.**
- **Sequence number:** byte offset of the first payload byte in this segment (initial sequence number is chosen randomly at handshake).
- **Acknowledgement number:** next byte the sender expects to receive (cumulative ACK; valid when ACK flag set).
- **Data offset** (4 bits, in 32-bit words), **reserved/flags** (CWR, ECE, URG, ACK, PSH, RST, SYN, FIN), **window** (receive window for flow control).
- **Checksum** over pseudo-header (protocol=6) + TCP header + payload; **urgent pointer** and options (MSS, window scale, SACK permitted, timestamps).

**Three-way handshake:** client sends SYN with ISN `x`; server replies SYN+ACK with its ISN `y` and `ack = x+1`; client sends ACK `ack = y+1`. This synchronizes sequence numbers and negotiates options, costing one RTT before data. **Four-way teardown:** FIN/ACK each direction, each half-closed independently; TIME_WAIT (2×MSL) lets old segments expire. A **RST** aborts immediately (e.g., connection refused on a closed port).

**Byte-stream semantics:** TCP does not preserve message boundaries; application protocols must frame (length prefixes, delimiters, or chunked encoding). Sequence numbers let receivers reassemble out-of-order segments and drop duplicates. ACKs can be **piggybacked** on data or delayed up to ~40–200 ms. **SACK** tells the sender exactly which out-of-order blocks arrived so it can retransmit only holes.

**Flow control vs congestion control:** flow control (receive window, scaled via window scale option) prevents overwhelming the receiver's buffer; congestion control (cwnd) prevents overwhelming the network. Sender in-flight bytes ≤ min(rwnd, cwnd).

---

## 5. Routing: control plane and forwarding plane (Stage 4)

**Forwarding** is the fast data-plane operation on each packet: look up the destination in the routing table and pick the **longest matching prefix**. A default route (`0.0.0.0/0`) is the fallback; if no route matches, the packet is dropped with ICMP unreachable.

A **binary trie** (or compressed radix/Patricia trie) does longest-prefix match in `O(W)` for address width `W = 32` (IPv6: 128) by walking one bit per level and remembering the last terminal node seen. Insert `network/prefix` by creating nodes for the first `prefix` bits and storing the next hop at the terminal. [`routing.rs`](../../labs/networking-crash/src/routing.rs) implements this and verifies more-specific routes override less-specific ones.

**Routing protocols** compute the table:

- **Distance-vector** (RIP, old BGP-like): neighbors exchange full routing tables; Bellman-Ford; simple, slow convergence, count-to-infinity problem unless split horizon/poison reverse are added.
- **Link-state** (OSPF, IS-IS): each router floods link-state advertisements describing its links; every router builds the same topology graph and runs **Dijkstra** to compute shortest paths. Fast convergence, scales via areas/hierarchy.
- **Path-vector** (BGP): inter-domain routing between autonomous systems; AS-path prevents loops and encodes policy. BGP is policy-driven, not shortest-path; it is the Internet's gluing protocol and a frequent source of outages via route leaks/hijacks (RPKI helps).
- **Dijkstra's algorithm:** maintain `dist[src] = 0`, a min-heap of `(distance, node)`, pop the smallest, relax outgoing edges `dist[v] = min(dist[v], dist[u] + w)`. With non-negative weights it visits each edge once when settled, `O((V + E) log V)`. To reconstruct a path, record `prev[v] = u` on relaxation. ECMP (equal-cost multi-path) exposes multiple next hops for load spreading.

---

## 6. Reliable delivery and ARQ (Stage 5)

IP is best-effort. Reliability is built at endpoints with sequence numbers, timers, acknowledgements, and retransmission — **Automatic Repeat reQuest (ARQ)**.

### 6.1 Stop-and-wait

Send one frame, wait for ACK, retransmit on timeout. Simple, but throughput ≈ `window/RTT`; a single packet per RTT wastes bandwidth-delay product on long/fast links.

### 6.2 Sliding windows and Go-Back-N

Allow up to `W` unacknowledged frames in flight. In **Go-Back-N**:

- Receiver accepts only the next expected frame in order; out-of-order frames are discarded (no buffering).
- Sender uses a window `[base, base + W)`; on timeout it retransmits **all** frames from `base` onward.
- Cumulative ACK `k` acknowledges everything before `k`.
- Lost frame causes the entire window after it to be retransmitted — simple receiver, wasteful sender on lossy links.

The lab's `simulate_go_back_n` simulates rounds: each round sends the window, the receiver advances across the contiguous prefix of delivered frames, and on loss the base stays and the whole window is retried. Tests show a clean channel sends each frame once; losing the first frame of a window retransmits all `W`, while losing the last frame retransmits only it (because earlier ones already advanced the base).

### 6.3 Selective Repeat

Receiver buffers out-of-order frames within its receive window and delivers contiguous runs when the hole fills; sender retransmits only the specific missing frames (typically using SACK or per-frame timers). Better throughput on lossy/high-BDP links at the cost of per-frame buffering and state. The lab's `SelectiveRepeatBuffer` demonstrates buffering seq 2 before 0/1, releasing `[1, 2]` when 1 arrives, ignoring duplicates, and rejecting out-of-window/out-of-range frames.

### 6.4 Real TCP mechanisms

- **Retransmission timeout (RTO):** adaptive (next section); exponential backoff on repeated timeouts; Karn's algorithm avoids sampling RTT from retransmitted segments (ambiguous ACK).
- **Fast retransmit:** three duplicate ACKs imply a segment was lost, not reordered; retransmit the missing segment immediately without waiting for timeout.
- **SACK:** receiver reports out-of-order blocks; sender retransmits holes selectively (like selective repeat).
- **Delayed ACKs:** trade latency for fewer pure ACKs; can interact badly with Nagle's algorithm (which coalesces small writes) causing latency spikes.
- **Keepalive / retransmission limits:** eventually reset hopeless connections instead of hanging forever.
- **Head-of-line blocking:** an in-order byte stream stalls applications while one segment is missing; QUIC streams solve this across streams (not within one).

ARQ guarantees delivery only if the channel eventually delivers; on a persistently lossy or partitioned link, retransmissions never terminate. Reliability is thus conditional on the network making progress.

---

## 7. Congestion control and RTT estimation (Stage 6)

Buffers absorb bursts. If senders inject more than the bottleneck link can drain, queues grow (bufferbloat), delay and jitter spike, then packets drop (tail drop or AQM like RED/CoDel). Congestion control adapts send rate to available capacity without explicit network feedback.

### 7.1 TCP Reno

Sender state: congestion window `cwnd` (in segments), slow-start threshold `ssthresh`.

- **Slow start:** initial `cwnd` ~1–10; for each new ACK, `cwnd += 1` (roughly doubling every RTT). Exponential growth from a small initial window is not "slow" in throughput — it's a probe. When `cwnd >= ssthresh`, switch to congestion avoidance.
- **Congestion avoidance:** additive increase, roughly `+1 MSS per RTT` (`cwnd += 1/cwnd` per ACK). Probes for extra bandwidth gently.
- **Fast retransmit / fast recovery (Reno):** on 3 duplicate ACKs, `ssthresh = max(cwnd/2, 2)`, `cwnd = ssthresh + 3` (inflate for the 3 packets that left the network), enter fast recovery; each additional dup ACK inflates `cwnd` by 1; the next new ACK deflates `cwnd = ssthresh` and enters congestion avoidance. This is **multiplicative decrease** + fast retransmit without a timeout.
- **Timeout:** `ssthresh = max(cwnd/2, 2)`, `cwnd = 1`, back to slow start.

This is AIMD (additive increase, multiplicative decrease): it converges to fairness among competing flows and oscillates around bottleneck capacity. The lab tests doubling, the transition at `ssthresh`, additive increase, 3-dup-ACK fast recovery inflation/deflation, and timeout reset.

Variants: **Reno → NewReno** (recover multiple losses per window) → **CUBIC** (Linux default; cubic function of time since last congestion event for scalability) → **BBR** (model-based; estimates bottleneck bandwidth and min RTT rather than treating loss as the only signal). **ECN** marks packets instead of dropping them so senders can slow down earlier; **AQM** manages queues.

### 7.2 RTT estimation: Jacobson/Karels (RFC 6298)

RTO must exceed RTT with margin, adapting to variation:**

```text
first sample R:
    SRTT = R
    RTTVAR = R / 2

subsequent sample R:
    RTTVAR = (1 − 4) · RTTVAR + 4 · |SRTT − R|     # 3/4, 1/4
    SRTT   = (1 − 8) · SRTT + 8 · R                # 7/8, 1/8

RTO = SRTT + 4 · RTTVAR
clamp RTO to [1s, 60s] (RFC 6298 bounds; implementations vary)
on timeout: RTO = 2 · RTO (exponential backoff)
```

`RTTVAR` is a smoothed mean deviation; the `4 ×` weights make RTO tolerant of spikes. The lab checks the exact arithmetic: sample 100 → SRTT 100, RTTVAR 50, RTO 300; sample 120 → RTTVAR 42.5, SRTT 102.5, RTO 272.5; clamping and doubling on timeout.

---

## 8. HTTP, HTTP/2 and HPACK (Stage 7)

### 8.1 HTTP/1.1

An ASCII request/response protocol over TCP:

```text
POST /api/echo?x=1 HTTP/1.1\r\n
Host: example.com\r\n
Content-Type: text/plain\r\n
Content-Length: 5\r\n
\r\n
hello
```

- **Request line:** method (uppercase token), target, version. **Headers:** `Name: value` lines, case-insensitive names, optional whitespace around value; rejects whitespace inside header names.
- **Body framing:** `Content-Length` (exact byte count; mismatches are errors) or `Transfer-Encoding: chunked` (length not known in advance). Response status line is `HTTP/1.1 200 OK`.
- **Chunked transfer:** repeated `<hex-size>[;ext]\r\n<data>\r\n` chunks, terminated by `0\r\n`, optional trailers, and a final `\r\n`. The size line may have extensions after `;`. Decoders must detect truncated input, invalid hex sizes, and missing CRLF after data. [`http.rs`](../../labs/networking-crash/src/http.rs) tests all of these.
- **Persistent connections / pipelining:** HTTP/1.1 keeps TCP connections alive by default; pipelining lets requests be sent without waiting, but responses must still return in order — head-of-line blocking remains. **Keep-alive** vs `Connection: close`.
- **Caching:** `Cache-Control`, `ETag`, `If-None-Match`, `304 Not Modified`, `Vary`. **Conditional requests** save bandwidth.

### 8.2 HTTP/2

HTTP/2 keeps HTTP semantics but changes the wire:

- **Binary framing** with multiplexed **streams** over one TCP connection (eliminates HTTP/1.1 request head-of-line blocking at the application layer, but TCP loss still blocks all streams at transport layer — one reason QUIC exists).
- **Header compression: HPACK.** A static table of 61 common header fields (indices 1..61), a per-connection dynamic table with FIFO eviction, and two coding schemes:
  - **Indexed header field:** one byte `1xxxxxxx` with a 7-bit index (`0x82` = `:method: GET`).
  - **Literal with incremental indexing / without indexing / never indexed:** 6-bit or 4-bit index prefix plus literal name/value; strings can be Huffman-coded.
  - **Integer encoding:** first byte has a prefix of `N` bits; if the value fits (`< 2^N − 1`), it's stored there; otherwise the prefix is all ones and the remainder is a base-128 continuation (`0x80` high bit) varint. E.g., prefix 5, value 1337: prefix `31`, remainder `1337−31 = 1306 = 0x51A` → bytes `0x9A 0x0A`.
- **Flow control** per stream and per connection (window updates).
- **Server push** was standardized then effectively removed from browsers due to complexity/inefficiency.

`http.rs` implements the static-table lookup, HPACK prefixed integer encode/decode for every prefix width 1..=8, and an HPACK integer round-trip test.

### 8.3 HTTP/3

HTTP/3 runs over **QUIC** instead of TCP, so streams are independent at the transport layer (no cross-stream HOL blocking), TLS 1.3 is built in, and header compression uses **QPACK** (which avoids HPACK's dynamic-table head-of-line blocking by separating encoder/decoder streams with explicit acknowledgements). Connection migration uses QUIC connection IDs and survives IP changes (e.g., Wi-Fi → cellular).

---

## 9. DNS: naming and wire format (Stage 8)

DNS maps human names to records (A, AAAA, CNAME, MX, TXT, SRV, NS, etc.). It is a hierarchical, distributed, cached database: root servers → TLD servers → authoritative servers; resolvers cache with TTLs.

### 9.1 Wire format

- **Message header (12 bytes):** ID (16 bits), flags (QR, Opcode, AA, TC, RD, RA, RCODE), QDCOUNT, ANCOUNT, NSCOUNT, ARCOUNT.
- **Names:** sequences of labels, each prefixed by a 1-byte length (max 63), terminated by a zero byte. `example.com` → `07 e x a m p l e 03 c o m 00`. Total name length ≤ 255.
- **Compression pointers:** to avoid repeating suffixes, a label can be replaced by a two-byte pointer `11xxxxxx xxxxxxxx` (top two bits `0xC0`, low 14 bits = offset from message start). `www.example.com` can be encoded as `03 www C0 0C` pointing at `example.com` at offset 12. A parser must follow pointers safely: cap jump count/detect self-reference loops, validate offsets, and return the offset **after** the pointer field (the position in the original stream), not after the pointed-to name. [`dns.rs`](../../labs/networking-crash/src/dns.rs) builds a `www` + pointer to `example.com`, rejects self-loops and truncation, and verifies round-trips.
- **Question:** QNAME, QTYPE (A=1, AAAA=28, CNAME=5, MX=15, TXT=16), QCLASS (IN=1).
- **Resource record:** NAME (often a pointer `C0 0C`), TYPE, CLASS, TTL (seconds), RDLENGTH, RDATA. For A, RDLENGTH=4 and RDATA is the IPv4 address. Responses echo the question and set QR=1, RA=1, and ANCOUNT.

### 9.2 Query lifecycle and reliability

Stub resolver → recursive resolver → root → TLD → authoritative, with caching at every step. Queries are usually UDP with a random transaction ID (spoofing defence); truncated (TC) responses retry over TCP; EDNS0 advertises larger UDP buffer sizes and extensions. **DNSSEC** adds signatures (RRSIG/DNSKEY/DS) chained from the root trust anchor; **DoT/DoH/DoQ** encrypt queries to protect privacy. Negative caching uses SOA minimum TTL; CNAME chains add latency and loops are invalid. Load balancing uses multiple A/AAAA records, anycast, and GeoDNS.

Common failure modes: NXDOMAIN, SERVFAIL (DNSSEC validation failure or upstream error), stale caches vs TTL drops, DNS amplification DDoS (spoofed UDP queries with ANY/EDNS responses), cache poisoning (Kaminsky attack → fixed by source port randomization and DNSSEC).

---

## 10. The research frontier (Stage 9)

### 10.1 QUIC (RFC 9000/9001/9002)

QUIC is a UDP-based, multiplexed, encrypted transport with streams, reliability, congestion control, and connection migration built in:

- **Connection setup:** 1-RTT handshake (TLS 1.3 integrated), and **0-RTT** resumption for repeat connections (with replay caveats).
- **Streams:** independent ordered/unordered byte streams; losing a packet only blocks its own stream, solving TCP head-of-line blocking.
- **Packet numbers:** monotonically increasing per packet-number space, never reused. They are encoded in a **1–4 byte truncated form** on the wire; the receiver reconstructs the full number (RFC 9000 Appendix A) using the largest acknowledged number:

```text
expected = largest_acked + 1
candidate = (expected & ~mask) | (truncated & mask)     # mask = 2^(8·pn_len) − 1
if candidate + half_window <= expected and candidate < (1<<62) − window:
    candidate += window
else if candidate > expected + half_window and candidate >= window:
    candidate -= window
return candidate
```

  Choosing `pn_len` based on the gap from `largest_acked` keeps the encoding compact while unambiguous. [`frontier.rs`](../../labs/networking-crash/src/frontier.rs) round-trips full packet numbers at 1..4 byte widths, reconstructs across 16-bit wrap-around, and checks old numbers fold back one window. Packet numbers also give precise RTT samples, loss detection (packet threshold + time threshold), and encryption nonce derivation (no sequence-number reuse across key updates).
- **Loss detection & recovery:** ACK frames carry ranges; loss = sent before an ACKed packet minus a reordering threshold, or older than a time threshold; PTO (probe timeout) triggers tail probes. Congestion control is pluggable (NewReno, CUBIC, BBR).
- **Spin bit:** one bit toggled per RTT phase to enable passive RTT measurement without exposing payloads.
- **QUIC congestion control:** similar AIMD core, but ACKs are per-packet (not cumulative bytes only), loss detection is more precise, and pacing is standard.

### 10.2 BBR (Bottleneck Bandwidth and Round-trip propagation time)

BBR (Google, 2016) replaces loss-based control with a **model** of the path:

- **btl_bw:** windowed maximum of delivery rate samples (bytes delivered / time) over recent round trips; a max filter over the last ~10 RTTs (min of 10 rounds in Startup).
- **RTprop:** windowed minimum RTT over 10 seconds (long window to tolerate delay variation).
- **BDP = btl_bw × RTprop**; pacing rate = `pacing_gain × btl_bw`, cwnd = `cwnd_gain × BDP`.
- **States:** Startup (gain 2.89/2.77, exponential probing until bandwidth stops growing), Drain (gain 1/2.89 to empty the queue created during Startup), ProbeBW (cycle pacing gains 1.25 → 0.75 → 1... to probe for more bandwidth), ProbeRTT (periodically drop cwnd to 4 packets for ≥1 RTT to refresh RTprop). Later BBRv2/v3 add loss and ECN response and fairness improvements.
- Why it matters: loss-based CC fills buffers until drops, hurting latency (bufferbloat); BBR aims to operate near BDP with small queues on lossy links. It is not perfect: competing BBR flows can be unfair, and it can starve CUBIC/Reno at shared bottlenecks.
- The lab implements the max-bandwidth window filter, pacing rate, and cwnd formula.

### 10.3 Data-center and load-balancing frontier

- **Rendezvous (HRW) hashing:** assign key `k` to node `n` maximizing `hash(k, n)`. Deterministic, no central table, and when a node is added/removed only keys mapped to it (~1/N) move. Used by CDNs, Shuffle Sharding, and distributed caches. Alternative consistent hashing uses a ring with virtual nodes; rendezvous avoids ring rebalancing state and has minimal disruption. The lab picks nodes over 1000 keys, checks every node gets a fair share, and verifies adding a 5th node moves only a minority of keys.
- **ECMP & load balancing:** hash packet 5-tuples to paths; per-flow hashing can collide/break with few flows, so modern networks use flowlet/adaptive routing (e.g., CONGA, HULA).
- **RDMA and lossless fabrics:** InfiniBand/RoCE for AI clusters; PFC pause frames, DCQCN congestion control, and collective communication (NCCL, DeepEP) at the top.
- **Programmable data planes:** P4, SmartNICs, eBPF/XDP for line-rate packet processing; in-network telemetry (INT) for per-packet queue/RTT signals; time-sensitive networking (TSN) for bounded latency.
- **Multipath:** MPTCP, MPQUIC, multipath BBR for using Wi-Fi + cellular simultaneously.
- **Satellite/LEO:** high BDP, rapidly varying RTT, handovers; motivates QUIC connection migration and model-based CC.
- **Post-quantum TLS:** hybrid X25519+ML-KEM key exchange is being deployed in browsers/CDNs; long-lived recorded traffic ("harvest now, decrypt later") makes migration urgent.
- **Formal verification:** protocol state machines checked with TLA+, Iris, F*, and fuzzed with packet-level model checkers; QUIC's packet number reconstruction and HTTP/2 HPACK have had real CVEs from edge cases.

---

## 11. Worked lab walkthrough

The crate in [`labs/networking-crash/`](../../labs/networking-crash/src/lib.rs) is pure `std`, so all 36 tests run offline in milliseconds:

```bash
cargo test --offline --manifest-path labs/networking-crash/Cargo.toml
```

| Stage | Representative tests | What they prove |
| :---: | :--- | :--- |
| 1 | `encoding::tests::*` | IPv4/CIDR validation, hex round-trip, LEB128 boundaries/overflow |
| 2 | `checksum::tests::*` | RFC 1071 example, odd-length handling, CRC-32/CRC-32C check values |
| 3 | `packet::tests::*` | IPv4 header parse/checksum, IPv4+UDP round-trip, pseudo-header, TCP checksum |
| 4 | `routing::tests::*` | longest-prefix match, default route, Dijkstra distances/paths, unreachable |
| 5 | `reliability::tests::*` | clean GBN, loss/window retransmission counts, selective-repeat buffering |
| 6 | `congestion::tests::*` | slow start doubling, fast recovery, timeout reset, Jacobson/Karels arithmetic |
| 7 | `http::tests::*` | HTTP/1.1 parse/reject, chunked decode errors, HPACK static table + integers |
| 8 | `dns::tests::*` | label round-trip, pointer following/loop safety, query and A-response layout |
| 9 | `frontier::tests::*` | QUIC pn reconstruction, BBR max-bw/pacing/cwnd, rendezvous hashing fairness/remapping |

Good extension challenges (also listed on each lab card):

1. Implement IPv6 parsing (`::` compression) and a small IPv6 routing trie (128-bit).
2. Add CRC table slicing and measure throughput.
3. Add TCP options (MSS, timestamps, SACK) and a 3-way handshake parser.
4. Build a discrete-time Reno vs CUBIC vs BBR bottleneck simulator and plot cwnd/queue over time.
5. Implement HPACK dynamic table + Huffman decoding and parse a real HTTP/2 frame stream.
6. Add DNS CNAME/AAAA/TXT records and a TTL cache.
7. Build a minimal QUIC-like reliable-stream simulator over UDP with loss detection and PTO.
8. Implement consistent hashing with virtual nodes and compare remapping against rendezvous hashing.

---

## 12. Self-check questions

1. Why is network byte order big-endian, and how does that differ from your CPU?
2. What does `/24` mean in CIDR, and how does longest-prefix matching decide between `10.0.0.0/8` and `10.1.0.0/16`?
3. How does LEB128 encode 300, and why must a decoder guard against a non-canonical 10-byte `u64`?
4. Why does the Internet checksum verify to zero when the checksum field is included, and what byte order is assumed?
5. How does CRC-32 detect burst errors, and why is it not a security mechanism?
6. What fields are in the IPv4 checksum vs the UDP/TCP checksum? Why does UDP include a pseudo-header?
7. Why does UDP treat a computed checksum of zero as `0xFFFF`?
8. How does TCP's three-way handshake synchronize sequence numbers? What is a RST for?
9. Explain longest-prefix matching with a binary trie. What is the role of the default route?
10. Contrast distance-vector and link-state routing. Why does BGP use path vectors and policy?
11. Compare Go-Back-N and selective repeat under 10% loss. What does SACK enable?
12. Walk through Reno: slow start, congestion avoidance, 3-dup-ACK fast recovery, timeout. Why does AIMD converge to fairness?
13. Derive the first two updates of SRTT/RTTVAR/RTO from samples 100 and 120.
14. How does chunked transfer encoding frame a body, and what errors must a decoder catch?
15. Explain HPACK integer encoding with a 5-bit prefix. Why does HTTP/2 have a dynamic table?
16. Describe DNS compression pointers and the loop-safety requirements for a parser.
17. Why does QUIC use truncated packet numbers, and how does the receiver reconstruct the full value?
18. How does BBR differ from loss-based congestion control? What are BBR's main components and weaknesses?
19. What problem does rendezvous hashing solve, and how many keys move when a node is added?
20. Why does HTTP/3 exist when HTTP/2 already multiplexes streams?

---

## 13. Glossary and further reading

- **ACK / NAK:** acknowledgement; cumulative (TCP) or selective (SACK).
- **AQM:** active queue management (RED, CoDel) to keep queues short.
- **ARP:** maps IPv4 to link-layer addresses within a LAN (IPv6 uses NDP).
- **AS / BGP:** autonomous system / border gateway protocol.
- **BDP:** bandwidth-delay product.
- **CIDR:** classless inter-domain routing (prefix notation).
- **CRC:** cyclic redundancy check.
- **ECN:** explicit congestion notification.
- **ECMP:** equal-cost multi-path routing.
- **HPACK / QPACK:** HTTP/2 / HTTP/3 header compression.
- **ICMP:** control/error messages (ping, traceroute, unreachable).
- **MSS / MTU:** maximum segment size / maximum transmission unit.
- **NAT:** network address translation; hole punching and STUN/TURN for traversal.
- **PTO:** probe timeout (QUIC loss detection).
- **RTO / RTT / SRTT:** retransmission timeout / round-trip time / smoothed RTT.
- **SACK:** selective acknowledgement.
- **SYN / FIN / RST:** TCP control flags.
- **TTL:** time to live (hop limit).
- **Varint:** variable-length integer encoding.

Read next: [Primer 06 — Systems, Memory & Concurrency](06_systems_memory_and_concurrency.md), [Primer 07 — Crypto, Compression & Frontier](07_crypto_compression_and_frontier.md), and the offline labs in [`labs/README.md`](../../labs/README.md). External classics: Kurose & Ross *Computer Networking: A Top-Down Approach*; Stevens *TCP/IP Illustrated*; RFC 791 (IPv4), 768 (UDP), 9293 (TCP), 1071 (Internet checksum), 6298 (RTO), 1035 (DNS), 9110–9114 (HTTP semantics, HTTP/2, HTTP/3), 9000–9002 (QUIC), and the BBR paper (Cardwell et al., 2016).
