# Minifex terms of reference

Draft 0.1 for maintainer review, 28 December 2026. This document records the
product brief. The [technical design](design.md) proposes a solution and the
[roadmap](roadmap.md) proposes the order of delivery. No capability described
here has shipped.

## 1. Why Minifex exists

A developer changes a discount calculation. Its signature still takes an order
and returns a price, yet the test now fails at midnight. Three calls down, a
helper reads the system clock. A second developer updates a decoder and finds
that the error path now allocates. The happy-path benchmark looks unchanged.

Both developers need to know which operation introduced the dependency, how it
reaches their code and where to intervene. Once they fix it, they want the next
change to explain itself in review. Neither should have to annotate every
dependency or learn a new programming language first.

These are motivating scenarios from the project brief, not field observations.
The initial [project guides](contents.md) describe a Rust scaffold. The
[testing guide](reliable-testing-in-rust-via-dependency-injection.md) explains
how to inject dependencies. Finding the right place to do so remains manual.

## 2. Domain and limits of the claim

An *effect* describes an operation a computation may perform, such as consulting
the wall clock. A *contract* bounds those operations for a named execution
phase. A *stub* supplies a contract outside the implementation. A *policy*
expresses which operations matter to a caller. *Coverage* measures how much
of the selected boundary the analysis can account for.

An operation may be possible, observed on a run, or excluded under stated
assumptions. Readers must be able to tell which claim they have. An unresolved
callback can invalidate an exclusion. A test that never observed a write says
little about an untested recovery path.

## 3. Existing approaches

A profiler locates expensive work in a measured workload. A test can reproduce
a particular failure. A dependency graph identifies which packages participate.
A reviewer can combine all three and still miss a destructor that blocks during
cancellation. Minifex should connect a caller to the operation and explain how
much of that connection rests on someone else's assertions.

[PEP 561](https://peps.python.org/pep-0561/) gives Python users a precedent for
installing third-party interface descriptions independently. Rust users also
need to distinguish builds of the same package with different features and
targets. A contract for one build can mislead users of another.

## 4. Users and decisions

- A Rust application developer wants to find a useful first change in an
  existing project. A report consisting mainly of missing annotations fails
  this user.
- A library maintainer wants to protect a public operation during dependency
  upgrades. A reviewer needs to distinguish changed behaviour from improved
  knowledge of old behaviour.
- A stub author wants to describe upstream code once, check the description
  and withdraw stale evidence without waiting for an upstream release.
- A workspace owner decides which assertions to accept and which gaps block
  continuous integration (CI). Minifex maintainers own the meaning of its
  claims, supported configurations and release criteria. The project sponsor
  decides changes to product scope and priority.

## 5. Jobs and goals

The brief sets G1–G3. G4 is a provisional interpretation of the reuse question.
The examples below define proposed acceptance trials, pending maintainer review.

- **G1. Find and isolate hidden dependencies.** Given failing date-sensitive
  tests, locate the shared clock read, pass a date into the calculation and
  test the result without setting the machine clock.
- **G2. Protect sensitive paths.** Given a decoder upgrade or asynchronous
  handler change, identify newly possible allocation or blocking and keep the
  agreed restriction in force across subsequent edits.
- **G3. Share credible contracts.** Given an unmodified dependency, reuse an
  independently published description, inspect its basis and detect a
  counterexample or loss of coverage after an upgrade.
- **G4. Assess extraction.** Given a proposed worker or reusable library,
  identify ambient inputs and resources that must stay with the host. Let a
  developer compare two candidate boundaries before committing to a rewrite.

## 6. Scope and exclusions

The first usable product must explain existing Rust code without source edits.
It should support gradual enforcement, reviewable baselines, standard-library
and third-party effectstubs, and independent checks of their claims. Developers
should be able to adopt one restriction on one entry point.

Finding a clock read does not establish that code is untestable. Excluding
known effects alone cannot certify purity, portability, cache correctness,
serializability, real-time deadlines or deterministic replay. Minifex will
neither sandbox dependencies nor distribute work automatically.

Algebraic handlers change how operations execute. They remain an optional
research direction after the tooling proves useful. No audit, stub or
verification milestone depends on their delivery.

## 7. Evidence of success

No user trial, performance baseline or resource budget exists yet. Each owner
below records the build identity, inputs, observations and failures. Fixture
checks establish correctness on those examples. Maintainers must separately
observe whether developers can use the results unaided.

| Goal | Proposed acceptance trial and target                                                                                                              | Evidence owner and record                                                            |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| G1   | A newcomer locates the shared clock from an unannotated checkout and removes both affected paths without hiding an unrelated read.                | Tooling maintainer records the session and before/after reports.                     |
| G2   | A reviewer identifies the cold allocation and blocking poll in seeded changes, accepts a clean control and sees coverage loss separately.         | Integration maintainer retains the review decisions and CI diff.                     |
| G3   | A second project consumes a published fixture offline after fetching it. A false read-only claim fails and a feature change invalidates evidence. | Stub maintainer retains the package, counterexample and resolution log.              |
| G4   | An extraction rehearsal isolates a host input and produces matching results on the replay corpus. Unsupported dependencies remain visible.        | Application maintainer records the patch, output comparison and remaining obstacles. |

## 8. Constraints and assumptions

Preserve the [compiler policy](polonius.md) and the user's ordinary build.
Existing consumers should need no runtime dependency or upstream patches.
Keep expensive verification optional. Evidence must identify the code and
configuration it covers. A missing model must never silently imply permission
to claim absence.

The compiler must expose enough information to recover useful paths. Stub
authors must be able to maintain descriptions across releases. Both assumptions
remain open at this revision. If either fails, narrow the advertised coverage
and repeat G1 and G3 before extending the product.

## 9. Decisions still open

- **Q1.** Which targets and libraries merit support first? Maintainers should
  compare unresolved calls on volunteered projects before promising coverage.
- **Q2.** What overhead will developers tolerate? The tooling maintainer should
  measure cold and warm runs against the same project before proposing a
  default CI budget. Until then, keep checks opt-in.
- **Q3.** Which evidence may satisfy a strict policy? Workspace owners need
  examples of asserted, bounded and independently checked claims before
  maintainers freeze a default trust policy.
- **Q4.** Does extraction advice change a real refactoring decision? The
  sponsor should review the G4 rehearsal before funding automated rewrites.

This draft supports exploratory implementation. Record decisions about compiler
coupling, distribution and evidence compatibility before stabilizing those
interfaces. Changes to a goal or claim require sponsor review here and a check
of the corresponding design obligations and roadmap tasks.
