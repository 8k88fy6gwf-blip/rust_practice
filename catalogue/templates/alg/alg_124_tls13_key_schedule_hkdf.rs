//! Starter for TLS 1.3 key schedule and HKDF-SHA256.

pub fn sha256(data: &[u8]) -> [u8; 32] { todo!() }
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] { todo!() }
pub fn hkdf_extract(salt: &[u8], ikm: &[u8]) -> [u8; 32] { todo!() }
pub fn hkdf_expand(prk: &[u8; 32], info: &[u8], length: usize) -> Vec<u8> { todo!() }
pub fn hkdf_expand_label(secret: &[u8; 32], label: &str, context: &[u8], length: usize) -> Vec<u8> { todo!() }
pub fn derive_secret(secret: &[u8; 32], label: &str, transcript_hash: &[u8]) -> [u8; 32] { todo!() }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tls13KeySchedule {
    pub early_secret: [u8; 32], pub handshake_secret: [u8; 32],
    pub client_handshake_traffic_secret: [u8; 32], pub server_handshake_traffic_secret: [u8; 32],
    pub master_secret: [u8; 32], pub client_application_traffic_secret_0: [u8; 32],
    pub server_application_traffic_secret_0: [u8; 32], pub exporter_master_secret: [u8; 32],
    pub resumption_master_secret: [u8; 32],
}
impl Tls13KeySchedule {
    pub fn derive(shared_secret: &[u8], transcript_hash: &[u8]) -> Self { todo!() }
    pub fn traffic_key_and_iv(secret: &[u8; 32]) -> ([u8; 16], [u8; 12]) { todo!() }
    pub fn update_traffic_secret(secret: &[u8; 32]) -> [u8; 32] { todo!() }
}
