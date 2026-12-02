use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use p256::ecdsa::signature::Verifier;
use p256::ecdsa::{Signature, VerifyingKey};

use super::source::PUBLIC_KEY;

pub fn is_authentic(manifest: &[u8], signature: &[u8]) -> bool {
    let Ok(coordinates) = STANDARD.decode(PUBLIC_KEY) else {
        return false;
    };
    let mut point = vec![0x04u8];
    point.extend_from_slice(&coordinates);

    match (VerifyingKey::from_sec1_bytes(&point), Signature::from_slice(signature)) {
        (Ok(key), Ok(signature)) => key.verify(manifest, &signature).is_ok(),
        _ => false,
    }
}
