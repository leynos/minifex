# Minifex technical design

Draft 0.1, 28 December 2026. Based on the
[terms of reference](terms-of-reference.md) revision 0.1 (G1–G4).
The [roadmap](roadmap.md) orders delivery. Commands, diagnostics, schemas
and attributes below illustrate proposed interfaces.

## 1. Architecture and trade-offs

Start with a question a developer can answer in one review. Can polling this
request handler block on a file read? Work backwards from the operation to
the source line the developer can change.

The initial repository at `e3f1cb4` contains a package and test scaffold.
The [toolchain](../rust-toolchain.toml) pins a nightly under the
[Polonius policy](polonius.md). It does not include `rustc-dev`. Qualify that
component separately for the analyser and retain a normal build without it.
No existing reports, stubs or caches require migration.

| Boundary          | Responsibility and output                                                     | First risk to retire                        |
| ----------------- | ----------------------------------------------------------------------------- | ------------------------------------------- |
| `cargo-minifex`   | Select roots, resolve packages, run Cargo, join summaries and render reports. | Cached builds silently skipping analysis.   |
| `minifex-driver`  | Translate compiler queries into owned definitions, calls, phases and spans.   | Loss of implicit calls or source locations. |
| `minifex-core`    | Compute summaries, explanations and policy results from owned records.        | Treating missing facts as empty sets.       |
| `effectstubs`     | Parse, bind and validate external descriptions.                               | Binding the right name to the wrong build.  |
| Optional verifier | Check a claim against an implementation and models.                           | Confusing a bounded search with proof.      |

These boundaries need not become five published crates. Keep compiler-private
types in the driver and solver-specific types in verification adapters. A
source scanner would miss resolved trait calls. A compiler fork would couple
every user to a new Rust distribution. A wrapper confines that cost to the
analysis command, subject to the compatibility trial in §3.

## 2. Developer workflow (G1, G2 and G4)

```bash
cargo minifex audit --root service::handle --policy async-safe
cargo minifex coverage --used-only
cargo minifex baseline --output review.json
cargo minifex check --against review.json --format json
```

A first run requires no annotations. For example, an async handler calls a
synchronous configuration helper on its first poll.

```text
possible blocking operation during poll of service::handle
  src/service.rs:18  load_config()
  src/config.rs:42   std::fs::read_to_string(path)
  basis              std stub, asserted, matching target
  suggestion         load once before serving if configuration is immutable
  unresolved         plugin.refresh() via dyn Plugin
```

A reviewer can see why preloading might change semantics. If each request must
see the latest file, move the read to a suitable worker instead. Keep the
effect on the worker and verify the hand-off separately. A report cannot
establish a latency bound.

An audit returns success for a completed report even with findings. A policy
check returns 1 for a violation or a gap the policy rejects. Return 2 for
invalid input, incompatible baselines or failed analysis. Write diagnostics to
standard error and one versioned report to standard output in JSON mode.
Never replace a baseline on check failure.

Store the root, phase, effect, disposition, ordered call sites, evidence,
unresolved edges and build identity. Compare by logical definition, phase and
effect across versions. Source lines only locate findings. Ambiguous renames
become removals and additions. Separate changes to code, coverage and evidence.
When both a stub and the implementation changed, report attribution as unknown
unless rerunning with one held fixed resolves it. Reject comparisons between
incompatible targets or policy semantics.

For testability, group paths by the first shared ambient operation. Simulate
replacing that input with a parameter and recompute reachability. Rank cuts by
roots freed of that effect, then by public signatures touched. Show remaining
paths and ties. Two independent clock reads defeat a single-cut suggestion.
For extraction, list host operations, captured inputs and unknown callbacks.
Require a separate compile and replay trial before recommending a worker.
Never infer transport safety from the absence of recorded effects.

## 3. Collecting facts from Rust (G1 and G2)

Use the [Cargo wrapper contract][cargo] for workspace members. Pass compiler
probes through unchanged. Check the actual compiler identity against the
driver before loading compiler libraries. Preserve arguments, diagnostics,
exit status and any outer wrapper. Detect an occupied workspace wrapper slot
and report the conflict unless a tested composition exists. Keep the ordinary
target directory and environment untouched outside the command.

