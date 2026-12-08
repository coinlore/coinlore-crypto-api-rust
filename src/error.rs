use std::error::Error as StdError;
use std::fmt;

/// The result type of this crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// An error from the client.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The API answered with an error status.
    Api(ApiError),
    /// The API could not be reached or did not answer in time.
    Connection {
        /// The request URL.
        url: String,
        /// Whether the attempt ran out of time.
        timed_out: bool,
        /// The underlying error.
        source: Box<dyn StdError + Send + Sync>,
    },
    /// The response was not the JSON this crate expected.
    Decode {
        /// The route, such as `coin/info`.
        path: String,
        /// The JSON error.
        source: serde_json::Error,
    },
}

impl Error {
    /// The API error, when the API answered with an error status.
    pub fn api(&self) -> Option<&ApiError> {
        match self {
            Error::Api(error) => Some(error),
            _ => None,
        }
    }

    /// The kind of API error, when the API answered with an error status.
    pub fn kind(&self) -> Option<ErrorKind> {
        self.api().map(ApiError::kind)
    }

    /// Whether this is an HTTP 404: an unknown coin, exchange or sector, or no data
    /// for the request, such as `technicals_not_available`.
    pub fn is_not_found(&self) -> bool {
        self.kind() == Some(ErrorKind::NotFound)
    }

    /// Whether this is an HTTP 429 after the client's retries.
    pub fn is_rate_limited(&self) -> bool {
        self.kind() == Some(ErrorKind::RateLimited)
    }

    /// Whether the request ran out of time.
    pub fn is_timeout(&self) -> bool {
        matches!(
            self,
            Error::Connection {
                timed_out: true,
                ..
            }
        )
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api(error) => error.fmt(f),
            Error::Connection { url, source, .. } => write!(f, "could not reach {url}: {source}"),
            Error::Decode { path, source } => write!(f, "unexpected JSON for {path}: {source}"),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::Api(_) => None,
            Error::Connection { source, .. } => Some(source.as_ref()),
            Error::Decode { source, .. } => Some(source),
        }
    }
}

/// An error response from the API.
#[derive(Clone, Debug)]
pub struct ApiError {
    /// The HTTP status, such as 404.
    pub status: u16,
    /// The API's error code, such as `coin_not_found`, if the response had one.
    pub code: Option<String>,
    /// The API's error message.
    pub message: String,
    /// The raw response body.
    pub body: String,
}

impl ApiError {
    /// The kind of error, from the HTTP status.
    pub fn kind(&self) -> ErrorKind {
        match self.status {
            400 => ErrorKind::InvalidParameter,
            404 => ErrorKind::NotFound,
            429 => ErrorKind::RateLimited,
            503 => ErrorKind::DataUnavailable,
            500..=599 => ErrorKind::Server,
            _ => ErrorKind::Other,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.code {
            Some(code) => write!(f, "{} {}: {}", self.status, code, self.message),
            None => write!(f, "{}: {}", self.status, self.message),
        }
    }
}

impl StdError for ApiError {}

/// The kind of an [`ApiError`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// HTTP 400: a parameter was missing or invalid.
    InvalidParameter,
    /// HTTP 404: not found, or no data for this request. Check [`ApiError::code`].
    NotFound,
    /// HTTP 429: too many requests.
    RateLimited,
    /// HTTP 503: the data is temporarily unavailable.
    DataUnavailable,
    /// Another HTTP 5xx.
    Server,
    /// Any other status.
    Other,
}
