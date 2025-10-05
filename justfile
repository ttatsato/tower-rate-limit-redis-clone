list:
	just --list

check:
	cp Cargo.toml Cargo.toml.bak
	cargo hack --remove-dev-deps
	cargo update -Z direct-minimal-versions
	cargo check
	cargo check --features tracing
	cargo check --no-default-features --features smol
	cargo check --no-default-features --features smol,tracing
	mv Cargo.toml.bak Cargo.toml
	cargo msrv verify

test:
	cargo test
	cargo test --features tracing
	cargo test --no-default-features --features smol
	cargo test --no-default-features --features smol,tracing

lint:
	cargo fmt
	cargo clippy --features tracing
	cargo clippy --no-default-features --features smol,tracing -- -W clippy::all
