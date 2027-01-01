<h1 align="center">Diapason</h1>

<p align="center">Let two applications agree on what they can do together, whatever their versions.</p>

<p align="center">
  <a href="https://github.com/tonewright/diapason/actions/workflows/check.yml"><img src="https://github.com/tonewright/diapason/actions/workflows/check.yml/badge.svg?branch=main&amp;event=push" alt="Check Diapason"></a>
  <a href="rust-toolchain.toml"><img src="https://img.shields.io/badge/Rust-1.95%2B-d9c08a?labelColor=161920" alt="Rust 1.95 or later"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-d9c08a?labelColor=161920" alt="GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#compare-two-applications">Example</a> ·
  <a href="docs/DECLARING.md">Declare capabilities</a> ·
  <a href="docs/MATCHING.md">Matching rules</a> ·
  <a href="API.md">API</a>
</p>

A tool that checks another application's version can break whenever that version goes up,
even if nothing it uses has changed. With Diapason each side lists its *capabilities*
instead, such as reading an image, with a number for every form of it that it supports.
A release that changes one capability leaves the tools that use the others working.

Here an image editor works with a camera:

| Capability | Editor accepts | Camera offers | Result |
| :--- | :--- | :--- | :--- |
| `image.read` | 1, 3 | 2, 3 | **3** |
| `image.crop` | 2 | 1, 3 | No common revision |
| `image.save` | 1 | — | Missing offer |

The editor can still show a preview, and can say why it cannot crop or save.

Diapason was made for tools that work beside [Overtone and Timbre](https://overtone.tools),
and it knows nothing about either. Any two programs can use it, over any connection or
file. The library is `no_std` with `alloc` and has no dependencies.

## Install

```toml
[dependencies]
diapason = { git = "https://github.com/tonewright/diapason", tag = "v0.1.0" }
```

Diapason needs Rust 1.95 or later. It is not on crates.io. Before 1.0 a minor version may
change the API, and the [changelog](CHANGELOG.md) says how to move. The
[matching rules](docs/MATCHING.md) and their [test cases](cases/revisions.tsv) let you
write the same check in another language.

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

Run the [complete example](examples/compare.rs) from a checkout.

```sh
cargo run --locked --example compare
```

## What your application decides

| Diapason | Your application |
| :--- | :--- |
| Checks that both lists are well formed | Sends and receives the lists, and limits their size |
| Gives a result for every requirement | Decides which capabilities an action needs |
| Lists all shared revisions in ascending order | Chooses one of them |
| Tells a missing offer from one without a shared revision | Explains the problem or falls back |

A match is not permission. Your application still checks access, and whether the action
is valid when it runs.

If you publish capabilities for others to use, read
[how to declare them](docs/DECLARING.md) first. It covers names, when to add a revision
and when to drop one.

## When to use something else

| You have | Use |
| :--- | :--- |
| One library and the programs built with it | Cargo's versions and [semver](https://crates.io/crates/semver) |
| One file format and one reader | A version number in the file |
| A protocol that already agrees on versions as it connects | That protocol |

## Project

[Documentation](DECISIONS.md) · [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) ·
[Security](SECURITY.md)

Licensed under [GPL-3.0-or-later](LICENSE). A program you distribute with Diapason in it
must be under the GPL too. The matching rules can be implemented without this code.
