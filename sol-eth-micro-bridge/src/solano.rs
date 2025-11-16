use sha2::{Sha256, Digest};

pub async fn dummy_proof() -> Result<[u8; 32], Box<dyn std::error::Error>> {
    let hash = Sha256::digest(b"dummy-solana-tx");
    Ok(hash.into())
}