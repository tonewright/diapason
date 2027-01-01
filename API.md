# Using Diapason

The caller supplies two lists of pairs. Each pair holds an identifier and the
exact revisions accepted or offered. No ranges or implied upgrades are added.

| Call | Result |
| --- | --- |
| `Requirements::new(rows)` | Validates every requirement. All entries are mandatory |
| `Offers::new(rows)` | Validates every offer, including entries no caller requests |
| `required.check(&offered)` | Compares every requirement in one report |
| `report.is_satisfied()` | True when every required identifier has at least one shared revision |
| `report.get(id)` | A borrowed outcome, or `None` if this identifier was never required |
| `report.iter()` | Each required identifier and its outcome in ascending UTF-8 byte order |

## A missing offer and an unrequested operation

```rust
use diapason::{Offers, Outcome, Requirements};

let needed = Requirements::new(&[("page.print", &[2, 4])]).unwrap();
let printer = Offers::new(&[("page.scan", &[1])]).unwrap();
let report = needed.check(&printer);

assert_eq!(report.get("page.print"), Some(&Outcome::Missing));
assert_eq!(report.get("page.scan"), None);
```

An explicit offer with no accepted revision yields `Outcome::Disjoint`.
A successful entry yields `Outcome::Common` with a nonempty sorted vector.
To check two independent actions, build requirements for each and reuse the
same offers. Validate the complete action before using any partial match.

## Rejected input

Construction returns the first invalid row. Match the `Invalid` variant
when handling an error in code. The text shown to a person can change.

| Variant | Cause |
| --- | --- |
| `Identifier` | Empty identifier, whitespace or control character |
| `RepeatedIdentifier` | A second declaration for the same identifier |
| `EmptyRevisions` | An entry with no revisions |
| `RepeatedRevision` | The same revision occurs twice in one entry |

The error enum is open to additional cases. Include a fallback arm in a match.
See [Matching rules](docs/MATCHING.md) for precedence.

## Ownership and cost

Declarations borrow identifier strings and own sorted copies of revision
lists. The report borrows only the required identifiers. The initial arrays,
revision lists, offers and requirements may all be dropped while a report
is still in use, provided those identifier strings remain valid.

Construct declarations once when comparing the same inputs repeatedly.
Checking a pair walks the two sorted revision lists in linear time after
identifier lookup. A report allocates ordered entries and stores the shared
revisions for each match. Place limits on input bytes, identifiers and
revision counts before decoding external data. The library has no I/O,
discovery service or built-in policy for untrusted input.
