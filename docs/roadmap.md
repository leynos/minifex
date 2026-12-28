# Minifex roadmap

This proposal tests the goals in [terms of reference](terms-of-reference.md)
revision 0.1 §5. G1–G3 come from the brief. G4 remains provisional. Each phase
tests an idea, each step resolves a delivery question and each task supplies
reviewable evidence. The numbers express dependencies without promising dates.

References point to the [technical design](design.md) revision 0.1. Record
accepted architecture decisions under `docs/adrs/` following the
[documentation style guide](documentation-style-guide.md). All tasks remain
open. Include unit and behavioural tests in each change. Retain the last
usable command if a later experiment fails.

## 1. Trace a hidden dependency in an existing project

Idea: one accurate source path can help a developer isolate a clock dependency
before any application author writes an annotation.

Goals: G1. Resolve compiler access first because every later report relies on
the same call and source identities.

Validation: observe the G1 trial. If the developer needs compiler knowledge to
find the editable call, revise the explanation before adding policies.

### 1.1. Establish the compiler boundary

Can the pinned nightly expose a source-backed call and an implicit drop?
The result determines the minimum supported driver contract.

- [ ] 1.1.1. Qualify a workspace wrapper on the pinned toolchain. See
  design.md §§1 and 3.
  - Success: pass probes and a nested outer wrapper, reject a mismatched
    compiler and leave ordinary Cargo output intact.
- [ ] 1.1.2. Export owned phase and span records from a fixture crate. See
  design.md §§3–4.
  - Requires 1.1.1.
  - Success: locate a clock read through a helper and a cleanup call, or
    record the missing phase and withhold the corresponding claim.

### 1.2. Deliver the first audit

Can a developer remove a shared dependency without suppressing other paths?
This sets the explanation format for later checks.

- [ ] 1.2.1. Compute recursive summaries and explain clock reads using a
  minimal bundled contract. See design.md §§4 and 7, V1.
  - Requires 1.1.2.
  - Success: generated cyclic graphs agree with the reachability oracle.
- [ ] 1.2.2. Ship the unannotated audit with text and JSON output. See
  design.md §§2–3.
  - Requires 1.2.1.
  - Success: repeat the G1 trial with a missing summary and a warm build.
    Neither run silently loses an edge.

## 2. Keep blocking and allocation out of selected paths

Idea: a reviewer can prevent an unwanted operation from returning without
requiring a clean audit of the whole workspace.

Goals: G2 and G1. Protect the first refactoring and demonstrate a second use
for the same call graph before expanding the contract ecosystem.

Validation: seed a blocking poll and a cold allocation in separate changes.
Ask a reviewer to identify the affected phase and distinguish a coverage loss.

### 2.1. Separate execution phases

Can a policy charge work to the phase that performs it? The result determines
which profiles can support strict checks.

- [ ] 2.1.1. Propagate callbacks, lazy iteration and future phases, including
  cancellation. See design.md §§4 and 7, V2.
  - Requires 1.2.1.
  - Success: moving an operation between poll and drop moves the finding.
- [ ] 2.1.2. Add scoped blocking and heap allocation restrictions with
  explicit treatment of gaps. See design.md §§2 and 4.
  - Requires 1.2.2 and 2.1.1.
  - Success: unknown dispatch cannot satisfy strict exclusion. A clean
    sibling entry point still passes.

### 2.2. Make changes reviewable

Can CI distinguish a new dependency from a better description of an old one?
Use the result to settle the baseline format and propose a budget for Q2.

- [ ] 2.2.1. Implement baseline comparison and exit codes. See design.md §2.
  - Requires 2.1.2.
  - Success: distinguish changed evidence, changed code and ambiguous
    attribution. Never overwrite a reviewed baseline.
- [ ] 2.2.2. Exercise end-to-end combinations of cache state, panic strategy,
  policy and wrapper nesting. See design.md §§3 and 7.
  - Requires 2.2.1.
  - Success: retain the configuration matrix, plain Cargo controls and cold,
    warm and edited build measurements. Explain missing observations.

## 3. Share effectstubs between independent projects

Idea: a third party can close a real coverage gap without changing upstream
code or adding production dependencies.

Goals: G3 and G2. Establish binding and drift detection before investing in
proofs about the wrong build.

Validation: repeat G3 in a second checkout with a packaged fixture. Compare
unresolved calls before and after installation and after a feature change.

### 3.1. Bind a published description

Can two versions coexist without borrowing one another's contracts?
The answer determines whether the package format is fit for wider trials.

- [ ] 3.1.1. Parse and bind the first `.rsfx` grammar, including unknown
  items and optional signature checks. See design.md §5.
  - Requires 1.2.2.
  - Success: reject ambiguous members, escaping paths and unknown predicates.