Use [driver callbacks][driver] and type-checked high-level intermediate
representation (HIR) for names and spans. Inspect mid-level intermediate
representation (MIR) for calls, drops and cleanup. Prototype access to a
drop-elaborated body before optimizations erase calls. Do not assume an
`after_analysis` callback still owns that body. If the pinned compiler requires
an earlier query hook, isolate it and compare its output with MIR fixtures.
Mark unavailable bodies or missing cleanup information incomplete. Do not
silently switch to a weaker representation.

Write one atomic summary per compilation unit under an isolated analysis
directory. Bind session-local definition identifiers to package identity,
crate target, canonical definition path, kind and relevant substitutions.
Resolve re-exports before matching. Record source digest and compiler identity
separately from logical names used in diffs. Resolve external bodies through
matching summaries or §5. A workspace wrapper alone cannot inspect arbitrary
dependency bodies. Verification builds the subject separately from source.

Use [Cargo metadata][metadata] to locate packages. Confirm actual features,
target, host role and conditional compilation from compiler invocations.
Key caches by those facts, source and dependency digests, compiler, relevant
flags, schema, models and stub index. Include policy identity in derived
reports. Reuse a fresh unit only with a matching committed summary. On a
missing summary rerun in a fresh analysis directory once, then report the gap.
Concurrent writers use temporary files and atomic rename. Reject partial runs.

## 4. Effect semantics and contracts (G1 and G2)

Represent each definition and phase by a pair `(known, gaps)`. The first set
contains possible operations in a finite vocabulary. The second records
unresolved obligations with reasons and source locations. Union both sets at
joins. A gap denotes any operation compatible with its constraints. Strict
exclusion fails if such an operation could violate the policy.

Seed each node with direct operations. Propagate callee summaries along
phase-labelled edges, substituting callback effects. Iterate recursive
components to a least fixed point. Intern finite labels, bound specialization
and widen an exhausted specialization to a gap. Store predecessor edges
separately and choose a shortest explanation with a stable tie-breaker.
Cycles never lengthen the summary itself.

| Expression                     | Charge to this phase                 | Preserve for later                                |
| ------------------------------ | ------------------------------------ | ------------------------------------------------- |
| Construct an async computation | Argument evaluation and construction | Poll and cancellation drop                        |
| Build a lazy iterator          | Capture and construction             | Advancement, callback and drop                    |
| Call a generic callback        | Invoked callback row                 | Unresolved dispatch if no bound exists            |
| Leave a scope                  | Applicable normal or unwind cleanup  | Effects of returned values on their eventual drop |

Track effects of driving child futures through awaits. A spawned task carries
a separate execution edge. Report transitive background work without calling
it synchronous blocking on the parent. Unknown scheduling remains a gap.
Include destruction before first poll and after suspension. Respect the
build's panic strategy. Treat unmodelled foreign calls and inline assembly
conservatively.

Start with wall-clock reads, blocking, heap allocation and filesystem reads
and writes. Model an attempted write even when the operating system refuses
it. Document whether each restriction concerns source operations or actual
execution. A potentially allocating call is sufficient for a conservative
warning. It gives no allocation count. Keep local mutation distinct from
ambient state. Version effect names and parent relations, reject cycles and
expand broad permissions to their declared descendants.

```rust
#[minifex::deny(HeapAlloc)]
fn decode(input: &[u8]) -> Frame { /* implementation */ }

#[minifex::effects(E)]
fn apply(f: eff!(impl FnOnce() with E)) { f() }
```

The second example binds a row variable in the attribute's own grammar.
The enclosing procedural macro consumes the inline type macro before erasure,
emits an ordinary Rust signature and, during analysis, a registered tool
attribute keyed by parameter position. Validate registration on the pinned
compiler. Keep standalone type macros outside that envelope unsupported until
a nominal representation preserves identity through aliases. Never depend on
rediscovering erased tokens after [macro expansion][macro].

A declaration is an upper bound. Check implementations against trait bounds,
allow narrower rows and use the declared bound at open dispatch only when
enforcement or an explicit assumption covers every implementation. Otherwise
retain a gap. Distinguish checking a callback's invocation from storing it.
An ordinary build can compile the erased form without checking contracts.
CI must run Minifex explicitly for enforcement.

## 5. The effectstubs ecosystem (G3)

