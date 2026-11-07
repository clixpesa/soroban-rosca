# Remaining implementation: Phase 07 through Testnet testing

Date: 2026-11-07 (Africa/Nairobi)

Status: implementation authorized on 2026-11-07; phase progress and actual validation recorded in status.md; live transactions require specific authorization

The remaining work is the stored financial lifecycle, operational tooling, and
verification. Phase 06 provides activation and protected enrollment refunds in
source. It does not yet provide payouts, deadline funding groups, late/default
processing, or loans. Its latest evidence records no compilation or runtime
verification. Earlier successful builds do not validate the Phase 06 changes.

This roadmap follows the [protocol plan](ROSCA_PROTOCOL_PLAN.md), particularly
sections 4–5 and 10–11, and decisions
[0020](decisions/0020-deadline-funding-default-policy.md) through
[0025](decisions/0025-phase-06-activation-enrollment-refunds.md).
It proposes implementation order and acceptance criteria. It does not authorize
tests, signing, deployment, or live transactions. Those activities below are
future work, not work performed by this analysis.

## Progress as of 2026-11-07

Phases 07–14 have separate implementation commits. Phase 15 replaces the oversized
artifact with the user-authorized compact core/reserve/loan-manager trio and records native
and exact-WASM evidence. Phase 16 preparation supplies public identities and
unsigned deployment drafts; public signing, deployment, live simulation and real
calendar soak observations remain pending. See [status](status.md) and the latest
numbered evidence for actual results. The sections below retain the acceptance
criteria; they are not claims that every live release gate has passed.

## Current capability and important gaps

| Area | Present in source | Remaining work |
| --- | --- | --- |
| Product/calendar | Fixed terms, dated schedules, immutable circles, nine launch templates | Seed actual launch circles; operator successor workflow |
| Roles/assessment | Three-account roles, handover, pause, versioned assessments | Integrate lifecycle restrictions without changing assessor authority |
| Enrollment | Joins, combined nominal-month reservations, exits, mandatory cancellation | Preserve these guards as partial payments and debt are introduced |
| Payments | One full receipt per installment, strictly before unpaid deadlines | Cumulative partial payments, inclusive deadline, late settlement and allocation |
| Activation/refunds | Cutoff snapshots, escrow release, protected enrollment refund transfers | Verify behavior/resources; preserve ended enrollments' backing |
| Pool/accounting | Top-ups, cash buckets, pending discounts, arithmetic coverage methods | Persist actual coverage, commitments, recovery, charges, loans and liabilities |
| Payout/default | Read-only funding/refund quotes and vacancy schedules | Entitlements, transfers, defaults, group settlement and loans |
| Operations/evidence | Build wrapper and bounded TTL entry points | Reproducible pins, RoSCA tests, keeper, indexing, release/deployment workflow |

Concrete source seams to address together:

- [payment.rs](../contracts/rosca/src/payment.rs) identifies a payment by
  enrollment/period and considers an installment paid when a receipt exists.
  [enrollment.rs](../contracts/rosca/src/enrollment.rs) uses that representation
  for unpaid-deadline cleanup and exits; completion also depends on it.
  Partial payments require balances and separate retry receipts throughout.
- The new-join arrears check currently treats `deadline <= now` as overdue.
  The confirmed inclusive payment policy requires lateness strictly afterward.
  Completion and new-join eligibility must also account for required charges,
  loans, and enrollment-specific suspension once those exist.
- [accounting.rs](../contracts/rosca/src/accounting.rs) and circle reconciliation
  currently lack the full outgoing payout, group commitment, default refund,
  and loan lifecycle. Extend their invariants before connecting those transfers.
  Receivables remain noncash; commitments must not be counted as extra cash.
- [funding.rs](../contracts/rosca/src/funding.rs) and
  [refund.rs](../contracts/rosca/src/refund.rs) are quotes. Activation's pool
  positions are schedules. None establishes actual coverage or settlement.
- [scripts/build.sh](../scripts/build.sh) requires `config/toolchain.env`, but
  that local file is untracked and ignored by `*.env`. Make the nonsecret pins
  reproducible without weakening secret-file exclusions before relying on a
  clean-checkout build.

## Phase sequence

