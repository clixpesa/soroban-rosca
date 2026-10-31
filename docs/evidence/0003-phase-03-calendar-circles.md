# 0003: Phase 03 calendar, circle records, and build evidence

Date: 2026-10-31 (Africa/Nairobi)

Scope: deterministic explicit calendars and immutable circle catalogue storage.
This is source-inspection and compilation evidence, not runtime calendar,
authorization, archival, accounting, security-audit, or deployment evidence.

## Inputs and confirmed decisions

Read AGENTS.md, the protocol plan, status, prior decisions/evidence and their
indexes, existing sources, network inventories, and build configuration. The
working tree was clean before Phase 03 edits.

The user confirmed UTC midnight, joining strictly before cutoff, payouts on the
30th even in 31-day months, February rollover to March 1, and deadlines exactly
48 hours earlier, including February 28 in leap years. The user then explicitly
changed the opening rule so November 15 opens October 15, and confirmed one
calendar month before each cohort rather than exactly equal enrollment day
counts. The November 1 and 15 examples have 45 and 47 days respectively.
Decisions [0005](../decisions/0005-phase-03-calendar.md) and
[0006](../decisions/0006-phase-03-circle-records.md) distinguish product choices
from storage/authorization implementation decisions.

## Sources and dependency handling

Applied the Context7 skill, resolved `/stellar/rs-soroban-sdk`, and retrieved
official documentation for ledger timestamps, persistent/instance storage and
TTL, constructor authorization, and typed events:

