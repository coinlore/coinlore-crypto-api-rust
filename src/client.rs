use std::error::Error as StdError;
use std::fmt::Write as _;
use std::time::Duration;

use serde::de::DeserializeOwned;

use crate::error::{ApiError, Error, Result};
use crate::options::*;
use crate::types::*;

/// This crate's version, sent in the `User-Agent` header.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The official API host.
pub const DEFAULT_BASE_URL: &str = "https://api.coinlore.net";

/// Client for the CoinLore cryptocurrency API v2.
///
/// Cloning is cheap and clones share one connection pool, so create one client and
/// share it.
///
/// ```no_run
/// # async fn run() -> coinlore_crypto_api::Result<()> {
/// let client = coinlore_crypto_api::Client::new();
/// let ticker = client.ticker(&["90"], &Default::default()).await?;
/// println!("{:?}", ticker.data[0].price_usd);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct Client {
    base_url: String,
    timeout: Duration,
    max_retries: u32,
    retry_backoff: Duration,
    api_key: Option<String>,
    user_agent: String,
    http: reqwest::Client,
}

impl Default for Client {
    fn default() -> Self {
        Client::new()
    }
}

/// Builds a [`Client`] with custom settings.
#[derive(Clone, Debug)]
pub struct ClientBuilder {
    base_url: String,
    timeout: Duration,
    max_retries: u32,
    retry_backoff: Duration,
    api_key: Option<String>,
    user_agent: Option<String>,
    http: Option<reqwest::Client>,
}

impl ClientBuilder {
    /// The API host, without `/api/v2`. Default [`DEFAULT_BASE_URL`]. Change it only to
    /// route requests through your own proxy or mirror.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_owned();
        self
    }

    /// How long each attempt may take. Default 10 seconds.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Extra attempts after a network error or an HTTP 429, 502, 503 or 504 response.
    /// Default 2; 0 disables retries.
    pub fn max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// The first retry wait, doubled for each later attempt, up to 8 seconds, with
    /// jitter. Default 500 ms. A `Retry-After` header takes precedence, up to 30 seconds.
    pub fn retry_backoff(mut self, backoff: Duration) -> Self {
        self.retry_backoff = backoff;
        self
    }

    /// An optional key, sent as `X-API-Key`. The public API needs none.
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Text added to the `User-Agent` header, such as your app's name.
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = Some(user_agent.into());
        self
    }

    /// The HTTP client, such as one with a proxy. Its own timeout and user agent are
    /// replaced per request by this client's settings.
    pub fn http_client(mut self, http: reqwest::Client) -> Self {
        self.http = Some(http);
        self
    }

    /// Builds the client.
    pub fn build(self) -> Client {
        let agent = format!("coinlore-crypto-api-rust/{VERSION}");
        Client {
            base_url: self.base_url,
            timeout: self.timeout,
            max_retries: self.max_retries,
            retry_backoff: self.retry_backoff,
            api_key: self.api_key.filter(|key| !key.is_empty()),
            user_agent: match self.user_agent.filter(|text| !text.is_empty()) {
                Some(text) => format!("{agent} {text}"),
                None => agent,
            },
            http: self.http.unwrap_or_default(),
        }
    }
}

impl Client {
    /// A client with the default settings.
    pub fn new() -> Client {
        Client::builder().build()
    }

    /// A builder for custom settings.
    pub fn builder() -> ClientBuilder {
        ClientBuilder {
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: Duration::from_secs(10),
            max_retries: 2,
            retry_backoff: Duration::from_millis(500),
            api_key: None,
            user_agent: None,
            http: None,
        }
    }

    // ------------------------------------------------------------------ coins and quotes

    /// Prices for up to 100 coins by ID, slug or symbol. `data` is keyed by each
    /// identifier as given. Unknown identifiers are listed in `meta.not_found`.
    pub async fn price(
        &self,
        ids: &[&str],
        options: &PriceOptions,
    ) -> Result<Response<std::collections::BTreeMap<String, PriceEntry>, PriceMeta>> {
        let params = Params::new()
            .list("ids", ids)
            .list("vs", &options.vs)
            .list("include", &options.include);
        self.get("price", &params.0).await
    }

