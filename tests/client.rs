use std::time::Duration;

use coinlore_crypto_api::*;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

fn json(status: u16, body: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_raw(body.to_owned(), "application/json")
}

fn api_error(status: u16, code: &str) -> ResponseTemplate {
    json(
        status,
        &format!(r#"{{"error":{{"code":"{code}","message":"Nope."}}}}"#),
    )
}

async fn server() -> (MockServer, Client) {
    let server = MockServer::start().await;
    let client = Client::builder()
        .base_url(server.uri())
        .retry_backoff(Duration::from_millis(1))
        .build();
    (server, client)
}

/// Answers the next request on `route` with `response`, once.
async fn once(server: &MockServer, route: &str, response: ResponseTemplate) {
    Mock::given(method("GET"))
        .and(path(format!("/api/v2/{route}/")))
        .respond_with(response)
        .up_to_n_times(1)
        .mount(server)
        .await;
}

async fn requests(server: &MockServer) -> Vec<Request> {
    server.received_requests().await.unwrap_or_default()
}

fn query(request: &Request) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = request.url.query_pairs().into_owned().collect();
    pairs.sort();
    pairs
}

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = items
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    pairs.sort();
    pairs
}

// ------------------------------------------------------------------ requests

#[tokio::test]
async fn ticker_url_and_decoding() {
    let (server, client) = server().await;
    once(&server, "ticker", json(200, r#"{"data":[{"id":"90","symbol":"BTC","name":null,"rank":1,"price_usd":"48277.551052632","max_supply":null,"prices":{"EUR":"44000.1"}}],"meta":{"synced_at":"2026-12-08T10:00:00Z"}}"#)).await;
    let options = TickerOptions {
        currencies: vec!["EUR".into(), "GBP".into()],
        ..Default::default()
    };
    let response = client.ticker(&["90", "80"], &options).await.unwrap();

    let request = &requests(&server).await[0];
    assert_eq!(request.url.query(), Some("id=90,80&currencies=EUR,GBP"));
    let quote = &response.data[0];
    assert_eq!(quote.id, "90");
    assert_eq!(quote.name, "");
    assert_eq!(quote.rank, Some(1));
    assert_eq!(
        quote.price_usd.as_ref().unwrap().as_str(),
        "48277.551052632"
    );
    assert!(quote.max_supply.is_none());
    assert_eq!(
        quote.prices.as_ref().unwrap()["EUR"]
            .as_ref()
            .unwrap()
            .as_str(),
        "44000.1"
    );
    assert_eq!(
        response.meta.synced_at.as_deref(),
        Some("2026-12-08T10:00:00Z")
    );
}

#[tokio::test]
async fn routes_and_parameters() {
    let (server, client) = server().await;
    let list = || json(200, r#"{"data":[]}"#);
    let object = || json(200, r#"{"data":{}}"#);

    once(&server, "price", object()).await;
    client
        .price(
            &["btc", "eth"],
            &PriceOptions {
                vs: vec!["usd".into(), "eur".into()],
                include: vec!["market_cap".into()],
            },
        )
        .await
        .unwrap();
    once(&server, "search", list()).await;
    client
        .search(
            "bitcoin",
            &SearchOptions {
                include_market: true,
            },
        )
        .await
        .unwrap();
    once(&server, "tickers", list()).await;
    client
        .tickers(&TickersOptions {
            start: Some(100),
            limit: Some(50),
            currency: Some("EUR".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    once(&server, "tickers", list()).await;
    client.tickers(&Default::default()).await.unwrap();
    once(&server, "coin/info", object()).await;
    client.coin_info("90").await.unwrap();
    once(&server, "coin/ohlcv", list()).await;
    client
        .ohlcv("90", &OhlcvOptions { limit: Some(30) })
        .await
        .unwrap();
    once(&server, "coin/history", list()).await;
    client
        .history(
            "90",
            &HistoryOptions {
                interval: Some("30m".into()),
                limit: Some(10),
            },
        )
        .await
        .unwrap();
    once(&server, "compare", object()).await;
    client
        .compare(&["90", "ethereum"], &CompareOptions { days: Some(30) })
        .await
        .unwrap();
    once(&server, "convert", object()).await;
    client.convert("bitcoin", "EUR", Some("0.5")).await.unwrap();
    once(&server, "sector", list()).await;
    client
        .sector(
            "defi",
            &PageOptions {
                start: Some(100),
                limit: Some(50),
            },
        )
        .await
        .unwrap();
    once(&server, "movers", object()).await;
    client
        .movers(&MoversOptions {
            sort: Some("7d".into()),
        })
        .await
        .unwrap();
    once(&server, "screener", list()).await;
    client
        .screener(&ScreenerOptions {
            max_rsi: Some(30.0),
            rating: Some("bullish".into()),
            ..Default::default()
        })
        .await
        .unwrap();

    let expected = [
        (
            "/api/v2/price/",
            pairs(&[
                ("ids", "btc,eth"),
                ("vs", "usd,eur"),
                ("include", "market_cap"),
            ]),
        ),
        (
            "/api/v2/search/",
            pairs(&[("q", "bitcoin"), ("include", "market")]),
        ),
        (
            "/api/v2/tickers/",
            pairs(&[("start", "100"), ("limit", "50"), ("currency", "EUR")]),
        ),
        (
            "/api/v2/tickers/",
            pairs(&[("start", "0"), ("limit", "100")]),
        ),
        ("/api/v2/coin/info/", pairs(&[("id", "90")])),
        (
            "/api/v2/coin/ohlcv/",
            pairs(&[("coin", "90"), ("limit", "30")]),
        ),
        (
            "/api/v2/coin/history/",
            pairs(&[("id", "90"), ("interval", "30m"), ("limit", "10")]),
        ),
        (
            "/api/v2/compare/",
            pairs(&[("ids", "90,ethereum"), ("days", "30")]),
        ),
        (
            "/api/v2/convert/",
            pairs(&[("from", "bitcoin"), ("to", "EUR"), ("amount", "0.5")]),
        ),
        (
            "/api/v2/sector/",
            pairs(&[("id", "defi"), ("start", "100"), ("limit", "50")]),
        ),
        ("/api/v2/movers/", pairs(&[("sort", "7d")])),
        (
            "/api/v2/screener/",
            pairs(&[
                ("max_rsi", "30"),
                ("rating", "bullish"),
                ("start", "0"),
                ("limit", "20"),
            ]),
        ),
    ];
    let received = requests(&server).await;
    assert_eq!(received.len(), expected.len());
    for (request, (route, params)) in received.iter().zip(expected) {
        assert_eq!(request.url.path(), route);
        assert_eq!(query(request), params, "{route}");
    }
}

#[tokio::test]
async fn simple_routes() {
    let (server, client) = server().await;
    let list = r#"{"data":[]}"#;
    let object = r#"{"data":{}}"#;
    for (route, body) in [
        ("assets", list),
        ("coin/markets", list),
        ("coin/forecast", object),
        ("coin/liquidity", object),
        ("coin/social_stats", object),
        ("currencies", list),
        ("sectors", list),
        ("exchanges", list),
        ("exchange", object),
        ("global", object),
        ("fear-and-greed", object),
    ] {
        once(&server, route, json(200, body)).await;
    }
    client.assets().await.unwrap();
    client.markets("90").await.unwrap();
    client.forecast("90").await.unwrap();
    client.liquidity("90").await.unwrap();
    client.social_stats("90").await.unwrap();
    client.currencies().await.unwrap();
    client.sectors().await.unwrap();
    client.exchanges().await.unwrap();
    client.exchange("5").await.unwrap();
    client.global_market().await.unwrap();
    client.fear_and_greed().await.unwrap();
    assert_eq!(requests(&server).await.len(), 11);
}

#[tokio::test]
async fn sparklines() {
    let (server, client) = server().await;
    once(&server, "sparklines", json(200, r#"{"period":"30d","interval_seconds":3600,"start_at":1,"currency":"USD","data":{"bitcoin":{"id":"90","prices":[1.5,null]}}}"#)).await;
    let response = client
        .sparklines(
            &["bitcoin", "80"],
            &SparklinesOptions {
                period: Some("30d".into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(
        query(&requests(&server).await[0]),
        pairs(&[("ids", "bitcoin,80"), ("period", "30d")])
    );
    assert_eq!(response.period.as_deref(), Some("30d"));
    assert_eq!(response.data["bitcoin"].prices, vec![Some(1.5), None]);
}

#[tokio::test]
async fn wraps_the_two_unwrapped_routes() {
    let (server, client) = server().await;
    once(&server, "coin/technicals", json(200, r#"{"id":"90","rating":"sell","signals":{"bullish":1,"neutral":2,"bearish":3},"indicators":{"rsi_14":41.5,"macd":null}}"#)).await;
    once(
        &server,
        "performance",
        json(200, r#"{"data":{"id":"90","returns":{"7d":1.25}}}"#),
    )
    .await;
    let technicals = client.technicals("90").await.unwrap().data;
    assert_eq!(technicals.rating, "sell");
    assert_eq!(technicals.signals.bearish, 3);
    assert_eq!(technicals.indicators["rsi_14"], Some(41.5));
    assert_eq!(technicals.indicators["macd"], None);
    let performance = client.performance("90").await.unwrap().data;
    assert_eq!(performance.returns["7d"], Some(1.25));
}

#[tokio::test]
async fn sends_headers() {
    let server = MockServer::start().await;
    let client = Client::builder()
        .base_url(server.uri())
        .user_agent("my-bot/2")
        .api_key("secret")
        .build();
    once(&server, "global", json(200, r#"{"data":{}}"#)).await;
    client.global_market().await.unwrap();
    let request = &requests(&server).await[0];
    assert_eq!(
        request.headers["user-agent"],
        format!("coinlore-crypto-api-rust/{VERSION} my-bot/2").as_str()
    );
    assert_eq!(request.headers["x-api-key"], "secret");
}

#[tokio::test]
async fn csv_and_raw_get() {
    let (server, client) = server().await;
    once(
        &server,
        "coin/ohlcv",
        ResponseTemplate::new(200).set_body_string("time,open\r\n"),
    )
    .await;
    once(&server, "coin/info", json(200, r#"{"data":{"id":"90"}}"#)).await;
    let csv = client
        .get_csv(
            "coin/ohlcv",
            &[("coin", "90".into()), ("limit", "2".into())],
        )
        .await
        .unwrap();
    assert_eq!(csv, "time,open\r\n");
    assert_eq!(
        query(&requests(&server).await[0]),
        pairs(&[("coin", "90"), ("limit", "2"), ("format", "csv")])
    );
    let raw: Response<Object> = client
        .get("coin/info", &[("id", "90".into())])
        .await
        .unwrap();
    assert_eq!(raw.data["id"], "90");
}

#[test]
fn defaults() {
    let client = Client::new();
    assert_eq!(
        client.url("coin/info", &[("id", "90".into())]),
        "https://api.coinlore.net/api/v2/coin/info/?id=90"
    );
}

#[test]
fn decimal() {
    let values: Vec<Option<Decimal>> =
        serde_json::from_str(r#"["1.50", 2.5e-7, null, 7]"#).unwrap();
    assert_eq!(values[0].as_ref().unwrap().as_str(), "1.50");
    assert_eq!(values[0].as_ref().unwrap().to_f64(), Some(1.5));
    assert_eq!(values[1].as_ref().unwrap().to_f64(), Some(2.5e-7));
    assert!(values[2].is_none());
    assert_eq!(values[3].as_ref().unwrap().as_str(), "7");
    assert_eq!(Decimal::from("n/a").to_f64(), None);
}

// ------------------------------------------------------------------ errors

#[tokio::test]
async fn error_kinds() {
    for (status, code, kind) in [
        (400, "invalid_parameter", ErrorKind::InvalidParameter),
        (404, "coin_not_found", ErrorKind::NotFound),
        (404, "forecast_not_available", ErrorKind::NotFound),
        (405, "method_not_allowed", ErrorKind::Other),
        (500, "internal_error", ErrorKind::Server),
    ] {
        let (server, client) = server().await;
        once(&server, "coin/info", api_error(status, code)).await;
        let error = client.coin_info("1").await.unwrap_err();
        let api = error.api().expect("an API error");
        assert_eq!(
            (api.status, api.code.as_deref(), error.kind()),
            (status, Some(code), Some(kind))
        );
        assert_eq!(error.to_string(), format!("{status} {code}: Nope."));
        assert_eq!(error.is_not_found(), status == 404);
    }
}

#[tokio::test]
async fn non_json_error_body() {
    let (server, client) = server().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(502).set_body_string("<html>Bad Gateway</html>"))
        .mount(&server)
        .await;
    let error = client.global_market().await.unwrap_err();
    assert_eq!(error.kind(), Some(ErrorKind::Server));
    assert_eq!(error.to_string(), "502: HTTP 502");
    assert!(error.api().unwrap().code.is_none());
}

#[tokio::test]
async fn invalid_json_on_success() {
    let (server, client) = server().await;
    once(
        &server,
        "global",
        ResponseTemplate::new(200).set_body_string("not json"),
    )
    .await;
    let error = client.global_market().await.unwrap_err();
    assert!(matches!(error, Error::Decode { .. }), "{error:?}");
}

// ------------------------------------------------------------------ retries

#[tokio::test]
async fn retries_then_succeeds() {
    let (server, client) = server().await;
    once(&server, "global", api_error(503, "data_unavailable")).await;
    once(&server, "global", ResponseTemplate::new(502)).await;
    once(
        &server,
        "global",
        json(200, r#"{"data":{"coins_count":5}}"#),
    )
    .await;
    assert_eq!(client.global_market().await.unwrap().data.coins_count, 5);
    assert_eq!(requests(&server).await.len(), 3);
}

#[tokio::test]
async fn gives_up_after_max_retries() {
    let (server, client) = server().await;
    Mock::given(method("GET"))
        .respond_with(api_error(503, "data_unavailable"))
        .mount(&server)
        .await;
    let error = client.global_market().await.unwrap_err();
    assert_eq!(error.kind(), Some(ErrorKind::DataUnavailable));
    assert_eq!(requests(&server).await.len(), 3);
}

#[tokio::test]
async fn follows_retry_after() {
    let (server, client) = server().await;
    once(
        &server,
        "global",
        api_error(429, "rate_limited").insert_header("Retry-After", "0"),
    )
    .await;
    once(&server, "global", json(200, r#"{"data":{}}"#)).await;
    client.global_market().await.unwrap();
    assert_eq!(requests(&server).await.len(), 2);
}

#[tokio::test]
async fn rate_limited_without_retries() {
    let server = MockServer::start().await;
    let client = Client::builder()
        .base_url(server.uri())
        .max_retries(0)
        .build();
    once(&server, "global", api_error(429, "rate_limited")).await;
    assert!(client.global_market().await.unwrap_err().is_rate_limited());
}

#[tokio::test]
async fn does_not_retry_client_errors() {
    let (server, client) = server().await;
    Mock::given(method("GET"))
        .respond_with(api_error(404, "coin_not_found"))
        .mount(&server)
        .await;
    assert!(
        client
            .ticker(&["999999"], &Default::default())
            .await
            .unwrap_err()
            .is_not_found()
    );
    assert_eq!(requests(&server).await.len(), 1);
}

#[tokio::test]
async fn retries_network_errors() {
    let address = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap()
    }; // nothing listens there now
    let client = Client::builder()
        .base_url(format!("http://{address}"))
        .retry_backoff(Duration::from_millis(1))
        .build();
    let error = client.global_market().await.unwrap_err();
    assert!(
        matches!(
            error,
            Error::Connection {
                timed_out: false,
                ..
            }
        ),
        "{error:?}"
    );
}

#[tokio::test]
async fn times_out() {
    let server = MockServer::start().await;
    let client = Client::builder()
        .base_url(server.uri())
        .timeout(Duration::from_millis(50))
        .max_retries(0)
        .build();
    once(
        &server,
        "global",
        json(200, r#"{"data":{}}"#).set_delay(Duration::from_secs(2)),
    )
    .await;
    let error = client.global_market().await.unwrap_err();
    assert!(error.is_timeout(), "{error:?}");
    assert!(
        error.to_string().contains("no response within 50ms"),
        "{error}"
    );
}

// ------------------------------------------------------------------ pagination

#[tokio::test]
async fn iter_tickers_follows_next_start() {
    let (server, client) = server().await;
    once(
        &server,
        "tickers",
        json(
            200,
            r#"{"data":[{"id":"1"},{"id":"2"}],"meta":{"next_start":2}}"#,
        ),
    )
    .await;
    once(
        &server,
        "tickers",
        json(200, r#"{"data":[{"id":"3"}],"meta":{"next_start":null}}"#),
    )
    .await;
    let quotes = client
        .iter_tickers(TickersOptions {
            limit: Some(2),
            ..Default::default()
        })
        .collect()
        .await
        .unwrap();
    let ids: Vec<&str> = quotes.iter().map(|quote| quote.id.as_str()).collect();
    assert_eq!(ids, ["1", "2", "3"]);
    assert_eq!(
        query(&requests(&server).await[1]),
        pairs(&[("start", "2"), ("limit", "2")])
    );
}

#[tokio::test]
async fn iteration_stops_on_errors() {
    let (server, client) = server().await;
    once(
        &server,
        "sector",
        json(200, r#"{"data":[{"id":"1"}],"meta":{"next_start":1}}"#),
    )
    .await;
    once(&server, "sector", api_error(404, "sector_not_found")).await;
    let mut pages = client.iter_sector("defi", Default::default());
    assert_eq!(pages.next().await.unwrap().unwrap().id, "1");
    assert!(pages.next().await.unwrap_err().is_not_found());
    assert!(pages.next().await.unwrap().is_none());
}

#[tokio::test]
async fn iter_screener_stops_when_next_start_does_not_advance() {
    let (server, client) = server().await;
    once(
        &server,
        "screener",
        json(
            200,
            r#"{"data":[{"id":"1","rsi_14":25.5,"sector_ids":null}],"meta":{"next_start":0}}"#,
        ),
    )
    .await;
    let rows = client
        .iter_screener(ScreenerOptions {
            max_rsi: Some(30.0),
            ..Default::default()
        })
        .collect()
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].quote.id, "1");
    assert_eq!(rows[0].rsi_14, Some(25.5));
    let received = requests(&server).await;
    assert_eq!(received.len(), 1);
    assert!(query(&received[0]).contains(&("limit".to_owned(), "100".to_owned())));
}

// ------------------------------------------------------------------ release

#[test]
fn version_matches_the_changelog() {
    let changelog =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/CHANGELOG.md")).unwrap();
    let top = changelog
        .lines()
        .find_map(|line| line.strip_prefix("## "))
        .unwrap();
    assert_eq!(top.split_whitespace().next(), Some(VERSION));
}
