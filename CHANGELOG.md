# Changelog

## 1.0.0

First release, for the CoinLore API v2. Install with `cargo add coinlore-crypto-api`.

- Async client for every v2 route, including forecasts, liquidity, technicals, screener, compare, sectors and fear and greed, with typed responses.
- `Decimal` keeps prices, volumes and supplies exactly as the API sends them.
- Error kinds for API error codes, retries for temporary failures, and a pager for paginated routes.
- TLS through rustls by default, or the platform's TLS with the `native-tls` feature.
