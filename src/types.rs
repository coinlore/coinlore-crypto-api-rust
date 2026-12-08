//! Response types. Structs accept missing fields and unknown extra fields, so they keep
//! working as the API adds data.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

use crate::Decimal;

/// A JSON object whose fields are not typed by this crate.
pub type Object = serde_json::Map<String, serde_json::Value>;

/// Reads JSON null as the type's default, such as an empty string.
fn nullable<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// A v2 API response: the route's data and its metadata, such as sync times and pagination.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Response<D, M = Object> {
    /// The route's data.
    pub data: D,
    /// The route's metadata.
    #[serde(
        default = "Default::default",
        deserialize_with = "nullable",
        bound(deserialize = "M: Default + Deserialize<'de>")
    )]
    pub meta: M,
}

/// A coin's market data, as returned by `ticker`, `tickers`, `sector` and `movers`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Quote {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    #[serde(deserialize_with = "nullable")]
    pub symbol: String,
    #[serde(deserialize_with = "nullable")]
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub nameid: String,
    pub rank: Option<u32>,
    pub price_usd: Option<Decimal>,
    pub price_btc: Option<Decimal>,
    pub percent_change_1h: Option<Decimal>,
    pub percent_change_24h: Option<Decimal>,
    pub percent_change_7d: Option<Decimal>,
    pub market_cap_usd: Option<Decimal>,
    pub volume_24h_usd: Option<Decimal>,
    pub circulating_supply: Option<Decimal>,
    pub total_supply: Option<Decimal>,
    pub max_supply: Option<Decimal>,
    /// Set when a `currency` is requested.
    pub price: Option<Decimal>,
    pub market_cap: Option<Decimal>,
    pub volume_24h: Option<Decimal>,
    /// Set when `currencies` are requested, keyed by uppercase currency code.
    pub prices: Option<BTreeMap<String, Option<Decimal>>>,
}

/// The metadata of quote lists. Pagination fields are set by paged routes.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct QuoteMeta {
    pub synced_at: Option<String>,
    pub start: Option<u64>,
    pub limit: Option<u64>,
    pub total: Option<u64>,
    /// The next page's start, or `None` at the end.
    pub next_start: Option<u64>,
    pub currency: Option<String>,
    pub rate_per_usd: Option<Decimal>,
    pub sector: Option<Sector>,
    pub sort: Option<String>,
    pub order: Option<String>,
}

/// One coin's prices from `price`, keyed by uppercase currency code.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct PriceEntry {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    #[serde(deserialize_with = "nullable")]
    pub symbol: String,
    #[serde(deserialize_with = "nullable")]
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub nameid: String,
    pub prices: BTreeMap<String, Option<Decimal>>,
    pub market_cap: Option<BTreeMap<String, Option<Decimal>>>,
    pub volume_24h: Option<BTreeMap<String, Option<Decimal>>>,
    pub percent_change_24h: Option<Decimal>,
}

/// The metadata of `price`. `not_found` lists identifiers that matched no coin.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct PriceMeta {
    pub synced_at: Option<String>,
    pub vs: Vec<String>,
    pub not_found: Vec<String>,
}

/// A coin found by `search`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct SearchResult {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    #[serde(deserialize_with = "nullable")]
    pub symbol: String,
    #[serde(deserialize_with = "nullable")]
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub nameid: String,
    pub rank: Option<u32>,
    pub logo: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub price_usd: Option<Decimal>,
    pub percent_change_24h: Option<Decimal>,
    pub updated_at: Option<i64>,
    pub contracts: Option<Vec<Contract>>,
}

/// A token contract address on a chain.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Contract {
    pub chain: Option<String>,
    pub address: Option<String>,
}

/// An entry of the asset directory.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Asset {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    #[serde(deserialize_with = "nullable")]
    pub symbol: String,
    #[serde(deserialize_with = "nullable")]
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub nameid: String,
    pub rank: Option<u32>,
}

/// A coin's details from `coin_info`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct CoinInfo {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    #[serde(deserialize_with = "nullable")]
    pub symbol: String,
    #[serde(deserialize_with = "nullable")]
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub nameid: String,
    pub rank: Option<u32>,
    pub logo: Option<String>,
    pub website: Option<String>,
    pub twitter: Option<String>,
    pub explorer: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub contracts: Vec<Contract>,
    pub ath: Option<Decimal>,
    pub ath_date: Option<String>,
    pub circulating_supply: Option<Decimal>,
    pub total_supply: Option<Decimal>,
    pub max_supply: Option<Decimal>,
    pub startdate: Option<String>,
    pub platform: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub sector_ids: Vec<String>,
    pub first_price: Option<Decimal>,
    pub first_price_date: Option<String>,
}

/// A daily USD OHLCV candle.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Candle {
    #[serde(deserialize_with = "nullable")]
    pub time: String,
    pub open: Option<Decimal>,
    pub high: Option<Decimal>,
    pub low: Option<Decimal>,
    pub close: Option<Decimal>,
    pub volume: Option<Decimal>,
}

/// A USD price at a time.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct PricePoint {
    #[serde(deserialize_with = "nullable")]
    pub time: String,
    pub price: Option<Decimal>,
}

/// The response of `sparklines`, keyed by each identifier as given.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Sparklines {
    pub period: Option<String>,
    pub interval_seconds: Option<u64>,
    pub start_at: Option<i64>,
    pub currency: Option<String>,
    pub data: BTreeMap<String, Sparkline>,
}

/// A USD price series. `None` entries are gaps.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Sparkline {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    pub prices: Vec<Option<f64>>,
}