    /// Coins matching a name, symbol, slug or token contract address, best match first (up to 20).
    pub async fn search(
        &self,
        query: &str,
        options: &SearchOptions,
    ) -> Result<Response<Vec<SearchResult>>> {
        let params = Params::new().set("q", query).set(
            "include",
            if options.include_market { "market" } else { "" },
        );
        self.get("search", &params.0).await
    }

    /// The asset directory.
    pub async fn assets(&self) -> Result<Response<Vec<Asset>>> {
        self.get("assets", &[]).await
    }

    /// Quotes for up to 100 coin IDs, in request order.
    pub async fn ticker(
        &self,
        ids: &[&str],
        options: &TickerOptions,
    ) -> Result<Response<Vec<Quote>, QuoteMeta>> {
        let params = Params::new()
            .list("id", ids)
            .opt("currency", options.currency.as_deref())
            .list("currencies", &options.currencies);
        self.get("ticker", &params.0).await
    }

    /// One page of quotes for all coins, by rank. `meta.next_start` is the next page's
    /// start, or `None` at the end.
    pub async fn tickers(
        &self,
        options: &TickersOptions,
    ) -> Result<Response<Vec<Quote>, QuoteMeta>> {
        let params = Params::new()
            .num("start", options.start.unwrap_or(0))
            .num("limit", options.limit.unwrap_or(100))
            .opt("currency", options.currency.as_deref())
            .list("currencies", &options.currencies);
        self.get("tickers", &params.0).await
    }

