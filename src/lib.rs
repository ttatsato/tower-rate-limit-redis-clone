#[cfg(not(any(feature = "tokio", feature = "smol")))]
compile_error!("At least one of the features `tokio` or `smol` must be enabled");

#[cfg(all(feature = "tokio", feature = "smol"))]
compile_error!("Features `tokio` and `smol` cannot be enabled at the same time");

use cfg_if::cfg_if;

cfg_if! {
    if #[cfg(all(any(feature = "tokio", feature = "smol"), not(all(feature = "tokio", feature = "smol"))))] {
        mod config;
        mod future;
        mod key_extractor;
        mod layer;
        mod service;

        pub use key_extractor::*;
        pub use layer::*;
    }
}