Borrow independent publishing from [PEP 561][pep]. Use a dedicated tooling
manifest with its own lockfile to own build-time dependencies. Keep it outside
the application workspace's runtime graph. Locate fetched data via Cargo
metadata and read the packaged files directly. A build dependency is available
to a build script, not automatically to the consuming compiler. No per-crate
registration script is required.

```toml
# Tooling manifest
[build-dependencies]
effectstubs-std = "0.1"
effectstubs-example-config = "0.3"
```

```toml
# Inside the published effectstubs-example-config package
[package.metadata.effectstubs]
schema = 1
subject = "example-config"
source = "crates.io"
versions = ">=1.4, <1.5"
root = "stubs/lib.rsfx"
```

```text
extern crate example_config {
    #[effects(fs::Read, Blocking)]
    fn load;

    #[unknown]
    fn refresh;
}
```

The example is a candidate claim for §6. Version the stub independently of
the subject. Include a minimal library target and explicitly package the
manifest, stub files and evidence index. Inspect the packaged archive in a
second project. Reject absolute paths, escaping includes, duplicate declarations
and unsupported schemas. Treat stub descriptions as data. Do not execute
publisher-supplied verification code during an audit.

The first grammar accepts qualified module paths, inherent and qualified trait
members, phase names and finite effect lists. Allow optional signatures as
drift assertions. Reject ambiguous matches. Later versions add callback rows
and predicates over explicit model state. Never ignore an unfamiliar predicate.

1. Resolve the exact subject source, version and target. For the standard
   library use the compiler commit and target. Match feature conditions,
   including disabled features, and build configuration. A renamed dependency
   retains its original package identity.
2. Select an explicit reviewed override, then a native contract, then a
   matching external description, then a bundled fallback. Report conflicting
   candidates at the same priority. Record superseded claims and require a
   reason for weakening one. A missing item stays unknown.
3. Validate evidence against the exact build independently of the version
   range. A compatible assertion may survive a patch release. Verification
   evidence cannot transfer to different code by version range alone.
4. Report distinct resolved external definitions with accepted phase contracts
   over distinct referenced external definitions, plus unresolved dispatch
   sites separately. Whole-library coverage uses a separate denominator.

`stub init --used-only` emits unknown declarations. `stub validate` binds
them and checks optional signatures. `stub check-drift` compares supported
configurations and detects removals, feature changes and new uncovered items.
An author reviews inferred candidates, runs §6 and publishes with Cargo.
Consumers pin the package, fetch once and rerun offline. Withdraw a bad claim
by publishing a correction and invalidating its evidence in local policy.
A lockfile update remains an explicit consumer decision.

## 6. Verification machinery (G3)

Check the real subject body against the proposed contract. Substituting the
subject's own stub would prove the claim by assumption. Keep a dependency
graph of discharged summaries and axioms. Check mutually recursive groups
together or leave them unresolved. Never accept circular attestations.

Consider `load(path, create)`. It reads a file and writes defaults on a
failed read when `create` is true. The §5 stub omits the write.

1. Infer a conservative upper bound independently of the claim. Discharge
   inclusion only if all relevant gaps close under recorded assumptions.
   Otherwise slice backwards from a potentially forbidden operation.
2. Model the read as an attempted read with symbolic success or failure.
   Preserve relevant mutation, aliasing, error values, callbacks and cleanup.
   A model that always succeeds hides the bug. Record foreign boundaries as
   axioms. A descriptor alone cannot distinguish files from sockets.
3. Generate a [Kani harness][kani] with arbitrary valid inputs. Substitute
   lower-level operations through [function stubs][stubs]. Assert failure
   on entry to a forbidden write before modelling its return. Check that
   the harness reaches both read outcomes. Run with and without the mutation
   that adds the write.
4. For remaining path questions, compare the bounded harness with a MIR
   interpreter that sends path conditions to a satisfiability modulo theories
   (SMT) solver. Here the query is `valid(path) && read_failed && create`.
   A satisfying model supplies a candidate. Replay it against a disposable
   fixture and capture the attempted write. A failed replay calls for model
   refinement or an inconclusive result.
5. Retain inputs, trace, bounds and assumptions. An unsatisfiable query
   excludes only the paths represented by that encoding. Incomplete loop
   unwinding, unsupported operations, timeouts and solver uncertainty must
   never yield an unrestricted claim.

