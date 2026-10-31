# Implementation status

Updated: 2026-10-31 (Africa/Nairobi)

## Phase 01 — foundation complete

Phase 01 covers the initial contract scaffold, confirmed read-only product terms,
version-enforced build workflow, separate draft network inventories, and project
records. The financial lifecycle remains unimplemented.

- Read AGENTS.md, the protocol plan, this status file, and both record READMEs.
  The requested `docs/evidencde/README.md` was interpreted as `docs/evidence/README.md`.
- Added `contracts/rosca`: validated durations, payout grid, slot rates, separate
  full-circle base/fee/reward/member totals, and nine opening templates.
- Preserved the Hello World starter. No tests were added or run.
- Retained SDK 28.0.0 and OpenZeppelin 0.8.0 pins. OpenZeppelin is not yet linked
  into the RoSCA crate. Cargo.lock changed only to include the new local crate.
- Enforced rustc/Cargo 1.99.1 and Stellar CLI 28.1.0 through the build wrapper.
- Confirmed slot 1 unlocks after two fully paid circles; aligned plan sections
  2.5 and 10 with the user's decision. Slot 2 has no completion-count restriction.
- Built both workspace WASM contracts successfully with
  `bash scripts/build.sh` → `stellar contract build --locked`.

Records: [foundation decision](decisions/0001-phase-01-foundation.md),
[enrollment decision](decisions/0002-slot-1-experience.md),
[files and actual validation evidence](evidence/0001-phase-01-foundation.md).

## Phase 02 — installment and accounting core implemented

- Added read-only `installment`, `schedule`, `funding`, and `refund_quote` entry
  points alongside the Phase 01 views. Periods are one-based; no dates or
  enrolled circles are created.
- Confirmed earliest-period atomic remainders, allocating base, fees, and rewards
  separately. Current regular schedules already divide exactly.
- Confirmed that a covered installment remains fully owed, including its fee.
  Cash advances and unpaid fee receivables are separate; collected fee cash is
  recognized only on receipt.
- Confirmed that discounts only reduce member pay-in. The member pays $28.80 in
  the six-month $180 slot-6 example; the pool supplies $1.20 of payout funding.
- Changed the pre-payout default refund rule at the user's explicit direction:
  credit actual member-paid USDC only, excluding discount subsidies and advances.
  The example starts with $28.80 of credit before applicable charges. Updated
  the plan and AGENTS.md together.
- Added a pure Rust accounting kernel with immutable checked transitions for
  reserve top-ups, full contributions, pool coverage, reward subsidies, and
  advance/fee collection. Funded cash buckets reconcile separately from
  receivables and cumulative counters. These calculations neither store state
  nor establish actual token balances.
- Tests remain pending an explicit request. No transaction was broadcast.
- Built both workspace WASM contracts successfully with `bash scripts/build.sh`;
  final formatting and Git whitespace checks passed. This is compilation/source
  evidence only; no runtime accounting or lifecycle checks were executed.

Records: [allocation/accounting decision](decisions/0003-phase-02-accounting.md),
[actual-payment refund decision](decisions/0004-actual-payment-refund-credit.md),
[files and actual validation evidence](evidence/0002-phase-02-accounting.md).

## Next implementation scope

Implement stored immutable circle terms and explicit dated schedules, then roles,
attestations, enrollment, and authorized token/accounting transitions. Resolve
each affected rule interactively before coding that behavior. Stored lifecycle
entry points must enforce actual token transfers, authorization, installment
identity, and idempotency; the pure kernel does not supply those controls.
Default/loan calculations, refund settlement, payout execution, aggregate
deadline processing, surplus withdrawal, and fee sponsorship remain pending.
Testnet lifecycle work is a later milestone.

## Decisions required before affected behavior

| Area | Unresolved rule or parameter |
| --- | --- |
| Calendar | Exact UTC times, cutoff equality, whether "30th/month-end" means the 30th in 31-day months, and one-month opening convention. March 1 minus two days is February 28 in leap years; the plan's February 27 example must be clarified before scheduling. |
| Atomic units | Installment/component/distributed-charge remainders are resolved: earliest periods. Interest accrual rounding still needs a rule. |
| Deadline processing | Penalty recurrence on successive deadlines, partial-payment allocation, cure/suspension ordering, and handling payments arriving exactly at a deadline. |
| Default and loans | Exact day-90 anchor, partial-month simple-interest convention, and allocation of repayments to covered installments and charges without double counting. |
| Pool and refunds | Withdrawal floor, protocol-surplus policy, applicable-charge treatment at default, and refund settlement when the reserve is insufficient. Refund credit is now actual member payments only; pool subsidies/advances are excluded. |
| Attestations | Signature format/domain, replay protection, issuer rotation/revocation, validity duration, and stored vs derived duration-specific limits. |
| Operations | Permissionless vs restricted deadline/payout calls, keeper incentives, bounded deadline batches, pause semantics, and role governance. |
| Fee sponsorship | Relayer selection/version, user authorization, fee caps, and disclosure independent of circle fees. |

## Deployment and evidence limits

No deployment, signature, transfer, invocation, simulation, or live network-state
inspection was performed. Testnet/Mainnet asset issuers, SAC contracts, RPCs,
passphrases, and role identities remain unset in the draft inventories. The nine
templates are not created or scheduled circles. Successful compilation does not
establish runtime correctness, security, or release readiness.

Git status is readable in Phase 02 and the working tree was clean before these
changes. The Phase 01 Git limitation is historical. No repository initialization,
staging, or commit was performed. The evidence record lists this session's files.
