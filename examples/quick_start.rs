//! Run with: cargo run --example quick_start

use coinlore_crypto_api::{Client, OhlcvOptions};

#[tokio::main]
async fn main() -> coinlore_crypto_api::Result<()> {
    let client = Client::new();

    // Get Bitcoin and Ethereum prices
    let prices = client
        .price(&["bitcoin", "ethereum"], &Default::default())
        .await?;
    if let Some(Some(usd)) = prices.data["bitcoin"].prices.get("USD") {
        println!("Bitcoin: ${usd}");
    }

    // Get historical Bitcoin prices: the last 30 daily candles
    let candles = client
        .ohlcv("90", &OhlcvOptions { limit: Some(30) })
        .await?;
    if let Some(close) = &candles.data[0].close {
        println!("{} candles, latest close ${close}", candles.data.len());
    }

    // Get technical analysis
    let technicals = client.technicals("90").await?;
    println!("Daily rating: {}", technicals.data.rating);
    Ok(())
}
