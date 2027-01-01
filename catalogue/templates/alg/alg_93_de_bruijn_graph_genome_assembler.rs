//! Starter for de Bruijn graph genome assembly.
use std::collections::{BTreeMap, HashMap};

pub fn kmer_counts(sequence: &str, k: usize) -> BTreeMap<String, usize> { todo!() }
pub fn de_bruijn_graph(sequence: &str, k: usize) -> BTreeMap<String, Vec<String>> { todo!() }
pub fn assemble_contigs(sequence: &str, k: usize) -> Vec<String> { todo!() }
pub fn kmer_coverage(contigs: &[String], k: usize) -> usize { todo!() }
pub fn spectrum_edge_count(sequence: &str, k: usize) -> usize { todo!() }
pub fn unused_placeholder() -> HashMap<String, usize> { todo!() }