| Phase | Deliverable | Completion gate |
| --- | --- | --- |
| 07 | Cumulative obligations and partial/on-time payments | Exact component reconciliation and original-period cash attribution |
| 08 | Arrears, charges, suspension and cure | Deterministic catch-up and episode-local cure |
| 09 | Deadline funding groups and actual pool coverage | Complete aggregate requirements and uniquely reserved cash |
| 10 | Payout execution and pool-owned recovery | Whole-group funding gate and at-most-once slot settlement |
| 11 | Formal day-90 default and fixed refund claims | Correct cutoff snapshots, fee waiver, entitlement and debt separation |
| 12 | Loan interest and repayments | Principal-first allocation without compounding or duplicate recovery |
| 13 | Default-refund assignment and settlement | Normal/standalone fully funded groups; no duplicate claims |
| 14 | Keeper, operator/member tools and Testnet preparation | Repeatable operational workflow with complete discovery and retries |
| 15 | Local verification and release candidate | Recorded native/WASM lifecycle, authorization and resource evidence |
| 16 | Authorized public Testnet testing | Verified deployment and a published live scenario/evidence matrix |

These are dependency milestones, not estimates of equal effort. Phases 09–13
carry substantial accounting integration. No elapsed-time estimate is justified
before implementation and resource measurements. Operational scaffolding can
develop alongside contract work, but live release waits for the integrated gates.

## Phase 07 — cumulative obligations and partial payments

Depends on: Phase 06 source; reproducible nonsecret build pins.

- Store scheduled member contribution principal, service fee, actual cash paid,
  remaining components, promised discount, actual coverage and waiver status
  separately by enrollment and original period. Preserve immutable schedules.
- Add member-authorized payment request identities, exact retry receipts and
  cumulative proportional principal/fee allocation in atomic units. Reject
  conflicting retries and amounts that cannot be allocated to valid obligations.
  Splitting the same payment history must not lose or create component value.
- Accept partial/full on-time payments through `now <= deadline`; update the
  new-join arrears boundary consistently. Remove an unpaid installment only
  when its scheduled obligation is actually satisfied. Preserve pre-cutoff
  refund protection, fees included, and exits/cancellation cleanup.
- Attribute prepaid principal to its original period. Keep future cash protected
  from earlier funding groups. Adapt completion to remaining obligations rather
  than receipt presence, retaining once-only history and monthly reservations.

Gate: every payment reconciles cash, components, installment balance, refund
backing and member history. Late acceptance waits for Phase 08 catch-up;
contribution-principal clearance alone must never bypass future charge checks.

## Phase 08 — missed deadlines, suspension and cure

Depends on: Phase 07 obligation/payment state.

- Persist an enrollment's episode, earliest uncured missed deadline and economic
  due times. Process elapsed boundaries in order before accepting late payment;
  delayed keeper calls cannot erase charges or restart clocks.
- Assess 3% at the first and second missed deadlines only, using then-unpaid
  overdue scheduled installments including fees and excluding prior charges.
  Store assessment identities/counts and fractional atomic carry.
- Suspend on two consecutive unpaid scheduled deadlines despite partial payments.
  Freeze the second-miss arrears base. Accrue simple 1% only after completed
  86,400-second periods from that round's payout, capped at 30 completed days.
- Before conversion, allocate oldest overdue installments first proportionally,
  then penalties/daily fees by economic due time with a stable tie rule. Cure
  requires overdue installments and required accrued charges, stops daily fees,
  and clears only that episode. Preserve other debt, assessment and capacity gates.

Gate: catch-up before payment and separate scheduled processing produce the same
balances for the same economic history. Full cure exactly at day 90 remains
available; conversion remains unavailable until Phase 11 is integrated.

## Phase 09 — complete funding groups and actual coverage

Depends on: Phases 07–08; activated circle membership and stored calendars.

- Register due obligations so all eligible circles sharing a deadline can be
  discovered completely onchain. Define bounded enumeration, fixed membership
  and finalization cursors. A caller-selected list or offchain event query alone
  must not certify that a funding group is complete.
- Report aggregate requirements after the deadline, including payout needs,
  discounts, vacancies and assigned default refunds. Provide the refund-liability
  integration now; Phases 11/13 create and assign real default claims later.
