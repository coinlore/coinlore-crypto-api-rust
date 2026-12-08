# Free Crypto API for Rust – CoinLore SDK

[![crates.io](https://img.shields.io/crates/v/coinlore-crypto-api.svg)](https://crates.io/crates/coinlore-crypto-api)
[![docs.rs](https://img.shields.io/docsrs/coinlore-crypto-api)](https://docs.rs/coinlore-crypto-api)
[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://crates.io/crates/coinlore-crypto-api)
[![Tests](https://github.com/coinlore/coinlore-crypto-api-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/coinlore/coinlore-crypto-api-rust/actions/workflows/tests.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/coinlore/coinlore-crypto-api-rust/blob/main/LICENSE)
[![API key: not required](https://img.shields.io/badge/API%20key-not%20required-brightgreen.svg)](https://www.coinlore.com/cryptocurrency-data-api)

**Free Crypto API for Rust. 15,000+ cryptocurrencies. 26 endpoints. No API key or registration required for public API access.**

The official Rust SDK for the free [CoinLore Cryptocurrency API](https://www.coinlore.com/cryptocurrency-data-api) (v2). Access live cryptocurrency prices, historical market data, market capitalization, trading volume and advanced crypto analytics for 15,000+ cryptocurrencies, with an async client and typed responses.

[API documentation](https://www.coinlore.com/cryptocurrency-data-api) · [Rust docs](https://docs.rs/coinlore-crypto-api) · [MCP server for AI assistants](https://www.coinlore.com/crypto-mcp-server) · [CoinLore website](https://www.coinlore.com) · [Changelog](https://github.com/coinlore/coinlore-crypto-api-rust/blob/main/CHANGELOG.md) · [Report an issue](https://github.com/coinlore/coinlore-crypto-api-rust/issues)

## Installation

```bash
cargo add coinlore-crypto-api
cargo add tokio --features macros,rt-multi-thread
```

Requires Rust 1.85 or later. The client is async and runs on Tokio.

## Quick start

```rust
use coinlore_crypto_api::{Client, OhlcvOptions};

#[tokio::main]
async fn main() -> coinlore_crypto_api::Result<()> {
    let client = Client::new();

    // Get Bitcoin and Ethereum prices
    let prices = client.price(&["bitcoin", "ethereum"], &Default::default()).await?;
    if let Some(Some(usd)) = prices.data["bitcoin"].prices.get("USD") {
        println!("Bitcoin: ${usd}");
    }

    // Get historical Bitcoin prices: the last 30 daily candles
    let candles = client.ohlcv("90", &OhlcvOptions { limit: Some(30) }).await?;
    if let Some(close) = &candles.data[0].close {
        println!("{} candles, latest close ${close}", candles.data.len());
    }

    // Get technical analysis
    let technicals = client.technicals("90").await?;
    println!("Daily rating: {}", technicals.data.rating);
    Ok(())
}
```

No API key or configuration required.

Every method returns a typed `Response<Data, Meta>`, where `meta` holds sync times, pagination and sources. Options are structs whose fields are all optional: pass `&Default::default()` for the API's defaults, or set the fields you need with `..Default::default()`. Coins can be named by slug or symbol in `price`, `search`, `compare` and `convert`. Other methods take CoinLore's coin ID as a string (Bitcoin is `"90"`, Ethereum `"80"`), which `price` and `search` return.

Prices, market caps, volumes, supplies and percentage changes are `Option<Decimal>` values: the exact decimal strings the API reports, `None` when there is no value. Counts, ranks, scores and analytics such as returns, volatility and indicator values are numbers. Use `to_f64()` for calculations where about 15 significant digits are enough, or parse `as_str()` with a decimal crate such as `rust_decimal` when you need exact arithmetic:

```rust
let quote = &client.ticker(&["90"], &Default::default()).await?.data[0];
let price = quote.price_usd.as_ref().and_then(|price| price.to_f64());   // Some(48277.551052632)
let exact: rust_decimal::Decimal = quote.price_usd.as_ref().unwrap().as_str().parse()?;
```

## Features

- **Live cryptocurrency prices**: Bitcoin, Ethereum, Solana and thousands of altcoins, in USD, BTC and 10+ fiat currencies.
- **Historical market data**: daily OHLCV candles, price history and sparklines.
- **Technical analysis**: RSI, indicators and daily technical ratings.
- **Price predictions**: short-term and long-term model-based forecasts.
- **Exchange data**: trading pairs, volumes, liquidity ratings and market information.
- **Crypto market analytics**: market dominance, the Fear & Greed Index, sectors, performance comparisons and cryptocurrency screening.
- **Few dependencies**: reqwest, serde, serde_json and Tokio's timer. TLS through rustls by default, so no OpenSSL is needed.
- **Typed responses**: structs for every route, tolerant of new fields and null values.
- **Decimal precision**: prices arrive as decimal strings, so no precision is lost before you choose how to handle them.
- **Reliable requests**: automatic retries, typed error kinds and a pager for paginated routes.

## Endpoint coverage

| Category | Features |
| --- | --- |
| Cryptocurrency prices | Live quotes, market caps, trading volumes, prices in 10+ fiat currencies, conversion |
| Historical data | Daily OHLCV candles, intraday prices for the last 24 hours, sparklines |
| Technical analysis | RSI, MACD, moving averages and daily technical ratings |
| Price predictions | Short-term and long-term forecasts |
| Market analytics | Fear & Greed Index, market dominance, top gainers and losers |
| Research tools | Screener, coin comparisons, performance and volatility |
| Exchange data | Trading pairs, liquidity ratings, exchange information |
| Asset discovery | Search by name, symbol or contract address, sectors, asset directory |

## Use cases

- Trading bots and quantitative research
- Cryptocurrency portfolio trackers and dashboards
- Low-latency backend services that serve crypto prices
- Cryptocurrency price alerts and market monitoring
- CLI tools and scheduled jobs that collect market data
- Discord and Telegram crypto bots
- AI agents and cryptocurrency research applications
- Cryptocurrency screeners and market research tools

## AI assistants (MCP)

Working with an AI assistant or agent instead of code? The free [CoinLore MCP server](https://www.coinlore.com/crypto-mcp-server) connects Claude, Cursor, VS Code and other Model Context Protocol clients to the same market data, with 27 read-only tools and no API key. Add this server URL to your client:

```
https://mcp.coinlore.com/mcp
```

See the [MCP server documentation](https://www.coinlore.com/crypto-mcp-server) for setup in each client.

## Examples

```rust
use coinlore_crypto_api::*;

// Prices by slug, symbol or ID, in several currencies
let options = PriceOptions { vs: vec!["usd".into(), "eur".into()], include: vec!["change_24h".into()] };
client.price(&["bitcoin", "eth", "90"], &options).await?;

// Full quotes: price, market cap, volume, supply and 1h/24h/7d changes
client.ticker(&["90", "80"], &Default::default()).await?;

// Find a coin by name or token contract address
client.search("solana", &Default::default()).await?;
client.search("0xdac17f958d2ee523a2206206994597c13d831ec7", &Default::default()).await?;

// Every coin's quote, 100 per request
let mut quotes = client.iter_tickers(Default::default());
while let Some(quote) = quotes.next().await? {
    println!("{:?} {} {:?}", quote.rank, quote.symbol, quote.price_usd);
}

// Daily candles, newest first, and the last 24 hours of prices
client.ohlcv("90", &OhlcvOptions { limit: Some(30) }).await?;
client.history("90", &HistoryOptions { interval: Some("30m".into()), ..Default::default() }).await?;

// Coin details, markets, technicals, forecast and liquidity
client.coin_info("90").await?;
client.markets("90").await?;
client.technicals("90").await?;   // daily rating: strong_buy ... strong_sell
client.forecast("90").await?;     // model projections, not guaranteed prices
client.liquidity("90").await?;    // rating and data quality

// Compare coins and convert amounts
client.compare(&["90", "ethereum"], &CompareOptions { days: Some(90) }).await?;
client.convert("bitcoin", "EUR", Some("0.25")).await?;

// Market overview
client.global_market().await?;
client.fear_and_greed().await?;
client.movers(&MoversOptions { sort: Some("24h".into()) }).await?;

// Oversold large caps with a bullish rating
let filters = ScreenerOptions { max_rsi: Some(30.0), min_market_cap: Some(1e9), rating: Some("bullish".into()), ..Default::default() };
let mut coins = client.iter_screener(filters);
while let Some(coin) = coins.next().await? {
    println!("{} {:?}", coin.quote.symbol, coin.rsi_14);
}
```

## Methods

| Method | Route |
| --- | --- |
| `price(ids, &PriceOptions)` | `/api/v2/price/` |
| `search(query, &SearchOptions)` | `/api/v2/search/` |
| `assets()` | `/api/v2/assets/` |
| `ticker(ids, &TickerOptions)` | `/api/v2/ticker/` |
| `tickers(&TickersOptions)`, `iter_tickers(TickersOptions)` | `/api/v2/tickers/` |
| `coin_info(coin_id)` | `/api/v2/coin/info/` |
| `ohlcv(coin_id, &OhlcvOptions)` | `/api/v2/coin/ohlcv/` |
| `history(coin_id, &HistoryOptions)` | `/api/v2/coin/history/` |
| `sparklines(ids, &SparklinesOptions)` | `/api/v2/sparklines/` |
| `markets(coin_id)` | `/api/v2/coin/markets/` |
| `technicals(coin_id)` | `/api/v2/coin/technicals/` |
| `forecast(coin_id)` | `/api/v2/coin/forecast/` |
| `liquidity(coin_id)` | `/api/v2/coin/liquidity/` |
| `performance(coin_id)` | `/api/v2/performance/` |
| `social_stats(coin_id)` | `/api/v2/coin/social_stats/` |
| `compare(ids, &CompareOptions)` | `/api/v2/compare/` |
| `currencies()` | `/api/v2/currencies/` |
| `convert(from, to, amount)` | `/api/v2/convert/` |
| `sectors()` | `/api/v2/sectors/` |
| `sector(sector_id, &PageOptions)`, `iter_sector(sector_id, PageOptions)` | `/api/v2/sector/` |
| `exchanges()` | `/api/v2/exchanges/` |
| `exchange(exchange_id)` | `/api/v2/exchange/` |
| `global_market()` | `/api/v2/global/` |
| `fear_and_greed()` | `/api/v2/fear-and-greed/` |
| `movers(&MoversOptions)` | `/api/v2/movers/` |
| `screener(&ScreenerOptions)`, `iter_screener(ScreenerOptions)` | `/api/v2/screener/` |

The full reference, with every type and field, is on [docs.rs](https://docs.rs/coinlore-crypto-api).

`get(path, params)` calls any v2 route and decodes it into your own type, including routes added after this release. `get_csv(path, params)` returns CSV text from routes that support it (`price`, `tickers`, `coin/ohlcv`, `coin/history`):

```rust
let info: Response<Object> = client.get("coin/info", &[("id", "90".into())]).await?;
let csv = client.get_csv("coin/ohlcv", &[("coin", "90".into()), ("limit", "365".into())]).await?;
```

## Errors

```rust
use coinlore_crypto_api::ErrorKind;

match client.forecast("12345").await {
    Ok(forecast) => println!("{:?}", forecast.data.short_term),
    Err(error) if error.is_not_found() => {
        // coin_not_found or forecast_not_available
        println!("{:?}", error.api().and_then(|api| api.code.as_deref()));
    }
    Err(error) => return Err(error),
}
```

| Error | When |
| --- | --- |
| `Error::Api` with `ErrorKind::InvalidParameter` | HTTP 400, a missing or invalid parameter |
| `Error::Api` with `ErrorKind::NotFound` | HTTP 404: unknown coin, exchange or sector, or no data such as `technicals_not_available` |
| `Error::Api` with `ErrorKind::RateLimited` | HTTP 429 |
| `Error::Api` with `ErrorKind::DataUnavailable` | HTTP 503, data temporarily unavailable |
| `Error::Api` with `ErrorKind::Server` | Other HTTP 5xx |
| `Error::Connection` | The API could not be reached or did not answer in time; `is_timeout()` tells which |
| `Error::Decode` | The response was not the expected JSON |

An `ApiError` has `status`, `code`, `message` and `body`. Network errors and HTTP 429, 502, 503 and 504 responses are retried twice with backoff, following `Retry-After` when sent. Other errors are returned at once.

## Data freshness and fair use

Prices are refreshed every few minutes, not tick by tick, and responses can be cached briefly on the way to you. Quote responses include `meta.synced_at`, the time of the price snapshot they come from. Daily data such as OHLCV candles, technical ratings and forecasts update once a day.

The public API has no monthly request quotas. Fair-use and rate limits may apply: keep to around one request per second, cache results you reuse, and avoid polling the same route more often than the data changes. Requests that hit a rate limit return `ErrorKind::RateLimited` after the client's automatic retries.

## Options

```rust
use std::time::Duration;

let client = Client::builder()
    .base_url("https://api.coinlore.net")   // the default
    .timeout(Duration::from_secs(10))       // per attempt
    .max_retries(2)                         // 0 disables retries
    .user_agent("my-app/1.0")
    .build();
```

Requests go to the official API host, `https://api.coinlore.net`. Change `base_url` only to route requests through your own proxy or mirror. `http_client` accepts your own `reqwest::Client`, such as one with a proxy. Cloning a `Client` is cheap and shares its connection pool.

TLS uses rustls by default. For the platform's TLS library instead:

```toml
coinlore-crypto-api = { version = "1", default-features = false, features = ["native-tls"] }
```

## Development

```bash
cargo test                                # unit and mock-server tests, offline
COINLORE_LIVE=1 cargo test --test live    # calls the real API
cargo run --example quick_start
```

## License

MIT