    /// Every coin's quote, fetching pages of `options.limit` (default 100) as needed.
    ///
    /// ```no_run
    /// # async fn run(client: coinlore_crypto_api::Client) -> coinlore_crypto_api::Result<()> {
    /// let mut quotes = client.iter_tickers(Default::default());
    /// while let Some(quote) = quotes.next().await? {
    ///     println!("{} {:?}", quote.symbol, quote.price_usd);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn iter_tickers(&self, options: TickersOptions) -> Pages<Quote> {
        let client = self.clone();
        Pages::new(move |start| {
            let client = client.clone();
            let options = TickersOptions {
                start: Some(start),
                ..options.clone()
            };
            Box::pin(async move {
                let page = client.tickers(&options).await?;
                Ok((page.data, next_start(&page.meta)))
            })
        })
    }

    /// Coin details, links, supply, price milestones, sectors and contracts.
    pub async fn coin_info(&self, coin_id: &str) -> Result<Response<CoinInfo>> {
        self.get("coin/info", &[("id", coin_id.to_owned())]).await
    }

    /// Daily USD candles, newest first.
    pub async fn ohlcv(
        &self,
        coin_id: &str,
        options: &OhlcvOptions,
    ) -> Result<Response<Vec<Candle>>> {
        let params = Params::new()
            .set("coin", coin_id)
            .opt_num("limit", options.limit);
        self.get("coin/ohlcv", &params.0).await
    }

    /// USD prices over the last 24 hours, oldest first.
    pub async fn history(
        &self,
        coin_id: &str,
        options: &HistoryOptions,
    ) -> Result<Response<Vec<PricePoint>>> {
        let params = Params::new()
            .set("id", coin_id)
            .opt("interval", options.interval.as_deref())
            .opt_num("limit", options.limit);
        self.get("coin/history", &params.0).await
    }

    /// Chart-ready USD price series for up to 20 coins.
    pub async fn sparklines(
        &self,
        ids: &[&str],
        options: &SparklinesOptions,
    ) -> Result<Sparklines> {
        let params = Params::new()
            .list("ids", ids)
            .opt("period", options.period.as_deref());
        self.get("sparklines", &params.0).await
    }

    /// Up to 50 markets for a coin, highest USD volume first.
    pub async fn markets(&self, coin_id: &str) -> Result<Response<Vec<Market>>> {
        self.get("coin/markets", &[("id", coin_id.to_owned())])
            .await
    }

    /// The daily technical rating, signal counts and indicators. Fails with
    /// [`ErrorKind::NotFound`](crate::ErrorKind::NotFound) and code
    /// `technicals_not_available` when the coin has no current data.
    pub async fn technicals(&self, coin_id: &str) -> Result<Response<Technicals>> {
        self.get_wrapped("coin/technicals", &[("id", coin_id.to_owned())])
            .await
    }

    /// Model price projections: tomorrow, 7 days and coming years. They are model output,
    /// not guaranteed prices. Fails with [`ErrorKind::NotFound`](crate::ErrorKind::NotFound)
    /// and code `forecast_not_available` when the coin has none.
    pub async fn forecast(&self, coin_id: &str) -> Result<Response<Forecast, ForecastMeta>> {
        self.get("coin/forecast", &[("id", coin_id.to_owned())])
            .await
    }

    /// Liquidity rating, active exchange and pair counts, and data quality.
    pub async fn liquidity(&self, coin_id: &str) -> Result<Response<Liquidity, LiquidityMeta>> {
        self.get("coin/liquidity", &[("id", coin_id.to_owned())])
            .await
    }

    /// 7d, 30d, 90d, 1y and YTD returns, ATH drawdown and 30-day volatility.
    pub async fn performance(&self, coin_id: &str) -> Result<Response<Performance>> {
        self.get_wrapped("performance", &[("id", coin_id.to_owned())])
            .await
    }

    /// Reddit and Twitter statistics.
    pub async fn social_stats(&self, coin_id: &str) -> Result<Response<Object>> {
        self.get("coin/social_stats", &[("id", coin_id.to_owned())])
            .await
    }

    /// Compare 2 to 5 coins: returns, volatility, drawdown, correlation and a normalized chart.
    pub async fn compare(
        &self,
        ids: &[&str],
        options: &CompareOptions,
    ) -> Result<Response<Object>> {
        let params = Params::new().list("ids", ids).opt_num("days", options.days);
        self.get("compare", &params.0).await
    }

    // ------------------------------------------------------------------ currencies

    /// Supported currency codes and their rates per USD.
    pub async fn currencies(&self) -> Result<Response<Vec<Currency>>> {
        self.get("currencies", &[]).await
    }

    /// Converts an amount of a coin to another coin or a fiat currency. `from` is a coin ID
    /// or slug; `to` is a coin ID, slug or currency code; `amount` is a decimal string
    /// such as `"0.25"`, or `None` for 1.
    pub async fn convert(
        &self,
        from: &str,
        to: &str,
        amount: Option<&str>,
    ) -> Result<Response<Conversion>> {
        let params = Params::new()
            .set("from", from)
            .set("to", to)
            .opt("amount", amount);
        self.get("convert", &params.0).await
    }

    // ------------------------------------------------------------------ sectors

    /// Every sector with its member count, market cap, volume and change.
    pub async fn sectors(&self) -> Result<Response<Vec<Sector>>> {
        self.get("sectors", &[]).await
    }

    /// One page of a sector's member quotes, by market cap.
    pub async fn sector(
        &self,
        sector_id: &str,
        options: &PageOptions,
    ) -> Result<Response<Vec<Quote>, QuoteMeta>> {
        let params = Params::new()
            .set("id", sector_id)
            .num("start", options.start.unwrap_or(0))
            .num("limit", options.limit.unwrap_or(100));
        self.get("sector", &params.0).await
    }

    /// Every member quote of a sector, fetching pages as needed.
    pub fn iter_sector(&self, sector_id: &str, options: PageOptions) -> Pages<Quote> {
        let client = self.clone();
        let sector_id = sector_id.to_owned();
        Pages::new(move |start| {
            let client = client.clone();
            let sector_id = sector_id.clone();
            let options = PageOptions {
                start: Some(start),
                ..options.clone()
            };
            Box::pin(async move {
                let page = client.sector(&sector_id, &options).await?;
                Ok((page.data, next_start(&page.meta)))
            })
        })
    }

    // ------------------------------------------------------------------ exchanges

    /// The exchange directory.
    pub async fn exchanges(&self) -> Result<Response<Vec<Exchange>>> {
        self.get("exchanges", &[]).await
    }

    /// Exchange details and up to 100 trading pairs.
    pub async fn exchange(&self, exchange_id: &str) -> Result<Response<Object>> {
        self.get("exchange", &[("id", exchange_id.to_owned())])
            .await
    }

    // ------------------------------------------------------------------ market overview

    /// Total market cap and volume, dominance and 24-hour changes.
    pub async fn global_market(&self) -> Result<Response<GlobalMarket>> {
        self.get("global", &[]).await
    }

    /// The Crypto Fear & Greed Index (0-100) from alternative.me.
    pub async fn fear_and_greed(&self) -> Result<Response<FearAndGreed>> {
        self.get("fear-and-greed", &[]).await
    }

    /// Up to 20 biggest winners and losers.
    pub async fn movers(&self, options: &MoversOptions) -> Result<Response<Movers>> {
        let params = Params::new().opt("sort", options.sort.as_deref());
        self.get("movers", &params.0).await
    }

    /// Coins matching every given filter. Bounds are inclusive.
    pub async fn screener(
        &self,
        options: &ScreenerOptions,
    ) -> Result<Response<Vec<ScreenerRow>, QuoteMeta>> {
        let params = Params::new()
            .opt_float("min_rsi", options.min_rsi)
            .opt_float("max_rsi", options.max_rsi)
            .opt_float("min_volume", options.min_volume)
            .opt_float("min_market_cap", options.min_market_cap)
            .opt("category", options.category.as_deref())
            .opt("rating", options.rating.as_deref())
            .opt("sort", options.sort.as_deref())
            .opt("order", options.order.as_deref())
            .num("start", options.start.unwrap_or(0))
            .num("limit", options.limit.unwrap_or(20));
        self.get("screener", &params.0).await
    }

    /// Every coin matching the filters, fetching pages of `options.limit` (default 100).
    pub fn iter_screener(&self, options: ScreenerOptions) -> Pages<ScreenerRow> {
        let client = self.clone();
        let limit = options.limit.unwrap_or(100);
        Pages::new(move |start| {
            let client = client.clone();
            let options = ScreenerOptions {
                start: Some(start),
                limit: Some(limit),
                ..options.clone()
            };
            Box::pin(async move {
                let page = client.screener(&options).await?;
                Ok((page.data, next_start(&page.meta)))
            })
        })
    }

    // ------------------------------------------------------------------ raw access

    /// Calls any v2 route and decodes its JSON. `path` is relative to `/api/v2/`, such as
    /// `coin/info`. Use it for routes added after this release.
    pub async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, String)],
    ) -> Result<T> {
        let body = self.request(path, params).await?;
        decode(path, &body)
    }

    /// Calls a route as CSV. Supported by `price`, `tickers`, `coin/ohlcv` and `coin/history`.
    pub async fn get_csv(&self, path: &str, params: &[(&str, String)]) -> Result<String> {
        let mut params: Vec<(&str, String)> = params
            .iter()
            .filter(|(key, _)| *key != "format")
            .cloned()
            .collect();
        params.push(("format", "csv".to_owned()));
        let body = self.request(path, &params).await?;
        Ok(String::from_utf8_lossy(&body).into_owned())
    }

    /// The full URL for a route and parameters.
    pub fn url(&self, path: &str, params: &[(&str, String)]) -> String {
        let mut url = format!("{}/api/v2/{}/", self.base_url, path.trim_matches('/'));
        for (index, (key, value)) in params.iter().enumerate() {
            url.push(if index == 0 { '?' } else { '&' });
            url.push_str(&encode(key));
            url.push('=');
            url.push_str(&encode(value));
        }
        url
    }

    // /coin/technicals/ and /performance/ return their fields at the top level, unlike
    // every other v2 route. Wrap them in the same Response shape, and keep working if the
    // API starts wrapping them itself.
    async fn get_wrapped<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, String)],
    ) -> Result<Response<T>> {
        let body = self.request(path, params).await?;
        let value: serde_json::Value = decode(path, &body)?;
        let wrapped = if value.get("data").is_some() {
            value
        } else {
            serde_json::json!({ "data": value })
        };
        serde_json::from_value(wrapped).map_err(|source| Error::Decode {
            path: path.to_owned(),
            source,
        })
    }

    async fn request(&self, path: &str, params: &[(&str, String)]) -> Result<Vec<u8>> {
        let url = self.url(path, params);
        let mut attempt = 0;
        loop {
            let mut request = self
                .http
                .get(&url)
                .timeout(self.timeout)
                .header(reqwest::header::ACCEPT, "application/json, text/csv")
                .header(reqwest::header::USER_AGENT, &self.user_agent);
            if let Some(key) = &self.api_key {
                request = request.header("X-API-Key", key);
            }

            let outcome = match request.send().await {
                Ok(response) => {
                    let status = response.status().as_u16();
                    let retry_after = response
                        .headers()
                        .get(reqwest::header::RETRY_AFTER)
                        .and_then(|value| value.to_str().ok())
                        .map(str::to_owned);
                    response
                        .bytes()
                        .await
                        .map(|body| (status, retry_after, body.to_vec()))
                }
                Err(error) => Err(error),
            };

            match outcome {
                Err(error) => {
                    if attempt < self.max_retries && !is_certificate_error(&error) {
                        tokio::time::sleep(retry_delay(attempt, None, self.retry_backoff)).await;
                        attempt += 1;
                        continue;
                    }
                    let timed_out = error.is_timeout();
                    let source: Box<dyn StdError + Send + Sync> = if timed_out {
                        format!("no response within {:?}", self.timeout).into()
                    } else {
                        Box::new(error)
                    };
                    return Err(Error::Connection {
                        url,
                        timed_out,
                        source,
                    });
                }
                Ok((status, _, body)) if (200..300).contains(&status) => return Ok(body),
                Ok((status, retry_after, _))
                    if is_retryable(status) && attempt < self.max_retries =>
                {
                    tokio::time::sleep(retry_delay(
                        attempt,
                        retry_after.as_deref(),
                        self.retry_backoff,
                    ))
                    .await;
                    attempt += 1;
                }
                Ok((status, _, body)) => return Err(Error::Api(api_error(status, body))),
            }
        }
    }
}

