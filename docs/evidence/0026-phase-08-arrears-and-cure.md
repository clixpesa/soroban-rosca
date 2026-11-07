# 0026: Phase 08 arrears engine

Date: 2026-11-07 (Africa/Nairobi)

Implemented persistent enrollment-local episodes, scheduled missed-deadline
catch-up, at-most-two penalty assessments, consecutive-miss suspension, frozen
simple daily fees with completed-day/30-day limits, separate fractional carries,
economic-time charge ordering, refund offsets and exact-boundary cure. Added
bounded record maintenance and a per-member unresolved episode aggregate.

Native tests cover inclusive deadline equality; two assessments and daily limits;
delayed versus incremental processing; partial-payment assessment bases;
exact-day-90 cure and independent subsequent episodes; oldest-due tie ordering;
and fractional carry. Payment-path integration and observed command outcomes are
recorded by the phase's final evidence update. No public transaction was signed
or broadcast; source implementation and native fixtures do not establish public
Testnet or audit results.

SDK research used Context7 `/stellar/rs-soroban-sdk`, with the official SDK sources
for [ledger test setters](https://github.com/stellar/rs-soroban-sdk/blob/main/soroban-sdk/src/ledger.rs)
and [persistent storage TTL](https://github.com/stellar/rs-soroban-sdk/blob/main/soroban-sdk/src/storage.rs).
Existing pinned SDK versions were retained.

Payment integration adds member-authorized `pay_arrears` with immutable request
identities, oldest-overdue installment allocation, then oldest-due charge
allocation and exact receipt breakdowns. On-time payments and completion catch
up first; all overdue installments and accrued charges must clear for cure.
New joins check a persistent member aggregate even for charge-only episodes.
Charge cash enters pool cash without incrementing service-fee income.

Validation: `cargo test -p rosca --locked` passed all 16 native cases. This includes
six focused arrears-engine tests and three integrated token/payment tests for
oldest-first allocation/retries, charge-only join/completion blocking, and an
actual-cash full cure exactly at day 90. `cargo fmt --all` and `git diff --check`
completed. The future default-conversion helper remains temporarily unused until
Phase 11 integration. No network writes, build, deployment or live scenario is
claimed for this phase.
