//! Calls every method against the real API and decodes it into the typed responses.
//! Run with: COINLORE_LIVE=1 cargo test --test live

use coinlore_crypto_api::*;

fn client() -> Option<Client> {
    if std::env::var("COINLORE_LIVE").as_deref() != Ok("1") {
        eprintln!("skipped: set COINLORE_LIVE=1 to call the real API");
        return None;
    }
    Some(match std::env::var("COINLORE_BASE_URL") {
        Ok(base) if !base.is_empty() => Client::builder().base_url(base).build(),
        _ => Client::new(),
    })
}

#[tokio::test]
async fn quotes() {
    let Some(client) = client() else { return };
    let quote = &client
        .ticker(&["90"], &Default::default())
        .await
        .unwrap()
        .data[0];
    assert_eq!((quote.symbol.as_str(), quote.rank), ("BTC", Some(1)));
    assert!(quote.price_usd.as_ref().and_then(Decimal::to_f64).unwrap() > 0.0);

    let page = client
        .tickers(&TickersOptions {
            limit: Some(2),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!((page.data.len(), page.meta.next_start), (2, Some(2)));

    let options = PriceOptions {
        vs: vec!["usd".into(), "eur".into()],
        include: vec!["market_cap".into(), "change_24h".into()],
    };
    let prices = client.price(&["btc"], &options).await.unwrap();
    assert!(prices.data["btc"].prices["EUR"].is_some());
    assert!(prices.data["btc"].market_cap.as_ref().unwrap()["USD"].is_some());

    let eur = client
        .ticker(
            &["90"],
            &TickerOptions {
                currency: Some("EUR".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(eur.data[0].price.is_some() && eur.meta.rate_per_usd.is_some());
}

#[tokio::test]
async fn every_route_decodes() {
    let Some(c) = client() else { return };
    c.search(
        "bitcoin",
        &SearchOptions {
            include_market: true,
        },
    )
    .await
    .unwrap();
    c.assets().await.unwrap();
    c.coin_info("90").await.unwrap();
    c.ohlcv("90", &OhlcvOptions { limit: Some(2) })
        .await
        .unwrap();
    c.history(
        "90",
        &HistoryOptions {
            limit: Some(2),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    c.sparklines(
        &["bitcoin"],
        &SparklinesOptions {
            period: Some("24h".into()),
        },
    )
    .await
    .unwrap();
    c.markets("90").await.unwrap();
    c.social_stats("90").await.unwrap();
    c.compare(&["90", "80"], &CompareOptions { days: Some(30) })
        .await
        .unwrap();
    c.currencies().await.unwrap();
    c.convert("bitcoin", "EUR", Some("0.5")).await.unwrap();
    c.movers(&Default::default()).await.unwrap();
    c.fear_and_greed().await.unwrap();
    c.screener(&ScreenerOptions {
        min_market_cap: Some(1e9),
        limit: Some(5),
        ..Default::default()
    })
    .await
    .unwrap();
    c.performance("90").await.unwrap();
}

#[tokio::test]
async fn typed_values() {
    let Some(c) = client() else { return };
    let technicals = c.technicals("90").await.unwrap().data;
    assert!(!technicals.rating.is_empty() && technicals.indicators.contains_key("rsi_14"));
    let forecast = c.forecast("90").await.unwrap();
    assert!(forecast.data.short_term.unwrap().tomorrow.is_some());
    assert!(forecast.meta.model_version.is_some());
    let liquidity = c.liquidity("90").await.unwrap();
    assert!(!liquidity.data.liquidity.rating.is_empty() && liquidity.meta.source_url.is_some());
    let global = c.global_market().await.unwrap().data;
    assert!(global.coins_count > 0 && global.btc_d.is_some());
}

#[tokio::test]
async fn sector_and_exchange() {
    let Some(c) = client() else { return };
    let sector = c.sectors().await.unwrap().data[0].id.clone();
    assert!(
        c.sector(
            &sector,
            &PageOptions {
                limit: Some(2),
                ..Default::default()
            }
        )
        .await
        .unwrap()
        .meta
        .sector
        .is_some()
    );
    let exchange = c.exchanges().await.unwrap().data[0].id.clone();
    c.exchange(&exchange).await.unwrap();
}

#[tokio::test]
async fn csv() {
    let Some(c) = client() else { return };
    let csv = c
        .get_csv(
            "coin/ohlcv",
            &[("coin", "90".into()), ("limit", "2".into())],
        )
        .await
        .unwrap();
    assert!(csv.starts_with("time,"));
    assert_eq!(csv.trim().lines().count(), 3);
}

#[tokio::test]
async fn errors() {
    let Some(c) = client() else { return };
    let error = c.coin_info("999999999").await.unwrap_err();
    assert!(error.is_not_found());
    assert_eq!(error.api().unwrap().code.as_deref(), Some("coin_not_found"));
    assert_eq!(
        c.ticker(&["abc"], &Default::default())
            .await
            .unwrap_err()
            .kind(),
        Some(ErrorKind::InvalidParameter)
    );
}