/// Paged results, fetched as you go. Call [`Pages::next`] until it returns `None`.
pub struct Pages<T> {
    fetch: Box<dyn FnMut(u32) -> PageFuture<T> + Send>,
    buffer: std::collections::VecDeque<T>,
    next_start: Option<u32>,
}

type PageFuture<T> =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<(Vec<T>, Option<u32>)>> + Send>>;

impl<T> Pages<T> {
    fn new(fetch: impl FnMut(u32) -> PageFuture<T> + Send + 'static) -> Self {
        Pages {
            fetch: Box::new(fetch),
            buffer: Default::default(),
            next_start: Some(0),
        }
    }

    /// The next item, fetching the next page when needed, or `None` at the end.
    pub async fn next(&mut self) -> Result<Option<T>> {
        loop {
            if let Some(item) = self.buffer.pop_front() {
                return Ok(Some(item));
            }
            let Some(start) = self.next_start else {
                return Ok(None);
            };
            let (rows, next) = (self.fetch)(start)
                .await
                .inspect_err(|_| self.next_start = None)?;
            self.buffer.extend(rows);
            // Stop at the end, and guard against a page that would not move forward.
            self.next_start = next.filter(|&next| next > start);
        }
    }

    /// Every remaining item.
    pub async fn collect(mut self) -> Result<Vec<T>> {
        let mut items = Vec::new();
        while let Some(item) = self.next().await? {
            items.push(item);
        }
        Ok(items)
    }
}

