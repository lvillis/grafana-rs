//! Async-first Rust SDK for the Grafana HTTP API.
//!
//! ## Quick start
//!
//! Async (default):
//! ```no_run
//! # #[cfg(feature = "async")]
//! # async fn demo() -> Result<(), grafana::Error> {
//! use grafana::{Auth, Client};
//!
//! let client = Client::builder("https://grafana.example.com")?
//!     .auth(Auth::bearer("TOKEN"))
//!     .build()?;
//!
//! let health = client.health().get().await?;
//! println!("{health:?}");
//! # Ok(())
//! # }
//! ```
//!
//! Blocking (feature = `blocking`):
//! ```no_run
//! # #[cfg(feature = "blocking")]
//! # fn demo() -> Result<(), grafana::Error> {
//! use grafana::{Auth, BlockingClient};
//!
//! let client = BlockingClient::builder("https://grafana.example.com")?
//!     .auth(Auth::bearer("TOKEN"))
//!     .build()?;
//!
//! let health = client.health().get()?;
//! println!("{health:?}");
//! # Ok(())
//! # }
//! ```

#[cfg(not(any(feature = "async", feature = "blocking")))]
compile_error!("Enable at least one of: async, blocking");

#[cfg(all(
    not(feature = "async-tls-rustls-ring"),
    not(feature = "async-tls-rustls-aws-lc-rs"),
    not(feature = "async-tls-native"),
    not(feature = "blocking-tls-rustls-ring"),
    not(feature = "blocking-tls-rustls-aws-lc-rs"),
    not(feature = "blocking-tls-native")
))]
compile_error!("Enable at least one reqx TLS feature: async-tls-* or blocking-tls-*");

#[cfg(all(
    feature = "async",
    not(feature = "async-tls-rustls-ring"),
    not(feature = "async-tls-rustls-aws-lc-rs"),
    not(feature = "async-tls-native"),
    not(feature = "multi-tls")
))]
compile_error!("feature `async` requires one async TLS feature: async-tls-*");

#[cfg(all(
    feature = "blocking",
    not(feature = "blocking-tls-rustls-ring"),
    not(feature = "blocking-tls-rustls-aws-lc-rs"),
    not(feature = "blocking-tls-native"),
    not(feature = "multi-tls")
))]
compile_error!("feature `blocking` requires one blocking TLS feature: blocking-tls-*");

#[cfg(all(
    feature = "async",
    any(
        all(
            feature = "async-tls-rustls-ring",
            feature = "async-tls-rustls-aws-lc-rs"
        ),
        all(feature = "async-tls-rustls-ring", feature = "async-tls-native"),
        all(feature = "async-tls-rustls-aws-lc-rs", feature = "async-tls-native")
    ),
    not(feature = "multi-tls")
))]
compile_error!(
    "Enable only one async TLS backend: async-tls-rustls-ring / async-tls-rustls-aws-lc-rs / async-tls-native"
);

#[cfg(all(
    feature = "blocking",
    any(
        all(
            feature = "blocking-tls-rustls-ring",
            feature = "blocking-tls-rustls-aws-lc-rs"
        ),
        all(feature = "blocking-tls-rustls-ring", feature = "blocking-tls-native"),
        all(
            feature = "blocking-tls-rustls-aws-lc-rs",
            feature = "blocking-tls-native"
        )
    ),
    not(feature = "multi-tls")
))]
compile_error!(
    "Enable only one blocking TLS backend: blocking-tls-rustls-ring / blocking-tls-rustls-aws-lc-rs / blocking-tls-native"
);

#[cfg(any(feature = "async", feature = "blocking"))]
pub mod api;
pub mod auth;
#[cfg(any(feature = "async", feature = "blocking"))]
pub mod client;
pub mod error;
pub mod request_options;
pub mod response;
pub mod types;

#[cfg(any(feature = "async", feature = "blocking"))]
mod transport;
mod util;

pub use auth::Auth;
#[cfg(feature = "blocking")]
pub use client::BlockingClient;
#[cfg(feature = "async")]
pub use client::Client;
pub use error::Error;
pub use request_options::RequestOptions;
pub use response::ResponseBytes;

pub type Result<T> = std::result::Result<T, Error>;
