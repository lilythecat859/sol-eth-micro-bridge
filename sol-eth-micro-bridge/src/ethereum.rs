use ethers::prelude::*;
use std::sync::Arc;

const MIN_MINT: u64 = 10_000_000;      // 10 USDC (6 dec)
const MAX_MINT: u64 = 100_000_000;     // 100 USDC (6 dec)

pub async fn dummy_mint(
    _client: Arc<SignerMiddleware<Provider<Http>, LocalWallet>>,
    _contract: Address,
    proof: [u8; 32],
    amount: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    if amount < MIN_MINT || amount > MAX_MINT {
        return Err("amount out of range".into());
    }
    println!("Minting 50 USDC with proof {:x?}", proof);
    Ok(())
}