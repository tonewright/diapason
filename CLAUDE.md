# Working in Diapason

Diapason compares explicit capability revisions supplied by two callers.
Keep it small enough to understand from the [API](API.md) and the [matching rules](docs/MATCHING.md).

## Before changing code

1. Check the working tree and preserve changes made by others. Use a separate Git worktree for concurrent work.
2. Follow [DECISIONS.md](DECISIONS.md) to the rule and its tests. Search the existing implementation
   before adding an abstraction.
3. Identify the observable change. A new capability name needs no code change.

## Architecture

- Dependencies point one way. Declarations validate and normalize inputs. Matching reads those
  inputs and constructs reports. The crate root exports the public API. Tests and examples
  use that API as an application would.
- Keep fields private. A validated declaration cannot become invalid after construction.
  Expose the result a caller needs and keep the choice of collection private.
- Each rule has one implementation. Share validation between both input types. Keep conformance
  data independent of Rust. Avoid a second matcher in a test runner or example.
- Keep the library safe Rust with `no_std` and `alloc`. No dependency on an application, a
  capability registry, an external crate, a file format or a transport. No build script or
  hidden configuration. Keep file access, clocks and logging outside the library.
- A missing offer and a disjoint offer are distinct. Ordering, duplicate handling, empty
  inputs and every previously valid result are part of the public contract.
- Applications own input budgets, feature dependencies, authorization and selection policy.
  Keep examples portable and synthetic.
- A file holds one subject and at most 500 lines of code. Split by responsibility before
  reaching that limit. Keep the module graph acyclic. Use descriptive names for concrete roles.

## Change and review

- Follow [CONTRIBUTING.md](CONTRIBUTING.md). Use one focused change per commit and a short
  present-tense subject. Keep public API examples executable and document failure modes.
- Write a regression case for the changed behavior. Extend a relevant case before adding
  another. Prefer observable outcomes over implementation details. Never assert wall time.
- Check cost where a change affects allocations, ordering or traversal. State the workload,
  baseline and results before making a performance claim.
- Review correctness, architecture, public documentation and cost. A substantial change
  needs independent review. Resolve findings before the final clean pass.
- Update the existing decision and its examples in the same change when a rule moves.
  Keep the index current. Describe alternatives and what callers must do differently.
- Review every file, fixture, commit message and release artifact as public material.
  Exclude local paths, private data, unpublished product details and third-party captures.
  Run [the release checks](RELEASING.md) before tagging.