/// A trading pair of a coin.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Market {
    pub name: Option<String>,
    pub base: Option<String>,
    pub quote: Option<String>,
    pub price: Option<Decimal>,
    pub price_usd: Option<Decimal>,
    pub volume: Option<Decimal>,
    pub volume_usd: Option<Decimal>,
    pub time: Option<String>,
}

/// A coin's daily technical rating: `strong_buy`, `buy`, `neutral`, `sell` or `strong_sell`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Technicals {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    pub interval: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub rating: String,
    pub signals: Signals,
    /// Indicators such as `rsi_14`, `macd`, `sma_50`, `sma_200`, `ema_20` and `adx_14`.
    pub indicators: BTreeMap<String, Option<f64>>,
    pub updated_at: Option<i64>,
}

/// Counts of bullish, neutral and bearish signals.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Signals {
    pub bullish: u32,
    pub neutral: u32,
    pub bearish: u32,
}

/// CoinLore's model price projections. They are model output, not guaranteed prices.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Forecast {
    #[serde(deserialize_with = "nullable")]
    pub coin_id: String,
    pub symbol: Option<String>,
    pub currency: Option<String>,
    pub short_term: Option<ShortTermForecast>,
    /// Keyed by year, such as `"2030"`.
    pub long_term: Option<BTreeMap<String, Option<Decimal>>>,
}

/// Tomorrow's and the 7-day forecast.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct ShortTermForecast {
    pub tomorrow: Option<Decimal>,
    #[serde(rename = "7d")]
    pub days_7: Option<Decimal>,
    #[serde(rename = "7d_range")]
    pub range_7d: Option<PriceRange>,
}

/// A low and high price.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct PriceRange {
    pub low: Option<Decimal>,
    pub high: Option<Decimal>,
}

/// The metadata of `forecast`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct ForecastMeta {
    pub model_version: Option<String>,
    pub generated_at: Option<String>,
    pub disclaimer: Option<String>,
    pub source_url: Option<String>,
}

/// A coin's liquidity rating and data quality.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Liquidity {
    #[serde(deserialize_with = "nullable")]
    pub coin_id: String,
    pub symbol: Option<String>,
    pub liquidity: LiquidityRating,
    pub data_quality: DataQuality,
}

/// A liquidity rating: `high`, `medium`, `low`, `very_low` or `none`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct LiquidityRating {
    #[serde(deserialize_with = "nullable")]
    pub rating: String,
    pub active_exchanges: u32,
    pub active_pairs: u32,
}

/// Data quality: `status` is `normal`, `warning`, `stale` or `no_data`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct DataQuality {
    #[serde(deserialize_with = "nullable")]
    pub status: String,
    pub is_stale: bool,
}

/// The metadata of `liquidity`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct LiquidityMeta {
    pub data_as_of: Option<String>,
    pub source_url: Option<String>,
}

/// A coin's returns and risk measures, in percent.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Performance {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    /// Keyed by `7d`, `30d`, `90d`, `1y` and `ytd`.
    pub returns: BTreeMap<String, Option<f64>>,
    pub ath_drawdown_pct: Option<f64>,
    pub volatility_30d_annualized_pct: Option<f64>,
    pub price_synced_at: Option<String>,
    pub closes_through: Option<String>,
}

/// The result of `convert`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Conversion {
    pub from: Object,
    pub to: Object,
    pub amount: Option<Decimal>,
    pub converted_amount: Option<Decimal>,
    pub rate: Option<Decimal>,
}

/// A supported currency and its rate per USD.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Currency {
    #[serde(deserialize_with = "nullable")]
    pub code: String,
    pub rate_per_usd: Option<Decimal>,
}

/// A group of coins, such as `defi`, with its totals.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Sector {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    #[serde(deserialize_with = "nullable")]
    pub name: String,
    pub coins: u32,
    pub market_cap: Option<f64>,
    pub volume_24h: Option<f64>,
    pub change_24h: Option<f64>,
}

/// An entry of the exchange directory.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Exchange {
    #[serde(deserialize_with = "nullable")]
    pub id: String,
    #[serde(deserialize_with = "nullable")]
    pub name: String,
    pub name_id: Option<String>,
    pub volume_usd: Option<Decimal>,
    pub active_pairs: u32,
    pub url: Option<String>,
    pub country: Option<String>,
}

/// The total market cap and volume, dominance and 24-hour changes.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct GlobalMarket {
    pub coins_count: u64,
    pub active_markets: u64,
    pub total_mcap: Option<Decimal>,
    pub total_volume: Option<Decimal>,
    /// Bitcoin dominance, in percent.
    pub btc_d: Option<Decimal>,
    /// Ethereum dominance, in percent.
    pub eth_d: Option<Decimal>,
    pub mcap_change: Option<Decimal>,
    pub volume_change: Option<Decimal>,
    pub avg_change_percent: Option<Decimal>,
    pub volume_ath: Option<Decimal>,
    pub mcap_ath: Option<Decimal>,
}

/// The Crypto Fear & Greed Index, 0 to 100.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct FearAndGreed {
    pub value: u8,
    #[serde(deserialize_with = "nullable")]
    pub classification: String,
    pub observed_at: Option<String>,
}

/// The biggest winners and losers.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Movers {
    pub winners: Vec<Quote>,
    pub losers: Vec<Quote>,
}

/// A coin matching the screener filters.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct ScreenerRow {
    #[serde(flatten)]
    pub quote: Quote,
    pub volume_change_24h: Option<Decimal>,
    #[serde(deserialize_with = "nullable")]
    pub sector_ids: Vec<String>,
    pub rsi_14: Option<f64>,
    pub rating: Option<String>,
    pub technical_updated_at: Option<i64>,
}
