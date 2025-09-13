#[cfg(not(any(feature = "tokio", feature = "smol")))]
compile_error!("At least one of the features `tokio` or `smol` must be enabled");

#[cfg(all(feature = "tokio", feature = "smol"))]
compile_error!("Features `tokio` and `smol` cannot be enabled at the same time");

mod future;
mod key_extractor;
mod layer;
mod service;

pub use key_extractor::*;
pub use layer::*;
