**Status:** built, 2027-01-01. Ownership, dependency direction and evolution of the public interface.

# Design decisions

## 1. Keep declarations separate from matching

[Declarations](../src/declarations.rs) validate each input once. Requirements
and offers have distinct types so a caller cannot accidentally reverse the
comparison. Both use the same private constructor logic. Their public API
provides no way to mutate a validated revision list.

[Matching](../src/matching.rs) consumes the validated view. It owns the
intersection algorithm and the result types. Declarations never call matching.
The [crate root](../src/lib.rs) exports the public types. Examples and tests
use only those exports.

One crate keeps those invariants behind a single API. Publishing storage
and validation as separate crates would expose a representation that callers
have no reason to construct independently.

## 2. Compare only explicit revisions

Revision numbers are labels. A larger revision does not imply support for
all smaller revisions. Returning the full intersection leaves selection to
the application and preserves holes in both sets. Returning the first shared
number would make declaration order affect the result.

The two sorted lists advance monotonically. A report stores requirements
in identifier order so iteration and comparison are reproducible.

## 3. Keep policy with the caller

Applications define what identifiers mean and which ones an operation
requires. They own input limits, discovery, authorization and any fallback.
There is no registry of application features in this crate. A new identifier
works with an existing build of Diapason.

## 4. Keep the comparison in a library of its own

Both sides of a comparison must follow the same rules, and they are released apart. An
application and the tools around it can share this crate without depending on each other.
A copy in each would let the rules drift, and one inside an application would make every
tool depend on that application.

The crate stays this small for the same reason. Anything that changes often, such as a
list of capabilities or a transport, would force all of them to update together. It is
under the MIT licence so that a tool can use it whatever its own licence is.

## 5. Keep behavior testable across releases

The [portable cases](MATCHING.md#portable-cases) capture results independently
of the Rust API. Preserve the interpretation of existing cases. A change to
identifier equality, validation, ordering or satisfaction requires a documented
compatibility decision and a release that identifies the break. Add a case for
each new boundary.
