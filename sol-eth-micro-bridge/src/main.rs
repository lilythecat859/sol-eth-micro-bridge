use ethers::prelude::*;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv::dotenv().ok();
    tracing_subscriber::fmt::init();

    // ---- dummy values for playground demo ----
    let eth_rpc = "https://goerli.infura.io/v3/1234567890";
    let eth_key = "0x1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef";
    let eth_contract = "0x1234567890123456789012345678901234567890".parse::<Address>()?;

    let eth_wallet = eth_key.parse::<LocalWallet>()?;
    let eth_provider = Provider::<Http>::try_from(eth_rpc)?;
    let eth_client = Arc::new(SignerMiddleware::new(eth_provider, eth_wallet.with_chain_id(5u64)));

    // ---- demo loop ----
    for i in 0..3 {
        println!("iteration {}", i);
        let proof = solana::dummy_proof().await?;
        ethereum::dummy_mint(eth_client.clone(), eth_contract, proof, 50_000_000).await?; // 50 USDC (6 dec)
        sleep(Duration::from_secs(2)).await;
    }
    Ok(())
}