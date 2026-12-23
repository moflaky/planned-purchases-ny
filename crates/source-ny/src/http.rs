//! The only code that touches the network. Everything else talks to [`Http`],
//! so tests can answer requests from canned text.

use std::fmt;
use std::time::Duration;

use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

/// Sent with every request. Deliberately no name or address of a person.
const USER_AGENT: &str = "planned-purchases-ny";

pub trait Http {
    /// Sends a GET and returns the body of a successful reply.
    fn get(&self, url: &str, query: &[(&str, &str)]) -> Result<String, HttpError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpError {
    /// The server answered with a status other than success.
    Status(u16),
    /// The connection failed, broke or timed out.
    Network(String),
    /// Anything else, such as a certificate that does not verify.
    Other(String),
}

impl HttpError {
    /// Whether trying again could help. A bad request or a bad certificate
    /// will be just as bad the next time.
    pub(crate) fn is_transient(&self) -> bool {
        match self {
            Self::Status(code) => *code == 429 || (500..600).contains(code),
            Self::Network(_) => true,
            Self::Other(_) => false,
        }
    }
}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Status(code) => write!(f, "HTTP status {code}"),
            Self::Network(cause) => write!(f, "network error: {cause}"),
            Self::Other(cause) => write!(f, "request failed: {cause}"),
        }
    }
}

impl std::error::Error for HttpError {}

impl From<ureq::Error> for HttpError {
    fn from(error: ureq::Error) -> Self {
        match error {
            ureq::Error::StatusCode(code) => Self::Status(code),
            ureq::Error::Io(_)
            | ureq::Error::Timeout(_)
            | ureq::Error::HostNotFound
            | ureq::Error::ConnectionFailed => Self::Network(error.to_string()),
            other => Self::Other(other.to_string()),
        }
    }
}

/// The real client. It verifies certificates against the operating system's
/// own store.
pub struct UreqHttp {
    agent: ureq::Agent,
}

impl Default for UreqHttp {
    fn default() -> Self {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = ureq::Agent::config_builder()
            .tls_config(tls)
            .https_only(true)
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_global(Some(Duration::from_secs(60)))
            .user_agent(USER_AGENT)
            .build();
        Self {
            agent: config.into(),
        }
    }
}

impl Http for UreqHttp {
    fn get(&self, url: &str, query: &[(&str, &str)]) -> Result<String, HttpError> {
        let mut request = self.agent.get(url);
        for (name, value) in query {
            request = request.query(name, value);
        }
        Ok(request.call()?.body_mut().read_to_string()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_errors_are_sorted_into_retryable_and_not() {
        let network = [
            ureq::Error::Io(std::io::Error::other("reset")),
            ureq::Error::Timeout(ureq::Timeout::Global),
            ureq::Error::HostNotFound,
            ureq::Error::ConnectionFailed,
        ];
        for error in network {
            let mapped = HttpError::from(error);
            assert!(matches!(mapped, HttpError::Network(_)), "{mapped:?}");
        }
        assert_eq!(
            HttpError::from(ureq::Error::StatusCode(503)),
            HttpError::Status(503)
        );
        let other = HttpError::from(ureq::Error::BadUri("nowhere".into()));
        assert!(matches!(other, HttpError::Other(_)), "{other:?}");
    }

    #[test]
    fn only_network_errors_429_and_5xx_are_retried() {
        for code in [429, 500, 503, 599] {
            assert!(HttpError::Status(code).is_transient(), "{code}");
        }
        for code in [400, 403, 404] {
            assert!(!HttpError::Status(code).is_transient(), "{code}");
        }
        assert!(HttpError::Network("reset".into()).is_transient());
        assert!(!HttpError::Other("bad certificate".into()).is_transient());
    }
}
