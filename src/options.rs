//! Options of the client's methods. Every field is optional: use `Default::default()`
//! for the API's defaults, or set the fields you need with `..Default::default()`.

/// Options of [`Client::price`](crate::Client::price).
#[derive(Clone, Debug, Default)]
pub struct PriceOptions {
    /// Up to 10 currency codes, default USD. `btc` is supported.
    pub vs: Vec<String>,
    /// Any of `market_cap`, `volume_24h` and `change_24h`.
    pub include: Vec<String>,
}

/// Options of [`Client::search`](crate::Client::search).
#[derive(Clone, Debug, Default)]
pub struct SearchOptions {
    /// Add `price_usd` and `percent_change_24h`.
    pub include_market: bool,
}

/// Options of [`Client::ticker`](crate::Client::ticker).
#[derive(Clone, Debug, Default)]
pub struct TickerOptions {
    /// Add `price`, `market_cap` and `volume_24h` in this currency, such as `EUR`.
    pub currency: Option<String>,
    /// Add `prices` for up to 10 currencies. Use `currency` or `currencies`, not both.
    pub currencies: Vec<String>,
}

/// Options of [`Client::tickers`](crate::Client::tickers) and
/// [`Client::iter_tickers`](crate::Client::iter_tickers).
#[derive(Clone, Debug, Default)]
pub struct TickersOptions {
    /// Offset of the first coin, by rank. Default 0.
    pub start: Option<u32>,
    /// Page size, 1-100. Default 100.
    pub limit: Option<u32>,
    /// Add `price`, `market_cap` and `volume_24h` in this currency, such as `EUR`.
    pub currency: Option<String>,
    /// Add `prices` for up to 10 currencies. Use `currency` or `currencies`, not both.
    pub currencies: Vec<String>,
}

/// Options of [`Client::ohlcv`](crate::Client::ohlcv).
#[derive(Clone, Debug, Default)]
pub struct OhlcvOptions {
    /// Number of daily candles, 1-365. Default 365.
    pub limit: Option<u32>,
}

/// Options of [`Client::history`](crate::Client::history).
#[derive(Clone, Debug, Default)]
pub struct HistoryOptions {
    /// `1h` (default, up to 24 points) or `30m` (up to 48).
    pub interval: Option<String>,
    /// Maximum number of points.
    pub limit: Option<u32>,
}

/// Options of [`Client::sparklines`](crate::Client::sparklines).
#[derive(Clone, Debug, Default)]
pub struct SparklinesOptions {
    /// `24h`, `7d` (default), `30d`, `90d` or `1y`.
    pub period: Option<String>,
}

/// Options of [`Client::compare`](crate::Client::compare).
#[derive(Clone, Debug, Default)]
pub struct CompareOptions {
    /// Window in days, 7-365. Default 90.
    pub days: Option<u32>,
}

/// Paging options of [`Client::sector`](crate::Client::sector).
#[derive(Clone, Debug, Default)]
pub struct PageOptions {
    /// Offset of the first coin, by market cap. Default 0.
    pub start: Option<u32>,
    /// Page size, 1-100. Default 100.
    pub limit: Option<u32>,
}

/// Options of [`Client::movers`](crate::Client::movers).
#[derive(Clone, Debug, Default)]
pub struct MoversOptions {
    /// `1h`, `24h` (default) or `7d`.
    pub sort: Option<String>,
}

/// Filters of [`Client::screener`](crate::Client::screener). Bounds are inclusive.
#[derive(Clone, Debug, Default)]
pub struct ScreenerOptions {
    /// Minimum daily RSI(14).
    pub min_rsi: Option<f64>,
    /// Maximum daily RSI(14).
    pub max_rsi: Option<f64>,
    /// Minimum 24-hour volume in USD.
    pub min_volume: Option<f64>,
    /// Minimum market cap in USD.
    pub min_market_cap: Option<f64>,
    /// A sector ID from `sectors`.
    pub category: Option<String>,
    /// `bullish`, `bearish`, or an exact daily rating such as `neutral`.
    pub rating: Option<String>,
    /// `market_cap` (default), `volume`, `volume_change` or `rsi`.
    pub sort: Option<String>,
    /// `desc` (default) or `asc`.
    pub order: Option<String>,
    /// Offset of the first result. Default 0.
    pub start: Option<u32>,
    /// Page size. Default 20; `iter_screener` defaults to 100.
    pub limit: Option<u32>,
}
