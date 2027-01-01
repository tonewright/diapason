# Contributing to Diapason

Install Git, [rustup](https://rustup.rs/) and Python 3.11 or later. Rustup reads
[rust-toolchain.toml](rust-toolchain.toml) when you run Cargo from the checkout.
The library itself needs only Rust. Python runs the package and documentation checks.

## Run the checks

```sh
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
cargo doc --locked --offline --no-deps
python tools/check.py
```

The final command builds a temporary consumer from the packaged source, verifies
the examples in both guides and removes the temporary checkout. It requires the
pinned toolchain to be installed already. Do not run `cargo fmt`, as the code is formatted
by hand.

## Propose a change

Read the [design decisions](docs/DESIGN.md) and the [matching rules](docs/MATCHING.md).
Give a minimal example with the expected and observed result. Use synthetic
identifiers. For a valid comparison, add a row to [the case table](cases/revisions.tsv).
For a rejected declaration, extend [the constructor tests](tests/declarations.rs).

Add a line to the [changelog](CHANGELOG.md) for anything a program would notice.
Keep each branch focused on one change. Describe any change in accepted values,
output order, allocations or public API. Include the checks you ran and their
results. See [SECURITY.md](SECURITY.md) for private reporting.

A contribution is under the [MIT licence](LICENSE).