- Reserve genuinely available cash once per obligation/group. Exclude protected
  enrollment refunds, future prepaid principal, other groups' commitments,
  unallocated transfers and noncash receivables. Recompute shortfalls after
  relevant payments, recoveries, top-ups and settlement.
- Persist actual pool advances, unpaid fee receivables, discount subsidies and
  pool-owned vacancy funding separately. Fund each original requirement once;
  later member payment recovers actual coverage rather than funding it again.
  Vacancies create neither member debt nor self-paid service fee income.

Gate: an incomplete snapshot cannot settle; no group can commit another group's
backing. Preserve the original 48-hour target and overdue alerts when funding
arrives late. Full-group funding is required before outgoing settlement.

## Phase 10 — payouts and pool recovery

Depends on: Phase 09 funding/commitment engine and Phase 08 episode state.

- Store slot entitlement, execution history, original payout timestamp, actual
  settlement timestamp and durable retry receipt. Resolve recipients from
  stored lifecycle state, never caller-supplied recipients or amounts.
- Transfer member payouts only at/after their stored dates with finalized,
  fully funded group membership and actual backing. Keep remaining group cash
  reserved through bounded batches; a failed batch must remain retryable.
- Settle a pool-owned vacancy payout as separately recorded internal recovery.
  Do not create a second external payout, fake fee, or borrower. Prepare the
  entitlement model for formal-default redirection in Phase 11.
- Extend global/circle reconciliation for actual payouts, advances and recovery.
  Block underfunded settlement, preserve dates/liabilities and expose retries.

Gate: each slot settles at most once; no recipient receives preferential payment
while its group is underfunded. The integrated release must include the formal
default entitlement guards from Phase 11; this intermediate phase is not a
public Testnet release candidate.

## Phase 11 — formal default, fee waiver and fixed refund claims

Depends on: Phases 08–10, including actual payout execution history.

- Finalize unresolved default strictly after earliest uncured deadline plus
  7,776,000 seconds. Derive the snapshot from the scheduled day-90 balance,
  honoring full cure at the exact boundary, including when processing is late.
- Classify pre/post-payout default from actual execution history. For pre-payout
  default, record replacement coverage and redirect only an unexecuted slot
  entitlement. Do not manufacture a whole-circle borrower loan for that case.
- Forgo unpaid service fees with stored due times strictly after day 90. Keep
  already-due fees/charges separate; waived fees create no debt, member-payment
  credit, pool self-payment, collectible completion balance or funding deficit.
- Fix pre-payout refund credit from actual installment cash including paid fees,
  less only unpaid due fees and unpaid penalties/daily fees once. Extinguish
  offsets once, persist positive refund liabilities and separate excess charges.
  Post-payout default has no such refund: recognize the whole remaining scheduled
  member contribution principal net of discounts, excluding paid fees and any
  duplicate advance amount. Hand balances to Phase 12 without capitalizing charges.

Gate: day-90 amounts do not drift with processing delay. Restoration can affect
only unexecuted entitlements and must not duplicate a settled payout/refund;
additional recovery after settled benefits remains unavailable without policy.

Integrated ordering requirement: contributions, repayments, payouts and funding
group snapshots/finalization must account for all economically elapsed lifecycle
boundaries before changing cash or entitlements. Finalize an unresolved elapsed
day-90 default before a delayed payout can use its old recipient. Group discovery
must include matured default-refund liabilities even when a delayed keeper has
not yet materialized their claims; bounded catch-up cannot certify completeness
until that work is finished.

## Phase 12 — simple-interest loans and repayment

Depends on: Phase 11 debt classification/snapshots and Phase 09 coverage records.

- Persist loan identity, contribution principal, retained fees/charges and
  interest separately. Preserve the original scheduled default timestamp.
  Charge-only debt must not acquire invented contribution principal.
- Apply 4% simple interest in fixed started 30-day periods. Use day-90 principal
  initially and remaining principal at later starts, retain already-started
  charges after midperiod repayment, and carry fractional atomic remainders.
  Never compound or start interest merely because installments ended.
- Apply repayments to contribution principal first, crediting original
  obligations oldest first; then settle all retained due charges and incurred
  interest in oldest-due order across categories, with stable ties.
