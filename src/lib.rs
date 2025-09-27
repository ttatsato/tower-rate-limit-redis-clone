//! ## Overview
//! A Redis-backed rate-limiting middleware for Tower using [redis-rs](https://crates.io/crates/redis).
//!
//! Rate limiting is based on the [GCRA](https://liliace.dev/posts/intuition-of-the-gcra),
//! which allows one request every [`emission_interval`], with unused allowance accumulating up to [`capacity`] to allow bursts.
//!
//! ## Required permissions
//! Besides the commands redis-rs internally calls for all connections,
//! this crate additionally uses the following commands:
//! - [`EVALSHA`](https://valkey.io/commands/evalsha/)
//! - [`GET`](https://valkey.io/commands/get/)
//! - [`SCRIPT LOAD`](https://valkey.io/commands/script-load/)
//! - [`SET`](https://valkey.io/commands/set/)
//! - [`TIME`](https://valkey.io/commands/time/)
//!
//! ## Limitations
//! All of [Redis](https://redis.io/), [Valkey](https://valkey.io/), and [Redict](https://redict.io/) currently embed [Lua](https://www.lua.org/) 5.1.
//! Until they upgrade it to 5.3 or later, integers are stored as doubles, which start losing precision beyond 2^53.
//! This occurs if the rate limit resets after May 2057, which is possible (but strongly discouraged) with improperly high [`capacity`] and [`emission_interval`], combined with heavy traffic.
//!
//! [`emission_interval`]: RateLimitLayerBuilder::emission_interval
//! [`capacity`]: RateLimitLayerBuilder::capacity
//!
//! ## Features
//! Exactly one of the tokio and smol features must be enabled.
//!
//! Name | Default | Description
//! ---|---|---
//! tokio | x | Use the Tokio runtime
//! smol | | Use the smol runtime. Warning: not yet tested with the smol runtime (tests use the Tokio runtime, though they did pass with this feature enabled 😅)
//! tracing | | Enable tracing. Keys are recorded as `&str`s if valid UTF-8, or as raw `&[u8]` otherwise
//!
//! ## Example
//! ```
#![doc = include_str!("../examples/axum.rs")]
//! ```

#[cfg(not(any(feature = "tokio", feature = "smol")))]
compile_error!("At least one of the features `tokio` or `smol` must be enabled");

#[cfg(all(feature = "tokio", feature = "smol"))]
compile_error!("Features `tokio` and `smol` cannot be enabled at the same time");

use cfg_if::cfg_if;

cfg_if! {
    if #[cfg(all(any(feature = "tokio", feature = "smol"), not(all(feature = "tokio", feature = "smol"))))] {
        mod config;
        mod future;
        mod key_resolver;
        mod layer;
        mod service;

        pub use key_resolver::*;
        pub use layer::*;
    }
}