- [Ledger documentation](https://github.com/stellar/rs-soroban-sdk/blob/main/_autodocs/api-reference/ledger.md)
- [Storage documentation](https://github.com/stellar/rs-soroban-sdk/blob/main/_autodocs/api-reference/storage.md)
- [Constructor/environment documentation](https://github.com/stellar/rs-soroban-sdk/blob/main/_autodocs/api-reference/env.md)
- [Event documentation](https://github.com/stellar/rs-soroban-sdk/blob/main/_autodocs/api-reference/events.md)

Checked APIs against locally installed pinned SDK 28.0.0, including
`Ledger::timestamp`, persistent `get`/`has`/`set`/`extend_ttl`, `Storage::max_ttl`,
instance `extend_ttl`, and constructor/event macros. Stellar Raven retrieved
the official [state archival documentation](https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/state-archival).
Persistent identity survives archival; restoration and real network behavior
were not exercised. SDK/OpenZeppelin versions, Cargo.lock, toolchain/build
wrapper, both network inventories, and the starter contract were unchanged.

## Implemented behavior and boundaries

- `calendar` validates duration and cohort, computes bounded Gregorian dates
  with the century-aware leap-year rule, and returns opening, cohort, cutoff,
  and each round's explicit timestamps. Its year arithmetic is constant time;
  round generation is bounded by twelve. Every derived date must fit 1970–9999.
- Opening preserves the previous month's cohort day (1 or 15). Payouts and
  cutoffs use nominal payout months; February rollover does not shift March's
  own round. Deadlines subtract 172,800 seconds from actual payout timestamps.
- `__constructor(operator)` configures a fixed circle creator. Every
  `create_circle` requires that operator's authorization. No full role framework,
  assessor, treasury, pause, upgrade, or operator replacement is introduced.
- Each circle has an opaque 32-byte ID and one immutable persistent record,
  including all original request values, all slots' financial terms, all round
  dates, creation time, and schema/calendar versions. Matching retries use the
  original snapshots before checking current cutoff; conflicting retries fail.
  Multiple IDs may share terms/cohort. New creation must precede cutoff.
- `circle`, `circle_terms`, and `circle_installment` read stored records.
  Installments use snapshotted component totals and existing exact allocation.
  Typed operator-configuration and circle-creation events support auditability.
  There is no unbounded circle vector or listing.
- `extend_circle` is permissionless and bounded to an existing record and the
  instance/code. It extends TTL toward the network maximum below a half-maximum
  threshold. Creation/retries also maintain TTL. Retrieval does not extend it.
  TTL uses ledgers; calendar timestamps use Unix seconds.

Independent agents performed source review of calendar arithmetic, slot/period
bounds, snapshot use, authorization, retry ordering, and storage semantics.
No actionable source issues were reported. The user-facing examples and day
counts were derived from the calendar rules; they were not executed test cases.
This does not establish runtime correctness or security.

No enrollment, deadline processing, penalties, default/interest, refund
settlement, token transfers, payout execution, or filled-circle successor
selection is implemented. Calendar payout timestamps alone do not prove funding
or eligibility. Launch templates remain unseeded; no live circles were created.

## Commands and observed results

| Command | Observed result |
| --- | --- |
| `git status --short` | Succeeded; initially clean. Final change manifest below. |
| `cargo fmt --package rosca` | Succeeded after source changes. |
| `cargo fmt --package rosca -- --check` | Passed after final opening-rule source changes. |
| `git diff --check` | Passed after source/documentation edits. |
| `bash scripts/build.sh` | Passed for both workspace contracts; rebuilt after the user's opening correction. |
| `sha256sum` and `wc -c` on final WASM files | Matched final CLI hashes and optimized byte sizes below. |
| `git diff --exit-code -- Cargo.toml Cargo.lock contracts/hello-world config scripts/build.sh` | Passed; these paths are unchanged. |

The wrapper enforced rustc/Cargo 1.99.1 and Stellar CLI 28.1.0 and used
`stellar contract build --locked`. No tests were added or run. No simulation,
contract invocation, signing, deployment, transfer, live network inspection,
staging, or commit was performed. No secrets or personal assessment data were
used. Constructor ABI now requires an operator for a future fresh deployment;
no migration or upgrade of an existing deployment was performed.

## Final WASM artifacts

| Artifact | Optimized size | SHA-256 |
| --- | ---: | --- |
| target/wasm32v1-none/release/rosca.wasm | 25,802 bytes | 45079bba476fb892680399fa3a97c9af52ed2d96b4f647a7361f493968e2bb74 |
| target/wasm32v1-none/release/hello_world.wasm | 633 bytes | d7ca95042e364820bbfc260b1ece7eab37ee0d18f15eee84d7eeadef1e76afe2 |

RoSCA exports: `__constructor`, `operator`, `calendar`, `create_circle`,
`circle`, `circle_terms`, `circle_installment`, `extend_circle`, `terms`,
`launch_templates`, `installment`, `schedule`, `funding`, and `refund_quote`.
Build output remains outside version control.

## Exact file manifest

New files:

- [contracts/rosca/src/calendar.rs](../../contracts/rosca/src/calendar.rs)
- [contracts/rosca/src/circle.rs](../../contracts/rosca/src/circle.rs)
- [docs/decisions/0005-phase-03-calendar.md](../decisions/0005-phase-03-calendar.md)
- [docs/decisions/0006-phase-03-circle-records.md](../decisions/0006-phase-03-circle-records.md)
- [docs/evidence/0003-phase-03-calendar-circles.md](0003-phase-03-calendar-circles.md)

Updated files:

- [AGENTS.md](../../AGENTS.md): confirmed calendar invariant.
- [README.md](../../README.md): current API, calendar, and storage boundaries.
- [contracts/rosca/src/lib.rs](../../contracts/rosca/src/lib.rs): constructor/API integration.
- [contracts/rosca/src/error.rs](../../contracts/rosca/src/error.rs): appended errors 10–16.
- [contracts/rosca/src/schedule.rs](../../contracts/rosca/src/schedule.rs): dated installment type and stored-terms reuse.
- [docs/ROSCA_PROTOCOL_PLAN.md](../ROSCA_PROTOCOL_PLAN.md): confirmed calendar and circle-record boundaries.
- [docs/status.md](../status.md): Phase 03 progress and remaining scope.
- [docs/decisions/README.md](../decisions/README.md): decision index.
- [docs/evidence/README.md](README.md): evidence index.

