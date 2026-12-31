//! `networking-crash-lab` — a dependency-free Rust crash course in networking.
//!
//! The modules climb the stack from wire encodings to congestion control and
//! QUIC/BBR, with every protocol implemented as plain `std` Rust so the tests run
//! offline.
//!
//! Companion primer: `catalogue/primers/22_networking_crash_course.md`.
//!
//! | Stage | Module | What you build |
//! | :--- | :--- | :--- |
//! | 1 | [`encoding`] | IPv4/CIDR, hex, and LEB128 varints |
//! | 2 | [`checksum`] | Internet checksum, CRC32 and CRC32C |
//! | 3 | [`packet`] | IPv4, UDP and TCP headers with pseudo-header checksums |
//! | 4 | [`routing`] | Longest-prefix-match trie and Dijkstra link-state routing |
//! | 5 | [`reliability`] | Go-Back-N ARQ and selective-repeat receive buffer |
//! | 6 | [`congestion`] | TCP Reno state machine and Jacobson/Karels RTT/RTO |
//! | 7 | [`http`] | HTTP/1.1 parser, chunked transfer, HTTP/2 HPACK integers |
//! | 8 | [`dns`] | DNS wire names, compression pointers and query packets |
//! | 9 | [`frontier`] | QUIC packet-number reconstruction, BBR model, rendezvous hashing |

pub mod checksum;
pub mod congestion;
pub mod dns;
pub mod encoding;
pub mod frontier;
pub mod http;
pub mod packet;
pub mod reliability;
pub mod routing;
