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

## Next implementation scope

Phase 02 should fix the affected specification parameters, then implement
installment allocation and accounting with explicit liabilities and pool
advances. Add stored circle terms, roles, attestations, enrollment, and lifecycle
entry points only with the required policy and authorization checks in place.
Tests remain pending an explicit request; Testnet lifecycle work is a later milestone.

## Decisions required before affected behavior

| Area | Unresolved rule or parameter |
| --- | --- |
| Calendar | Exact UTC times, cutoff equality, whether "30th/month-end" means the 30th in 31-day months, and one-month opening convention. March 1 minus two days is February 28 in leap years; the plan's February 27 example must be clarified before scheduling. |
| Atomic units | Exact per-period fee/reward/installment remainder allocation and interest rounding. Phase 01 calculates exact full-circle totals only. |
| Deadline processing | Penalty recurrence on successive deadlines, partial-payment allocation, cure/suspension ordering, and handling payments arriving exactly at a deadline. |
| Default and loans | Exact day-90 anchor, partial-month simple-interest convention, and allocation of repayments to covered installments and charges without double counting. |
| Pool and refunds | Withdrawal floor, protocol-surplus policy, earned-credit timing, and refund settlement when the reserve is insufficient. |
| Attestations | Signature format/domain, replay protection, issuer rotation/revocation, validity duration, and stored vs derived duration-specific limits. |
| Operations | Permissionless vs restricted deadline/payout calls, keeper incentives, bounded deadline batches, pause semantics, and role governance. |
| Fee sponsorship | Relayer selection/version, user authorization, fee caps, and disclosure independent of circle fees. |

## Deployment and evidence limits

No deployment, signature, transfer, invocation, simulation, or network-state
inspection was performed. Testnet/Mainnet asset issuers, SAC contracts, RPCs,
passphrases, and role identities are deliberately unset in the draft inventories.
The nine templates are not created or scheduled circles. Successful compilation
does not establish runtime correctness, security, or release readiness.

Git status could not be read: the exposed `.git` directory was not recognized as
repository metadata in this environment. No repository initialization or commit
was attempted. The evidence record lists the files changed during this session.
