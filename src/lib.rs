//! The official Rust client for the free [CoinLore cryptocurrency API](https://www.coinlore.com/cryptocurrency-data-api)
//! v2: live prices, historical OHLCV candles, market data, technical analysis, forecasts
//! and exchange data for 15,000+ cryptocurrencies. No API key required.
//!
//! ```no_run
//! use coinlore_crypto_api::{Client, OhlcvOptions};
//!
//! # async fn run() -> coinlore_crypto_api::Result<()> {
//! let client = Client::new();
//!
//! // Bitcoin and Ethereum prices
//! let prices = client.price(&["bitcoin", "ethereum"], &Default::default()).await?;
//! println!("{:?}", prices.data["bitcoin"].prices["USD"]);
//!
//! // The last 30 daily Bitcoin candles (CoinLore ID 90)
//! let candles = client.ohlcv("90", &OhlcvOptions { limit: Some(30) }).await?;
//! println!("{:?}", candles.data[0].close);
//! # Ok(())
//! # }
//! ```
//!
//! Every method returns a [`Response`] with the route's `data` and `meta`. Prices, market
//! caps, volumes, supplies and percentage changes are [`Decimal`] values: the exact
//! decimal strings the API sends. Counts, ranks, scores and analytics are numbers.
//!
//! API errors are [`Error::Api`]; check their kind with [`Error::kind`] or helpers such
//! as [`Error::is_not_found`]. Requests are retried after network errors and HTTP 429,
//! 502, 503 and 504 responses.

#![warn(missing_docs)]

mod client;
mod decimal;
mod error;
pub mod options;
#[allow(missing_docs)]
pub mod types;

pub use client::{Client, ClientBuilder, DEFAULT_BASE_URL, Pages, VERSION};
pub use decimal::Decimal;
pub use error::{ApiError, Error, ErrorKind, Result};
pub use options::*;
pub use types::*;