fn next_start(meta: &QuoteMeta) -> Option<u32> {
    meta.next_start.and_then(|next| u32::try_from(next).ok())
}

/// Query parameters, leaving out empty values.
struct Params(Vec<(&'static str, String)>);

impl Params {
    fn new() -> Self {
        Params(Vec::new())
    }

    fn set(mut self, key: &'static str, value: &str) -> Self {
        if !value.is_empty() {
            self.0.push((key, value.to_owned()));
        }
        self
    }

    fn opt(self, key: &'static str, value: Option<&str>) -> Self {
        self.set(key, value.unwrap_or(""))
    }

    fn list<S: AsRef<str>>(self, key: &'static str, values: &[S]) -> Self {
        let joined = values
            .iter()
            .map(AsRef::as_ref)
            .collect::<Vec<_>>()
            .join(",");
        self.set(key, &joined)
    }

    fn num(self, key: &'static str, value: u32) -> Self {
        self.set(key, &value.to_string())
    }

    fn opt_num(self, key: &'static str, value: Option<u32>) -> Self {
        match value {
            Some(value) => self.num(key, value),
            None => self,
        }
    }

    // f64's Display never uses an exponent, which the API would reject.
    fn opt_float(self, key: &'static str, value: Option<f64>) -> Self {
        match value.filter(|value| value.is_finite()) {
            Some(value) => self.set(key, &value.to_string()),
            None => self,
        }
    }
}

/// Percent-encodes a query component, keeping commas readable as list separators.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b',' => {
                out.push(byte as char)
            }
            _ => {
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out
}

fn decode<T: DeserializeOwned>(path: &str, body: &[u8]) -> Result<T> {
    serde_json::from_slice(body).map_err(|source| Error::Decode {
        path: path.to_owned(),
        source,
    })
}

fn is_retryable(status: u16) -> bool {
    matches!(status, 429 | 502 | 503 | 504)
}

fn api_error(status: u16, body: Vec<u8>) -> ApiError {
    let body = String::from_utf8_lossy(&body).into_owned();
    // A non-JSON body, such as a proxy's error page, leaves only the status.
    let error = serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|value| value.get("error").cloned());
    let field = |name: &str| {
        error
            .as_ref()
            .and_then(|error| error.get(name))
            .and_then(|value| value.as_str())
            .map(str::to_owned)
    };
    ApiError {
        status,
        code: field("code"),
        message: field("message").unwrap_or_else(|| format!("HTTP {status}")),
        body,
    }
}