- Route actual advance recovery back to the pool only once. Preserve cash
  backing original obligations not yet covered. Later pool funding of principal
  already recognized at day 90 adds neither debt nor another interest clock.
  Update completion/join restrictions only when all required balances permit it.

Gate: the $180 payout/$30 paid contribution example leaves $150 principal,
irrespective of the $4.20 paid service fee. Discounted schedules remain discounted;
principal clearance alone neither forgives charges nor grants completion.

## Phase 13 — default-refund groups and settlement

Depends on: Phase 11 fixed claims, Phase 09 groups and Phase 10 transfer guards.

- Assign eligible unassigned matured refunds once to the next available normal
  funding group. Include them equally with payouts in its complete requirement.
- If no subsequent normal group is available, snapshot all currently eligible
  unassigned matured claims into a deterministic standalone refund-only group.
  Finalize membership before settlement; later claims enter a later group.
- Define bounded discovery that proves the applicable claim set and the absence
  of an available normal group. Offchain suggestions cannot authorize omissions,
  selective recipients or bypass of an older blocked group's assignment.
- Report requirement/shortfall immediately, reserve available cash, then settle
  once the entire group is funded. Standalone groups add no new circle, payout
  date or 48-hour delay. Preserve fixed amounts, existing assignments and
  enrollment refund protection throughout retries and batches.

Gate: no refund is recalculated, assigned twice, paid twice or selectively moved
out of a blocked group. Reconcile all paths with payout restoration and loans.

## Phase 14 — operations and Testnet preparation

Depends on: integrated contract APIs from Phases 07–13; scaffolding can start earlier.

- Build a durable scheduler for cutoff finalization, deadlines, payouts, charge
  processing and day-90/loan work. Persist cursors, request identities and retries;
  handle downtime/catch-up without changing financial dates. Initially use the
  confirmed administrator/operator execution route with signing outside the
  AI/editor process. Do not assume a new keeper role or permissionless callers.
- Index events and reconcile them with contract views. Show group membership,
  shortfall, available/committed cash, arrears, refunds, loans and settlement
  status. Deliver alerts; top-ups still require actual authorized funding.
- Inventory persistent records and maintain/restore TTL, including code/instance,
  archived retry receipts and outstanding liabilities. Add bounded lifecycle
  maintenance where new records need it.
- Provide a minimal CLI/script member/operator workflow: assessments, joins with
  binding consent, payment previews, authorization/trustline prerequisites,
  refunds, repayments and manual lifecycle retries. A polished frontend is not
  required for the first contract Testnet rehearsal.
- Prepare verified Testnet configuration, a fresh-deployment manifest, artifact
  hash and role checks, test XLM/USDC funding instructions, nine-circle seed
  requests and next-available-cohort successor creation. Existing `create_circle`
  supports duplicate terms/cohorts; a new successor contract is not required.

Gate: another operator can reproduce the workflow without source-embedded keys
or undocumented local files. Reconcile stale configuration prose and the plan's
older separate treasury/relayer identity wording with the later confirmed three
role accounts; do not infer treasury or relayer contract powers.

## Phase 15 — local verification and release candidate

Depends on: all contract paths and operational harnesses above.

This is a future explicit verification task. No RoSCA test module or SDK
`testutils` development dependency currently exists; the Hello World starter's
test does not validate the protocol. Add meaningful tests alongside each future
implementation phase when requested, then use this phase for integrated evidence
and unresolved resource checks rather than postponing all feedback until here.

- Verify native deterministic-time lifecycles for 6/10/12 months, both cohorts,
  February/leap years, exact boundaries and delayed processing. Exercise partial
  allocation, two-penalty cap, daily cap, cure, day-90 snapshots/waivers, loans,
  normal/standalone groups and protected refunds/future prepayments.
- Verify actual authorization trees and unauthorized failures, exact retries,
  conflicting identities, transfer rollback, archival/recovery and conservation.
  Include split-payment/call invariance and debt/advance double-recovery cases.