- [ ] 3.1.2. Package standard-library and third-party examples through the
  tooling manifest. See design.md §§5 and 7, V3.
  - Requires 3.1.1.
  - Success: install from a test registry, fetch once and check offline with
    two versions, aliases and a target mismatch. Compare runtime graphs.

### 3.2. Maintain coverage through upgrades

Can a stub author distinguish drift from legitimately uncovered code? Use the
result to select the next library under Q1.

- [ ] 3.2.1. Generate used-only skeletons and coverage reports. See
  design.md §5.
  - Requires 3.1.2.
  - Success: repeated calls count once and unresolved dispatch stays visible.
- [ ] 3.2.2. Deliver drift checks and reviewed override history. See
  design.md §§2 and 5.
  - Requires 3.2.1 and 2.2.1.
  - Success: removing an item, changing features and weakening an override
    produce distinct review records.

## 4. Check and distribute evidence for stub claims

Idea: a maintainer can refute an inaccurate contract once and share evidence
without making every developer run a solver.

Goals: G3. A working distribution path gives the verifier a concrete consumer.

Validation: a reviewer reproduces the failed-read witness, inspects the
corrected claim and rejects stale evidence without running a proof locally.

### 4.1. Challenge a read-only claim

Can restricted harnesses settle useful obligations? Compare residual gaps
before deciding whether to maintain a symbolic interpreter.

- [ ] 4.1.1. Generate the bounded harness and concrete replay for the
  configuration loader. See design.md §§6–7, V4.
  - Requires 3.1.2.
  - Success: exercise both read outcomes and refute the missing write.
    Reject a vacuous harness and report insufficient bounds.
- [ ] 4.1.2. Compare path-sensitive SMT queries with the bounded backend on
  the same corpus. See design.md §6.
  - Requires 4.1.1.
  - Success: record replay failures, unsupported paths, time and memory.
    Retain the simpler backend unless extra coverage justifies the cost.

### 4.2. Preserve the conditions of a result

Can consumers audit assumptions and withdraw a stale result? This informs Q3.

- [ ] 4.2.1. Publish and consume per-phase evidence indexes. See design.md
  §§5–7, V3 and V4.
  - Requires 3.2.2 and 4.1.1.
  - Success: invalidate changed models, code, bounds and targets. Reject
    circular evidence and preserve a refutation across an offline rerun.

## 5. Guide extraction and express reusable contracts

Idea: developers can move ambient inputs to a host boundary and protect the
remaining calculation without rewriting it around a runtime.

Goals: G1, G2 and provisional G4. This work can proceed alongside verification.

Validation: compare two candidate cuts in a real extraction rehearsal. Record
whether the advice changes the chosen boundary and which dependencies remain.

### 5.1. Rank interventions

Does removing a shared input actually free the reported callers? Use the
replay trial to decide whether to extend extraction advice.

- [ ] 5.1.1. Rank cuts and report residual host operations. See design.md
  §§2 and 7, V5.
  - Requires 2.2.1 and 3.2.1.
  - Success: a second clock read prevents a false recommendation. Replay
    the extracted calculation against the original corpus.

### 5.2. Preserve higher-order contracts

Can annotations preserve callback effects across a library boundary? The
result determines the supported subset of the macro language.

- [ ] 5.2.1. Lower attribute contracts and inline type macros into checked
  rows and ordinary signatures. See design.md §4.
  - Requires 2.1.2 and 3.1.1.
  - Success: check a generic callback in a second crate, reject a wider
    trait implementation and diagnose unsupported alias erasure.
- [ ] 5.2.2. Match callback rows in external stubs. See design.md §§4–5.
  - Requires 5.2.1 and 3.2.2.
  - Success: a lazy adapter incurs the callback effect on consumption.
    An unknown callback remains unresolved.

## 6. Deferred extensions after developer tooling

Idea: operational substitution earns its cost only if explicit input
extraction leaves a demonstrated user problem.

Goals: G1 and G4, conditional on sponsor approval. No earlier release depends
on this phase.

Validation: compare the same use case with explicit parameters and a handler.
Stop if the simpler approach meets the need.

### 6.1. Decide whether to support algebraic handlers

Can a scoped handler simplify a real consumer while preserving Rust ownership
and ordinary compilation? A negative result closes this phase.

- [ ] 6.1.1. Record a go or stop decision using the extraction rehearsal and
  a capability-passing prototype. See design.md §8.
  - Requires 4.2.1, 5.1.1 and 5.2.2.
  - Success: document the user benefit, diagnostics, compile cost, lifetime
    behaviour and cancellation semantics. Require a separate proposal for
    resumable effects.