/// TLS certificate failures, which retrying will not fix.
fn is_certificate_error(error: &reqwest::Error) -> bool {
    let mut source: Option<&dyn StdError> = Some(error);
    while let Some(current) = source {
        if current
            .to_string()
            .to_ascii_lowercase()
            .contains("certificate")
        {
            return true;
        }
        source = current.source();
    }
    false
}

pub(crate) fn retry_delay(attempt: u32, retry_after: Option<&str>, backoff: Duration) -> Duration {
    if let Some(seconds) = retry_after
        .and_then(|text| text.trim().parse::<f64>().ok())
        .filter(|s| s.is_finite())
    {
        return Duration::from_secs_f64(seconds.clamp(0.0, 30.0));
    }
    let base = backoff
        .saturating_mul(1 << attempt.min(16))
        .min(Duration::from_secs(8));
    base.mul_f64(0.5 + jitter() / 2.0)
}

// A value in [0, 1) without a random-number dependency: the clock's sub-second noise.
fn jitter() -> f64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.subsec_nanos())
        .unwrap_or(0);
    f64::from(nanos % 1000) / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_delay_follows_retry_after_within_limits() {
        let backoff = Duration::from_millis(500);
        assert_eq!(retry_delay(0, Some("3"), backoff), Duration::from_secs(3));
        assert_eq!(
            retry_delay(0, Some("120"), backoff),
            Duration::from_secs(30)
        );
        assert_eq!(retry_delay(0, Some("-5"), backoff), Duration::ZERO);
    }

    #[test]
    fn retry_delay_backs_off_with_jitter() {
        let backoff = Duration::from_millis(500);
        for (attempt, base) in [(0, 500), (1, 1000), (2, 2000), (6, 8000)] {
            let delay = retry_delay(attempt, Some("not a number"), backoff);
            let base = Duration::from_millis(base);
            assert!(
                delay >= base / 2 && delay <= base,
                "attempt {attempt}: {delay:?}"
            );
        }
    }

    #[test]
    fn encodes_query_values() {
        assert_eq!(encode("90,80"), "90,80");
        assert_eq!(encode("a b&c=d/é"), "a%20b%26c%3Dd%2F%C3%A9");
    }

    #[test]
    fn floats_have_no_exponent() {
        let params = Params::new()
            .opt_float("a", Some(1e21))
            .opt_float("b", Some(0.0000001))
            .opt_float("c", Some(f64::NAN));
        assert_eq!(
            params.0,
            vec![
                ("a", "1000000000000000000000".to_owned()),
                ("b", "0.0000001".to_owned())
            ]
        );
    }
}