[Seer][seer] demonstrates symbolic execution over a Miri fork. Use it as
prior art. [Miri][miri] can exercise supported concrete witnesses, but one
execution cannot prove absence and some platform calls need native replay.
Start with Kani to measure how many obligations require a custom interpreter.
Compare identical fixtures, coverage, time and peak memory before committing
to the maintenance cost. Consider Polean for independent solver lemmas only
after checking its supported fragment. No external prover gates ordinary use.

Record evidence per definition and phase. Keep trust decisions separate from
the result. An assertion, an observed trace and an axiomatic boundary remain
distinct. A bounded pass must name its input domain and bounds. Reserve
`verified` for complete discharge relative to enumerated assumptions with a
reviewed correspondence argument. Record a replayed contradiction as
`refuted`. Retain unresolved candidates as `inconclusive`.

Publish a versioned index containing the subject and dependency digests,
target, features, compiler, contract and model digests, backend version,
bounds, obligations, outcomes and links to replay material. Redact local
paths and exclude private inputs. A signature authenticates the publisher
only. Recheck the index locally and reject mismatches. Consumers may require
local replay. Refutations take precedence over older positive evidence.

## 7. Acceptance and operation

All obligations remain open. Retain fixtures and machine-readable results
with the implementation change. A passing example covers its own build only.

| Obligation                  | Method and discharge condition                                                                                                    | Limit or negative control                                                                                    |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| V1 · G1 · propagation       | Generate small cyclic graphs and compare the fixed point with exhaustive reachability. Check monotonicity and order independence. | Add an unknown edge. No strict exclusion may improve. This checks the solver separately from MIR extraction. |
| V2 · G2 · extraction        | Compare compiler fixtures with hand-labelled spans for poll, cancellation, cleanup and callbacks.                                 | Move the same blocking call between construction and drop. Require the report to move with it.               |
| V3 · G3 · binding           | Install two subject versions and test aliases, feature pairs, targets and offline reuse.                                          | Swap evidence digests and remove a packaged file. Both must lose coverage.                                   |
| V4 · G3 · verification      | Retain the write witness, corrected bound and a clean control. Require reachability of the error path.                            | Force timeout and insufficient unwinding. Neither may pass as verified.                                      |
| V5 · G4 · extraction advice | Replay a fixed corpus before and after lifting an input. Compare outputs and unresolved edges.                                    | Add a second ambient read. The report must withdraw the single-cut claim.                                    |

Measure wall time and peak memory against plain `cargo check` on the same
revision, target, hardware and features. Separate cold, no-change and
one-function edits. Report repeated measurements, toolchain setup cost,
cache hit rate and unresolved sites. Keep verification costs separate.
Use the results to settle Q2 before making any default performance promise.

Pin schema versions independently for summaries, policies and evidence.
Invalidate disposable caches on incompatibility. Preserve old baselines for
review and request explicit regeneration. On a compiler upgrade, rerun V1–V4
and compare coverage before accepting the pin. Roll back by restoring the
previous compatible toolchain and tooling lockfile. If analysis fails, CI
reports failure while ordinary Rust builds remain available.

## 8. Deferred handlers and decision ownership

Only revisit execution semantics if users still need substitution after
explicit input extraction. Compare explicit capability passing with generated
handler dictionaries on one example. Lower before borrow checking and test
cancellation, lifetimes and cleanup. A post-analysis callback cannot ask Rust
to type-check a newly invented calling convention automatically. Single-shot
resumption requires a separate design for ownership across suspension.
Multi-shot continuation capture remains outside this proposal.

Maintainers should record architecture decisions on driver compatibility,
package discovery and evidence semantics before freezing each interface.
If coverage or cost defeats a trial, return the affected G1–G4 claim to the
sponsor and revise the roadmap. Preserve the last working audit throughout.

[cargo]: https://doc.rust-lang.org/cargo/reference/config.html#buildrustc-workspace-wrapper
[driver]: https://rustc-dev-guide.rust-lang.org/rustc-driver/intro.html
[metadata]: https://doc.rust-lang.org/cargo/commands/cargo-metadata.html
[macro]: https://rustc-dev-guide.rust-lang.org/macro-expansion.html
[pep]: https://peps.python.org/pep-0561/
[kani]: https://github.com/model-checking/kani
[stubs]: https://model-checking.github.io/kani/reference/attributes.html
[seer]: https://github.com/dwrensha/seer
[miri]: https://github.com/rust-lang/miri