- Build using the reviewed pins and `stellar contract build` through the wrapper.
  Exercise the same hashed release WASM and token interactions in a compatible controlled
  fixture; inspect contract spec, size, resource usage and transaction footprints.
  Measure 12-member/12-period activation, large overlapping-member histories and
  multi-circle funding groups. Fix bounded processing without inventing product caps.
- Make clean-checkout build/verification repeatable, record the exact commit,
  dependencies, WASM hash, commands and observed results, and close material
  authorization/accounting/resource failures before live release.

The constructor accepts only the compiled public Testnet network/USDC identity.
A generic local Quickstart network/token will be rejected. Prepare compatible
native/snapshot/WASM fixtures without weakening the production binding. If a
separate local harness is needed, label its evidence and keep its configuration
out of the public Testnet release artifact. Do not add a production clock override
or an authorization bypass to accelerate tests.

Gate: recorded local/native and WASM evidence supports the integrated lifecycle;
successful compilation alone does not. Simulation should also check current
network resources/authorization before live submission, without being reported
as transaction success ([official simulation guidance](https://github.com/stellar/stellar-docs/blob/main/docs/build/guides/transactions/simulateTransaction-Deep-Dive.mdx)).

## Phase 16 — authorized public Testnet testing

Depends on: reviewed Phase 15 release candidate and authorization for the specific
deployment and transactions. Prepare reviewable artifacts before that approval.

- Reverify current protocol/tool compatibility, official Circle Testnet USDC
  issuer, derived SAC, RPC and passphrase immediately before deployment. Keep
  Mainnet separate. Select three distinct role accounts plus test members and
  a deployer as needed; acquire test XLM and USDC without publishing keys.
- Deploy the reviewed fresh WASM, record its hash/contract ID and constructor
  arguments, and verify asset/roles through reads. Seed all nine amount/duration
  circles using valid cohort dates and explicit request identities.
- Exercise real member authorization, assessments, joining/binding consent,
  partial contributions, reserve deposits, enrollment exits/cancellation refunds,
  activation and duplicate retries when their calendar boundaries permit.
- At actual deadlines/payout dates, exercise aggregate shortfall alerts, top-up,
  blocked underfunded settlement, late retry, member payout and pool recovery.
  Run longer default/loan/refund scenarios as real dates permit. Reconcile
  events, token movement and contract liabilities after each scenario.
- Publish a scenario matrix with expected/observed results, network, artifact
  hash, transaction IDs, original dates, actual settlement times and outstanding
  issues. Distinguish smoke testing, longer soak observations and local-only cases.

Gate: deployment/smoke success and long-term lifecycle coverage are separate
claims. Public Testnet follows ledger time: a short session cannot establish
6/10/12-month completion, day-90 conversion or arbitrary February boundaries.
Prove those histories with controlled-time fixtures and retain live soak work
as pending until actually observed. Testnet resets also prevent relying on
long-term persistence ([official network guidance](https://github.com/stellar/stellar-docs/blob/main/docs/networks/README.mdx),
[reset guidance](https://github.com/stellar/stellar-docs/blob/main/docs/build/guides/basics/automate-reset-data.mdx)).

## Scope boundaries and evidence discipline

The confirmed lifecycle has no remaining financial-policy blocker in decisions
0020–0024. Deterministic ordering, indexes, snapshots, batch limits, reconciliation
and retry identities are implementation work. Implement them without changing
fees, discounts, dates, capacity or member/pool liabilities.

Surplus withdrawals, fee sponsorship/USDC network-fee collection, new outgoing
pause powers, keeper rewards, extra caller permissions, upgrades and recovery
after settled benefits can remain unavailable for the initial Testnet scope.
Enabling any of them requires its own policy. No new borrower debt, preferential
settlement or administrator economic override is implied by this roadmap.

The older plan/configuration prose contains historical Phase 05 boundaries and
broader optional-feature lists. This analysis uses the later explicit confirmed
rules and records the drift rather than silently changing financial behavior.
The public Testnet gate is contract/operations testing; a full consumer frontend
or Mainnet release is separate work.

Each implementation phase should update [status](status.md), add its concrete
decision/evidence records and identify affected ledger invariants. Tests/builds
need their actual results recorded; public transactions additionally need their
network and transaction identities. This analysis performed source/document and
Git inventory inspection only, plus current official documentation retrieval.
