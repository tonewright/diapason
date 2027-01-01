<h1 align="center">Diapason</h1>

<p align="center">Find the capability revisions two applications have in common.</p>

<p align="center">
  <a href="https://github.com/tonewright/diapason/actions/workflows/check.yml"><img src="https://github.com/tonewright/diapason/actions/workflows/check.yml/badge.svg?branch=main&amp;event=push" alt="Check Diapason"></a>
  <a href="rust-toolchain.toml"><img src="https://img.shields.io/badge/Rust-1.95%2B-d9c08a?labelColor=161920" alt="Rust 1.95 or later"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-d9c08a?labelColor=161920" alt="GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#compare-two-applications">Example</a> ·
  <a href="API.md">API</a> ·
  <a href="docs/MATCHING.md">Matching rules</a> ·
  <a href="cases/revisions.tsv">Test cases</a>
</p>

An image editor can read revisions **1 and 3** of a camera's image data.
The camera offers **2 and 3**. They can use **3**. For cropping, the editor needs
revision **2** and the camera offers **1 and 3**. The gap matters.

| Capability | Editor accepts | Camera offers | Result |
| --- | --- | --- | --- |
| `image.read` | 1, 3 | 2, 3 | **3** |
| `image.crop` | 2 | 1, 3 | No common revision |
| `image.save` | 1 | — | Missing offer |

Diapason returns a result for every requirement. An editor can use that evidence
to offer a preview and explain why it cannot save. The editor decides which
capabilities each action needs.

The Rust library uses `no_std` with `alloc` and has no external dependencies.

## Install

Use Rust 1.95 or later. To work from a checkout beside your application, add
the following to your application's `Cargo.toml`.

```toml
[dependencies]
diapason = { path = "../diapason" }
```

For reproducible builds from Git, pin a reviewed commit with Cargo's `rev` field
and keep your lockfile under version control.

## Compare two applications

```rust
use diapason::{Offers, Outcome, Requirements};

let editor = Requirements::new(&[
    ("image.read", &[1, 3]),
    ("image.crop", &[2]),
    ("image.save", &[1]),
]).unwrap();
let camera = Offers::new(&[("image.read", &[2, 3]), ("image.crop", &[1, 3])]).unwrap();

let report = editor.check(&camera);
assert_eq!(report.get("image.read"), Some(&Outcome::Common(vec![3])));
assert_eq!(report.get("image.crop"), Some(&Outcome::Disjoint));
assert_eq!(report.get("image.save"), Some(&Outcome::Missing));
assert!(!report.is_satisfied());
```

Run the [complete example](examples/compare.rs) from this repository.

```sh
cargo run --locked --offline --example compare
```

## Choosing a revision

If several revisions match, the report lists **all** of them in ascending order.
Your application decides which one to use. It also checks permissions,
dependencies between capabilities and whether the operation is still valid
when it runs.

An empty list of requirements succeeds. A missing offer for a required
capability always fails that requirement. See the [API guide](API.md) for
input errors, ordering and how long a report can be kept.

## Contributing

Read the [contribution guide](CONTRIBUTING.md) to run the tests or add a case.
Diapason is licensed under [GPL-3.0-or-later](LICENSE).
