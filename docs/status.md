# Implementation status

Updated: 2026-11-10 (Africa/Nairobi)

## Current position

Phases 07–14 are committed individually. Phase 15 fits Testnet's observed
code-size limit using the compact policy core, immutable core-bound reserve and
separate core-bound loan manager. Native and exact-WASM cases exercise payments,
arrears, groups, payouts, defaults, loans and refunds. The user approved an
isolated $18 six-month Testnet rehearsal so all five members' on-time schedules
fit their 20-USDC grants. Its default-off feature is built separately; ordinary
release artifacts and payout rules are preserved. All five members and the
operator received 20 native Circle Testnet USDC each, confirmed on official
Horizon. Eight accounts also have Friendbot XLM and the six required USDC
trustlines are authorized.

After explicit public-exposure approval, standard and rehearsal upload
simulations succeeded against protocol-30 Testnet. All six rehearsal deployment
transactions are confirmed; public code hashes and initial asset, roles,
reserve/loan bindings and zero custody matched expectations. The November 8
immediate live run completed at 07:20:31 UTC: 59 signed transactions confirmed,
all 92 operational checks passed, five members paid all thirty installments,
all five payment retries avoided duplicate transfers, and the 0.1-USDC allowed
exit/refund/retry case passed. Final saved reserve custody is 111.98 USDC,
comprising 20 pool cash and 91.98 protected member-refund cash, with no backing
shortfall. November 10 read-only reconciliation confirms that unchanged custody
plus 8.02 remaining in member wallets accounts for all 120 USDC granted; core,
loan manager and operator hold zero USDC. No new transaction was broadcast for
finalization. Activation remains due November 15 and first payout
November 30. No scheduler is installed and the public calendar cannot be
accelerated. Phase 16 remains incomplete; live archival/restoration, future
lifecycle and formal-default entitlement restoration retain their gaps.
Exact-day-90 full cure is supported. Older phase boundaries below are historical.
Mainnet, direct reserve withdrawals, upgrades and additional role powers remain
disabled. See [the current rehearsal evidence](evidence/0038-isolated-testnet-rehearsal.md).

The requested local standard-amount lifecycle audit is complete. All three exact
standard release WASMs passed 18 isolated scenarios: 180/240/300-USDC payouts,
6/10/12 months and both cohorts, covering 1,680 installments, 168 payouts and
168 payout retries. Full addresses, exact amounts, events, mocked authorization
and balance/custody snapshots are logged in 4,608 activities. The portable
verifier reconciled the complete bundle; the separate native suite passed
47 tests. These tests use mock USDC and timestamp jumps in fresh SDK states;
the public rehearsal still follows its real dates. See
[local audit evidence](evidence/0039-local-lifecycle-audit.md) and its
[durable scenario/member summary](evidence/0039-local-lifecycle-audit-summary.json).

The follow-up vacancy/default audit extension is complete. Its native report
verified all six rounds with slot 1 vacant, a slot-5 pre-payout default/refund and
a slot-2 post-payout default followed by full loan repayment. The complete native
regression rerun passed 47 tests with zero failures. The full 21-case standard
release-WASM run and its portable verifier passed: 1,773 installments, 186 round
settlements (184 external member payouts and two internal pool recoveries),
186 payout retries and 5,167 activities. The pre-payout default's 9.114-USDC
refund settled once; the post-payout member repaid 120-USDC principal and
36.57-USDC charges after all rounds, then completed. All terminal payout/refund/
advance/fee-receivable balances and the managed loan cleared. See
[follow-up evidence](evidence/0040-vacancy-default-lifecycle-audits.md).

## Protocol whitepaper — 2026-11-10

Added [Onchain RoSCA/VSLAs](ONCHAIN_ROSCA_VSLAS_WHITEPAPER.md), with
[PDF](ONCHAIN_ROSCA_VSLAS_WHITEPAPER.pdf) and
[HTML](ONCHAIN_ROSCA_VSLAS_WHITEPAPER.html) reading editions. The paper uses
an academic two-column presentation informed by the Uniswap v4 paper and cites
primary savings-group research, CARE/VSL Associates methodology, official
Stellar/Circle documentation, and repository decisions/evidence.

It consolidates the confirmed economics, calendar/capacity rules, three-contract
architecture, funding groups, arrears, defaults, refunds, loans, roles and risks.
It distinguishes the rotating product from conventional VSLA share-out and
social-fund features, and separates local execution evidence from the isolated
public-Testnet rehearsal and its future real-date milestones. The protocol plan
remains the governing specification; no product rule or contract changed.

The 11-page reading edition was rendered locally and inspected for text
preservation and layout. No contract tests, builds, simulations or network
transactions were performed for this documentation task. Regeneration is
documented in [the presentation notes](whitepaper/README.md).

Records: [decision 0044](decisions/0044-protocol-whitepaper.md),
[evidence 0042](evidence/0042-protocol-whitepaper.md).

## Unused-code cleanup — 2026-11-10

Reviewed the three contracts, Rust test helpers and operational/local scripts
using static references. Removed six unused full-installment ledger helpers,
their private validator and unused import, plus unused refund funding/cancellation
helpers and the orphaned ledger refund-release method. No safe unused-code
removals were found in the reserve, loan manager or scripts.

Contract entry points, compact ABI/client methods, serialized state and financial
rules are unchanged. At the user's request, the Rust workspace suite passed
47 tests with zero failures and one intentionally ignored release-WASM matrix;
three focused rehearsal-feature tests and all 32 operations-script tests also
passed. No release WASM was rebuilt and no network transaction was performed;
earlier artifact evidence remains tied to the previously built release.

Records: [decision 0043](decisions/0043-unused-code-cleanup.md),
[evidence 0041](evidence/0041-unused-code-cleanup.md).

## Local standard-amount lifecycle audit — complete

- Extended the existing full-lifecycle matrix to all nine launch configurations,
  with both cohorts, inclusive deadline payments and payout retries.
- Executed pinned standard core/reserve/loan-manager WASMs without rebuilding
  artifacts or enabling the separate 18-USDC rehearsal feature. Production
  financial implementations and rules are unchanged.
- Recorded complete identities, mock funding/history seeds, assessments, joins,
  reserve top-ups, clock boundaries, installments, funding processing,
  payouts/retries and terminal member states in portable Markdown/CSV/JSONL.
- Independently reconciled supply, movements, fee/reward schedules, original
  dates, completion and zero terminal payout/refund/advance balances. Deliberate
  one-atomic-unit receipt alteration was rejected in a probe.
- Native regression: 47 passed, zero failed, one ignored. The ignored WASM matrix
  separately passed all 18 scenarios in 398.73 seconds. Report ordering was
  corrected and the original completed raw run finalized without repeating
  contract execution; the original reporter is preserved in the verified bundle.
- No public transaction, key use, faucet claim or network fork occurred. Mocks,
  seeded slot-1 history and fixed ledger sequence are disclosed; TTL aging,
  archival recovery and real signatures remain outside this audit's coverage.

Records: [decision 0041](decisions/0041-local-lifecycle-audit-logs.md),
[evidence 0039](evidence/0039-local-lifecycle-audit.md).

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

## Phase 03 — calendar and immutable circle records implemented

- Confirmed named dates at 00:00 UTC (03:00 Nairobi), with joining strictly
  before cutoff. The 1st cohort uses the 30th even in 31-day months; nominal
  February pays March 1. Deadlines are exactly 48 hours earlier: February 27
  ordinarily and February 28 in leap years. Later rounds advance nominal months.
- Confirmed the user's revised opening rule: one calendar month before each
  cohort, preserving its day. November 1 opens October 1; November 15 opens
  October 15. With existing cutoffs those November windows are 45 and 47 days;
  the user confirmed a common calendar rule rather than equal day counts.
- Added the pure `calendar` preview and explicit per-round timestamps. Every
  derived date must fit the implementation's Gregorian range 1970–9999.
- Added a [2027 planning calendar](calendar/2027.md) for all 24 possible cohorts,
  with CSV exports covering first-round milestones and all 72 duration schedules
  (672 rounds). This illustrates the rules without invoking or testing contracts.
- Added constructor-fixed operator authorization and immutable persistent circle
  creation/read APIs. Each record snapshots all slot terms and round dates.
  An identical ID/request retry returns the original record even after cutoff;
  conflicting reuse fails. Different IDs may share terms and cohort.
- New creation is allowed before cutoff, including after scheduled opening.
  Records retain actual creation time and cannot be edited or deleted. Typed
  events support discovery; bounded permissionless TTL maintenance preserves
  one existing record and the instance/code, without changing economics.
- Added stored-circle slot terms and dated installment views. Circle records
  have no enrolled members, asset-backed balances, or payout state. The nine
  launch circles have not been seeded.
- Built both workspace WASM contracts successfully with `bash scripts/build.sh`
  after the opening-rule correction. Formatting and Git whitespace checks passed.
  Source review found no actionable issues; no runtime correctness is claimed.
  No tests were added or run, and no transaction was broadcast.

Records: [calendar decision](decisions/0005-phase-03-calendar.md),
[circle record decision](decisions/0006-phase-03-circle-records.md),
[files and actual validation evidence](evidence/0003-phase-03-calendar-circles.md).
The [2027 calendar evidence](evidence/0004-calendar-2027.md) records the later
documentation-only example and its scope separately.

## Phase 04 — Testnet USDC binding and reserve custody implemented

- Selected a bounded next step from the previous scope: verified asset
  configuration and authorized reserve deposits. Attestation, enrollment,
  and wider governance decisions remain open; this does not activate members.
- Changed the fresh-deployment constructor to `__constructor(operator, usdc)`.
  The compiled public Testnet allowlist fixes Circle's reviewed issuer and the
  network passphrase. Initialization checks the actual network, deterministic
  SAC identity, and seven-decimal precision. Mainnet/other networks are rejected.
  No token, network inventory, or deployed contract was created or configured.
- Added stored accounting through the existing checked kernel and operator-funded
  `top_up` with actual USDC transfer, exact received-balance checks, and persistent
  receipts. Identical authenticated retries return the original receipt without
  repeating transfers/events; conflicting request-ID reuse fails.
- Deposits credit only controlled cash and pool cash. There is no outgoing
  transfer or withdrawal path. Custody views expose actual backing, unallocated
  tokens, and a backing shortfall separately. Excess tokens are not automatically
  reserve or revenue; new top-ups fail if existing recorded cash lacks backing.
  Ordinary credited top-ups cannot repair an earlier backing deficit.
- Added typed configuration/deposit events and bounded receipt TTL maintenance.
  Missing accounting cannot silently reset; archived receipts require restoration.
  The constructor change requires fresh deployment; migration is not implemented.
- Built both workspace WASM contracts successfully with `bash scripts/build.sh`.
  Formatting and Git whitespace checks passed. Read-only source inspection
  found no actionable issue; runtime correctness is not established. No tests
  were added or run, and no transaction was broadcast.

Records: [reserve custody decision](decisions/0007-phase-04-reserve-custody.md),
[files and actual validation evidence](evidence/0005-phase-04-reserve-custody.md).

## Roles, attestations, and enrollment — policy decisions in progress

On 2026-11-04 the user accepted the three recommended choices:

- Administrator authority appoints/removes operational role holders; changes
  are auditable and administrator handover needs incoming acceptance. The initial
  separate administrator/operator account direction was subsequently revised
  by decision 0015 below.
- Assessors submit authorized onchain transactions containing minimal claims;
  the first release does not use portable certificates submitted by members.
- Members may join several circles when their combined scheduled contribution
  obligations fit assessed capacity; independent per-circle checks are insufficient.

Recorded in [decision 0008](decisions/0008-roles-attestations-capacity.md) and the
protocol plan, with [policy-record evidence](evidence/0006-roles-attestations-policy.md).

The user then confirmed:

- Guardian authority to both pause and resume new enrollment; administrator
  approval is not required to resume. Contributions, repayments, and reserve
  top-ups remain available under this enrollment pause. Outgoing-payment
  emergency controls remain a separate decision.
- Assessment review every 90 days, permitting new joins for at most 90 days
  from issuance. Expiry blocks new joins, preserves existing commitments, and
  requires a new authorized assessment to renew eligibility.
- Combined contribution capacity grouped by scheduled nominal calendar month.
  Nominal February remains February even when its payout occurs March 1;
  capacity does not use a rolling 30-day window.

Recorded in [decision 0009](decisions/0009-guardian-review-capacity-months.md)
and [follow-up policy evidence](evidence/0007-guardian-review-capacity-policy.md).
The user also selected [decision 0010](decisions/0010-assessor-removal-derived-payouts.md):

- Removing an assessor stops further issuance but preserves existing assessments
  for new joins until expiry unless individually revoked, subject to other claim
  checks. Joins must retain authorization-at-issuance provenance rather than
  require the issuer to remain in the assessor role.
- Attestations specify sustainable monthly contribution capacity. Derive payout
  eligibility from capacity remaining after existing commitments, circle duration,
  and scheduled slot fees/discounts; do not introduce separate per-duration caps.
- The user subsequently chose A for early-payment capacity treatment, recorded
  separately in [decision 0011](decisions/0011-scheduled-capacity-reservations.md).
  Reserve the full schedule on joining. Paid installments still consume capacity
  in their original scheduled months, including future months paid in advance.
  Payment/completion does not replenish the month's assessed capacity, and every
  affected month must fit when evaluating another join.

See [the latest policy evidence](evidence/0008-assessor-removal-derived-payouts.md).
The user then confirmed the directions in
[decision 0012](decisions/0012-enrollment-exits-pool-vacancies-refunds.md):

- Members may leave through 48 hours before cutoff, inclusive, as subsequently
  confirmed in [decision 0014](decisions/0014-enrollment-timing-boundaries.md).
- Up to two vacancies may be funded by the contingency pool, with their payouts
  returned to the pool under the pool-replacement model. No fictional borrower
  debt or collected fee income may be created for an empty slot. Remaining
  members' amounts, dates, and installments stay unchanged.
- The user subsequently confirmed that three or more empty slots **at cutoff
  require cancellation**, with no operator override; see
  [decision 0013](decisions/0013-mandatory-underfilled-cancellation.md). An enrolled
  member or operator finalizes cancellation, releases capacity reservations,
  and preserves history. Delayed processing cannot allow activation, additional
  contributions, vacancy funding, or payouts for the failed circle; protected
  refunds remain payable. Later member defaults remain a separate lifecycle.
- Contributions may start at the cohort timestamp inclusive while enrollment
  proceeds, as subsequently confirmed in decision 0014. Joins remain strictly
  before cutoff; joins strictly after the exit deadline are binding, with that
  condition disclosed. At the exit deadline itself, leaving remains allowed.
- Allowed enrollment exits and circle cancellation refund actual member-paid
  USDC collected before cutoff, including collected installment fees, excluding
  pool-funded amounts. Those refund liabilities must remain separately backed;
  refundable fees are not available reserve cash. Default refund rules remain
  separate.

See [enrollment policy evidence](evidence/0010-enrollment-exits-pool-refunds.md).
The mandatory-cancellation clarification is recorded in
[its policy evidence](evidence/0011-mandatory-underfilled-cancellation.md).
The confirmed start/exit/join boundaries are recorded in
[timing policy evidence](evidence/0012-enrollment-timing-boundaries.md).

The user approved the initial three-account arrangement in
[decision 0015](decisions/0015-three-account-role-arrangement.md):

- One account holds administrator and operator roles.
- A second, distinct account holds the assessor role.
- A third account, distinct from both others, holds the guardian role.
- Four logical roles retain their scoped permissions. Administrator handover
  still needs incoming acceptance; no withdrawal or upgrade powers were added.

This supersedes the earlier separate administrator/operator identity choice.
Individual assessment revocation authority and replacement rules were subsequently
confirmed in [decision 0016](decisions/0016-assessment-revocation-replacement.md).
See [role-arrangement evidence](evidence/0013-three-account-role-arrangement.md).

The policy-record steps above were documentation-only. The implementation
continuation below now adds initial roles and assessments; enrollment and member
financial operations remain unimplemented. Vacancy reserve/activation controls,
arrears, lower reassessed capacity, and role rotation/handover still need follow-up
decisions before affected behavior is coded. See
[capacity-policy evidence](evidence/0009-scheduled-capacity-policy.md).

## Phase 04 continuation — initial roles and assessments implemented

- The user confirmed revocation by the administrator or the still-authorized
  issuer of that assessment, plus one current assessment per member with no
  fallback after a replacement expires or is revoked.
- Added constructor-fixed initial role configuration: the operator also holds
  administrator authority, with distinct assessor and guardian accounts. The
  fresh-deployment constructor is now
  `__constructor(operator, assessor, guardian, usdc)`. No role rotation, removal,
  administrator handover, live role assignment, or migration was performed.
- Added guardian-authorized enrollment pause/resume with idempotent events and
  a future join guard. No join API exists yet. Existing circle creation, reserve
  top-ups, and assessment updates remain available while the flag is paused.
- Added assessor-authorized minimal assessments, 90-day maximum validity from
  issuance, exact retries, sequential per-member versions, and permanent
  replacement. A submission retry returns recorded revocation/expiry state
  rather than reviving a claim. Native authorization binds the invocation args.
- Added exact-version individual revocation, preserving the original revoker
  and timestamp on retries. Eligibility views check the current record, without
  requiring its issuer to retain the assessor role. Actual removal/rotation
  APIs remain pending; the initial configuration is fixed.
- Persistent current records retain replay/version identity through archival;
  event hashes preserve audit references, and permissionless TTL maintenance
  touches one record plus the instance/code. No raw financial documents or
  detailed assessment reasons are accepted.
- Claim validity does not establish circle affordability, monthly reservations,
  completion history, or enrollment. Existing schedules, circle records, cash
  accounting, and reserve-transfer logic are unchanged by this continuation.
- Built both workspace WASM contracts with `bash scripts/build.sh`; formatting
  and whitespace results are listed in the evidence record. Read-only source
  inspection found no actionable issue. No tests were added or run; no runtime
  correctness, security audit, or live deployment is claimed.

Records: [claim lifecycle and implementation decision](decisions/0016-assessment-revocation-replacement.md),
[files, source references, and actual validation](evidence/0014-initial-roles-assessments.md).

## Attestation host-compilation fix

- Replaced `Option<AssessmentRevocation>` with explicit `RevocationStatus`
  variants to fix SDK 28's generated host-side XDR conversion error at
  `#[contracttype]`. Assessment authorization, eligibility, and retry rules
  retain their existing behavior; dependency pins are unchanged.
- The record's public/storage encoding changes. Fresh deployment is required;
  no migration from the earlier encoding is provided.
- Native workspace compilation, the RoSCA WASM build, formatting, and whitespace
  checks passed. No tests were added or run. Details are recorded below.

Records: [encoding decision](decisions/0017-assessment-revocation-encoding.md),
[diagnosis and validation](evidence/0015-attestation-contracttype-fix.md).

## Phase 05 preparation — before policy confirmation

- Started the requested role rotation/handover, stored enrollment, and
  member-specific token/accounting scope by reading the current plan/contracts.
- Added arithmetic-only installment escrow, escrow release, and reserved-refund
  transitions. Refundable actual member payments, including fees, remain fully
  protected; pool-funded discounts create no member refund credit. No new
  contract entry point or storage/public record encoding was introduced.
- Role rotation/handover lifecycle, lower reassessed capacity and arrears, and
  the bounded on-time payment scope were presented as user choices and remained
  pending at this preparation step. Member enrollment,
  payment transfers, exits/cancellation, and refund settlement are not enabled
  by this preparation.
- Native workspace compilation, the RoSCA WASM build, formatting, and whitespace
  checks passed. No tests were added or run; no transaction was broadcast.
  See evidence for the exact checks.

Records: [escrow implementation boundary](decisions/0018-phase-05-enrollment-escrow.md),
[files and actual validation](evidence/0016-phase-05-enrollment-escrow.md).

## Phase 05 — confirmed bounded implementation complete

The user subsequently accepted all three proposed choices: combined-role
handover with incoming acceptance and cancellable/replaceable proposals without
expiry; new-join blocking for arrears or any remaining month above reassessed
capacity; and full on-time installments with protected enrollment refunds while
outgoing settlement/default processing remains deferred.

- Added immediate administrator-authorized assessor/guardian replacement,
  expected-current guards, persistent handover proposal identities/history,
  cancellation/replacement, and incoming acceptance. All role changes preserve
  three distinct accounts. Circle creation, reserve deposits, and assessment
  revocation read the current authority; the former operator retains no power.
  Guardian replacement preserves the enrollment pause flag. Old authorized
  assessments remain usable under the confirmed provenance/expiry rules.
- Added member-authorized persistent joins with immutable request IDs, current
  claim snapshots, exact opening/cutoff checks, active member/slot uniqueness,
  pause/suspension checks, slot-1 history, and explicit binding-join consent.
- Added aggregate per-member nominal-month reservations and unpaid-deadline
  counts. Joins check every remaining scheduled month against current capacity,
  then add the complete new schedule. Payment/completion does not release any
  reservation. Elapsed nominal months may be pruned; unpaid obligations remain.
- Added full installment transfers identified by enrollment and period. Amounts
  come from stored slot terms, collection starts at the cohort timestamp, and
  any unpaid deadline reached within that enrollment blocks new payments pending
  later-phase processing. Exact authenticated retries return the original
  receipt. Another circle's arrears, assessment expiry/revocation, or guardian
  pause do not block otherwise on-time payments toward existing commitments.
- Pre-cutoff receipts, including fees, stay entirely refund-reserved. Eligible
  post-cutoff installments use normal base/fee/reward postings, with actual token
  backing and exact receipt checks. Per-circle cash, member-paid amounts, and
  refund liabilities remain separate. No escrow release or outgoing API exists.
- Added inclusive timely exits and mandatory underfilled cancellation by an
  enrolled member or current operator. Reservations/unpaid counts are released,
  histories retained, and actual pre-cutoff member-paid refund liabilities
  recorded without transfers. Derived cutoff checks reject contributions to a
  failed circle even before cancellation finalization; pool slots cannot mask
  actual vacancies.
- Fully paid, eligible-count participation is counted once at or after cutoff,
  including complete prepayments finalized later. Slot 1 requires two such
  records; no administrator grants/imports completion history. Capacity remains
  reserved through the original scheduled nominal months.
- Added events and permissionless maintenance for stored enrollment/member/circle
  records and handovers. No arbitrary amounts, token addresses, external snapshots,
  or caller-provided completion counts enter member payment paths.
- Native workspace compilation, the RoSCA WASM build, formatting, and whitespace
  checks passed. Read-only source inspection found no actionable defect. No tests
  were added or run, and no transaction was broadcast; runtime correctness or
  release readiness is not established.

Records: [confirmed policy and implementation](decisions/0019-phase-05-roles-enrollment.md),
[files and actual validation](evidence/0017-phase-05-roles-enrollment.md).
The earlier escrow preparation and evidence remain historical records.

## Phase 06 — activation and enrollment refunds implemented; verification pending

Implemented the next bounded lifecycle step under the already-confirmed rules:

- Added current-operator `activate_circle` at/after cutoff, with immutable
  actual-member snapshots and at most two pool-owned vacancy schedules. Three
  actual vacancies still require cancellation. Original terms/dates, assessments,
  completion records, and nominal-month reservations remain unchanged.
- Activation atomically releases only active members' actual pre-cutoff escrow.
  Member-funded principal enters payout cash and collected fees enter pool cash.
  Exited enrollments' remaining refund liabilities stay protected. No reserve
  buffer or future vacant-slot prefunding is required; full existing token
  backing is still required.
- Scheduled discounts remain explicit unfunded requirements by period. Both
  escrow release and new post-cutoff full payments post `base - reward` member
  principal rather than requiring pool liquidity immediately. No unfunded
  discount is reported as cash, a funded reward, or member debt. Post-cutoff
  otherwise-on-time payments remain available before explicit activation.
- Pool-owned vacancy snapshots carry every original period's full base funding
  and original slot payout. They create no member fee, debt, refund, or actual
  funded/recovered cash. Vacancy cash funding/recovery remains later work.
- Added member-authorized whole enrollment-exit/cancellation refund claims to
  the stored member only, including collected fees. Persistent receipts and
  cumulative refund counters prevent repeated settlement, including zero-value
  claims and claims after slot reuse. Claims remain available during enrollment
  pause or assessment expiry. Actual transfers verify full backing and exact
  sender/recipient token changes, consuming only protected refund cash.
- Added activation/refund read and bounded maintenance APIs and typed events.
  Circle reconciliation includes cumulative refunds paid without reducing
  historical member payments. Dependencies, asset/network settings, constructor,
  and launch circles are unchanged. Storage encodings changed; fresh deployment
  is required and no migration/live upgrade is provided.
- Source inspection, Rust formatting, and Git whitespace checks are recorded in
  the evidence. No tests were added or run, no compilation/build or simulation
  was performed, and no transaction was signed or broadcast. Runtime correctness,
  resource limits, and release readiness remain unverified.

Records: [implementation decision](decisions/0025-phase-06-activation-enrollment-refunds.md),
[changed files, sources, and actual checks](evidence/0023-phase-06-activation-enrollment-refunds.md).

## Lifecycle policy — confirmed; wider implementation pending

On 2026-11-05 the user accepted the review's recommendations in
[decision 0020](decisions/0020-deadline-funding-default-policy.md), then supplied
the further choices in [decision 0021](decisions/0021-payment-allocation-charge-boundaries.md),
[decision 0022](decisions/0022-foregone-service-fees-after-default.md),
[decision 0023](decisions/0023-charge-loan-repayment-allocation.md), and
[decision 0024](decisions/0024-standalone-refund-only-funding-groups.md).
The latest summary below includes the two-penalty cap and equal group-funding
rule that supersede specific earlier directions. The user's subsequent $150
principal clarification resolves post-payout contribution/fee separation and
recognizes the remaining post-payout contribution principal at day 90. Prior
numbered decisions remain historical records.

- Finalize eligible enrollment after cutoff without a reserve buffer or
  full-lifetime vacancy prefunding. Assess aggregate cash shortfalls after
  contribution deadlines, update them after payments/top-ups, and retain the
  fixed 48-hour funding target. All payouts and queued default refunds assigned
  to that group rank equally and wait for full group funding. If funding is late,
  retain liabilities/alerts and allow administrator retry once funded; protected
  enrollment refund cash remains unavailable for coverage.
- Accept partial/full payments through the deadline inclusive in the next
  lifecycle, with lateness strictly afterward. Assess 3% at the first and second
  missed deadlines only, at most twice per uncured episode, on all unpaid overdue
  scheduled installment balances excluding prior charges. No third assessment
  or continued 3% on converted old debt is permitted. Apply payments oldest
  overdue installments first; allocate contribution/service-fee cash proportionally
  and recover pool advances without funding an installment twice.
- Suspend after two consecutive deadlines with unpaid balances even when partial
  payments were made. Preserve the frozen second-miss daily-fee base, start after
  its payout, and charge only completed 24-hour periods, capped at 30 days. The
  second monthly miss is about day 30 after the first, not day 60.
- Anchor day 90 to the earliest uncured missed scheduled deadline. Full clearance
  of overdue installments and required accrued charges cures that episode;
  partial payment/processing delay does not restart it. Full payment exactly at
  day 90 cures before conversion. This replaces spreading cure charges across
  future installments and preserves all other join checks.
- Restore only an unexecuted original payout entitlement; do not duplicate a
  pool payout or settled refund. Retain actual-payment-only pre-payout default
  refunds fixed at day 90 less unpaid service fees already due and unpaid
  penalties/daily fees once. Paid embedded service fees remain in member-cash
  credit without a second deduction. Record excess charges as debt and carry
  unfunded refunds into the next group's full-funding requirement.
- Use 4% simple loan interest in fixed started 30-day periods. Measure initial
  principal at day 90 and later principal at period starts, retaining the current
  period's charge after midperiod principal repayment. Extend cumulative rounding
  down/fractional-atomic carry to penalties and daily fees too. No compounding
  or early interest merely because scheduled installments have ended is allowed.
- At formal day-90 default, forgo unpaid service fees with stored due timestamps
  strictly after that cutoff, for both pre-payout and post-payout defaults.
  Fees already due remain owed; earlier coverage/suspension does not waive them.
  Use the scheduled cutoff even if processing is late, and preserve exact-day-90
  full-cure priority. Foregone fees create no debt, interest, fictional pool fee
  income, or payout-funding deficit. Contribution principal, contractual discounts,
  agreed loan interest, and capacity reservations are unchanged; waived fees are
  removed from collectible/completion obligations without member-payment credit.
- Before conversion, repay oldest overdue installments first with proportional
  contribution/service-fee allocation, then penalties/daily fees oldest due.
  After conversion, repay remaining contribution principal first, then retained
  due service fees, penalties, daily fees, and incurred interest oldest due across
  categories. Incurred interest/charges remain owed; only subsequent periods use
  reduced principal. No waived fee, duplicate collection, capitalization, or
  automatic completion/restoration is introduced. Preserve actual advance
  recovery and backing for not-yet-funded original circle obligations separately.
- If no subsequent normal payout group is available, form a standalone
  refund-only group containing all currently eligible unassigned matured default
  refunds in a fixed snapshot. Keep day-90 amounts, report funding needs and
  aggregate shortfall immediately, and wait for whole-group funding before
  keeper/admin settlement. No new circle, payout date, or extra 48-hour waiting
  period is needed. Preserve older group assignments and protected/committed
  cash; later claims enter another group and no claim is assigned or paid twice.
- Use an external scheduled keeper with administrator fallback and identical
  financial checks. Offchain monitoring delivers deficit alerts; a contract
  neither wakes itself nor supplies top-up funds automatically.

Updated the protocol plan and AGENTS.md to distinguish accepted policy from
implemented behavior. Contract source, storage encodings, dependencies, network
configuration, and deployment state are unchanged. Phase 05 still implements
only full payments strictly before its earliest unpaid deadline; partial/late
payments, activation, outgoing transfers, and default/loan processing are not
enabled by this confirmation. No tests or builds were added or run for this
documentation step.

The user clarified that a $180 payout after $30 contribution and $4.20 paid
service fee leaves $150 contribution principal, with unpaid fees/charges separate.
Recognize that whole remaining contribution principal at day 90; later pool
funding of those same installments does not add debt or a second interest clock.
For discounted slots use the remaining scheduled member-funded contribution
obligation, without turning promised pool-funded discounts into borrower debt.
Principal repayments credit the original obligations without releasing scheduled
capacity or duplicating collection. Decision 0022 closes the later scheduled
service-fee issue: future unpaid fees are foregone, so they do not create a new
loan amount or interest clock. No new refund of already-collected fees is added.

Records: [confirmed lifecycle policy](decisions/0020-deadline-funding-default-policy.md),
[follow-up policy](decisions/0021-payment-allocation-charge-boundaries.md),
[foregone-fee policy](decisions/0022-foregone-service-fees-after-default.md),
[repayment-allocation policy](decisions/0023-charge-loan-repayment-allocation.md),
[standalone refund-group policy](decisions/0024-standalone-refund-only-funding-groups.md),
[earlier documentation evidence](evidence/0018-deadline-funding-default-policy.md),
[follow-up documentation evidence](evidence/0019-payment-allocation-charge-boundaries.md),
[foregone-fee documentation evidence](evidence/0020-foregone-service-fees-after-default.md),
[repayment-allocation documentation evidence](evidence/0021-charge-loan-repayment-allocation.md),
[standalone refund-group evidence](evidence/0022-standalone-refund-only-funding-groups.md).

## Next implementation scope

The [remaining implementation roadmap](IMPLEMENTATION_ROADMAP.md) analyzes the
actual Phase 06 source boundary and proposes these delivery milestones through
public Testnet testing:

| Phase | Proposed scope |
| --- | --- |
| 07 | Cumulative obligations, partial payments and inclusive on-time deadlines |
| 08 | Arrears, two-penalty episodes, suspension, daily fees and cure |
| 09 | Complete deadline funding groups, cash commitments and actual pool coverage |
| 10 | Payout execution and pool-owned payout recovery |
| 11 | Formal day-90 default, future unpaid fee waiver and fixed refund claims |
| 12 | Simple-interest loans and principal-first repayments |
| 13 | Normal/standalone default-refund groups and settlement |
| 14 | Keeper, indexing, member/operator tools and Testnet preparation |
| 15 | Requested local/native/WASM verification and release candidate |
| 16 | Specifically authorized public Testnet deployment and smoke/soak testing |

This is planning only: none of Phases 07–16 has been implemented or executed by
this analysis. Phase 06 compilation/runtime verification remains pending. The
payment receipt/completion representation, strict-after arrears boundary, complete
group discovery and original-period cash attribution are important integration
seams. Future prepaid principal and protected enrollment refunds must remain
unavailable to other groups.

Readiness inspection also found that the build wrapper requires the local
`config/toolchain.env`, which is ignored by `*.env` and is not tracked. Record
the nonsecret pins reproducibly before relying on a clean-checkout build. The
RoSCA crate has no test module/testutils dependency; starter tests do not establish
its behavior. Stale Phase 05 configuration prose and older optional identity
wording need reconciliation before release without adding role powers.

Complete 6/10/12-month and day-90 histories need controlled-time verification;
short public Testnet sessions establish only the live paths actually observed.
No tests/builds/simulations or transactions were performed for this analysis.
Surplus withdrawal, fee sponsorship and other unselected powers can remain
unavailable for the initial Testnet scope. No live action is authorized here.

Records: [proposed sequence](decisions/0026-phase-07-testnet-roadmap.md),
[analysis evidence](evidence/0024-phase-07-testnet-roadmap.md).

## Decisions required before affected behavior

The main choices in decisions 0020–0024 are confirmed. The "New obligations after
conversion" item is closed for the current lifecycle: later funding of existing
contribution principal creates no new debt, and future unpaid service fees are
foregone at formal default. "Charge/loan repayment allocation" is also closed:
the accepted order is installment-first before conversion and contribution
principal-first afterward, followed by oldest-due charges. "No-future-group
refunds" is now closed by the standalone refund-only funding route, preserving
equal treatment, fixed claims, and protected backing without requiring a new
circle or another 48-hour waiting period.

No unresolved financial-policy items remain in this previously tracked lifecycle
list. This is policy completion, not contract implementation, runtime validation,
security review, or release readiness. Earlier role, assessment, capacity,
calendar, and enrollment decisions remain in force.

Batching, group snapshots, atomic component reconciliation, retries, storage,
and complete aggregate reports are implementation work. Extra callers, keeper
rewards, new outgoing pause powers, post-settlement recovery, withdrawals/surplus,
and fee sponsorship can remain unavailable; they need policy only if enabled.

## Deployment and evidence limits

No deployment, signature, live transfer, invocation, simulation, or live network-state
inspection was performed. Source implementation of an outgoing enrollment refund
does not mean a transfer was executed. Testnet/Mainnet asset issuers, SAC contracts, RPCs,
passphrases, and role identities remain unset in the draft TOML inventories.
Phase 04 separately compiles a reviewed public Testnet asset allowlist; this
does not populate those inventories or enable Mainnet. No live
circle records or launch circles have been created. Successful compilation does not
establish runtime correctness, security, or release readiness.

Git status is readable in Phases 02–04 and the working tree was clean before
each phase's changes. The Phase 01 Git limitation is historical. No repository initialization,
staging, or commit was performed. The evidence record lists this session's files.

## Phase 07 — cumulative obligations (2026-11-07)

Implemented cumulative original-period principal/fee balances, independent exact
payment retries, partial installments and inclusive contribution deadlines.
Partial enrollment escrow is released on activation; ended enrollment refunds
remain protected. Completion reads obligations and preserves nominal capacity.
Tracked the existing nonsecret build pins without changing dependency versions.

Validation: `cargo check -p rosca --lib --locked` succeeded;
`cargo test -p rosca --locked` passed 7 tests; formatting and whitespace checks
passed. Tests use a token double at the reviewed Testnet identity, not a live SAC.
Phase 08 and later phases remain in progress; no network transaction occurred.

Records: [decision 0027](decisions/0027-phase-07-cumulative-payments.md),
[evidence 0025](evidence/0025-phase-07-cumulative-payments.md).

## Phase 08 — arrears, suspension and cure (2026-11-07)

Stored economic deadline catch-up, two-penalty episodes, consecutive-miss
suspension, frozen daily-fee bases, completed-day accrual/cap and installment-first
late settlement. Cure clears only its enrollment episode, including at exact day
90, and required charges block completion and new joins.

Validation: `cargo test -p rosca --locked` passed 16 tests; formatting and
whitespace checks passed. Public transactions remain unperformed. Day-90
conversion and outgoing group transfers are the next integration work.

Records: [decision 0028](decisions/0028-phase-08-arrears-and-cure.md),
[evidence 0026](evidence/0026-phase-08-arrears-and-cure.md).

## Phase 09 — deadline groups and actual coverage (2026-11-07)

Registered every created circle and original deadline onchain. Cursor-bounded group discovery includes all registered circles and finalizes mandatory cancellation or activation. Original-period member cash is unavailable to earlier groups. Actual coverage, subsidies, vacancy funding and fee receivables persist separately. Pool advances are recovered once by later payments without adding payout backing again. Existing reservations remain encumbered until the full group is funded. Preparatory replacement/offset/deadline-clearance fields preserve independent obligations for later default integration.

Validation: `cargo test -p rosca --locked`: 18 passed, 0 failed; `cargo fmt --all` completed. Group tests cover complete discovery, mandatory cancellation, future prepayment protection and exact advance recovery. Intermediate phase does not enable outgoing payouts.

Records: [decision 0029](decisions/0029-phase-09-groups-coverage.md), [evidence 0027](evidence/0027-phase-09-groups-coverage.md).

## Phase 10 — payouts and pool recovery (2026-11-07)

Payout recipients and amounts derive from immutable activation and slot state. Fully discovered and fully funded groups gate every outgoing payout. Persistent circle/period receipts retain scheduled and actual timestamps and prevent duplicate settlement. Pool-owned vacancies settle as internal payout-to-pool recovery without a token transfer, borrower or fictitious fee. A delayed unresolved day-90 episode fails closed until the following default phase is integrated. This intermediate phase is not a public release candidate.

Validation: `cargo test -p rosca --locked`: 20 passed, 0 failed; formatting and whitespace checks passed. Added underfunded/date guards, member transfer/retry and internal vacancy recovery tests.

Records: [decision 0030](decisions/0030-phase-10-payouts-recovery.md), [evidence 0028](evidence/0028-phase-10-payouts-recovery.md).

## Phase 11 — scheduled formal default (2026-11-07)

Implemented day-90 snapshots, future unpaid fee waiver, pre-payout replacement,
post-payout principal, fixed refund liabilities and once-only offsets. Payouts
catch up before selecting recipients; actual pool replacement creates no borrower
principal. Economic clocks and original dates survive delayed processing.

Validation: 27 native tests passed. A real event-size failure in multi-member
catch-up was fixed with compact summaries while retaining individual stored
charge due times. Formal-default restoration is still unavailable and remains an
integration gate for the release. No live transaction occurred.

Records: [decision 0031](decisions/0031-phase-11-formal-default-snapshots.md),
[evidence 0029](evidence/0029-phase-11-formal-default-snapshots.md).

## Phase 12 — simple-interest loans and repayments (2026-11-07)

Loans retain the original scheduled default time and separate contribution principal, retained service fees, penalties, daily fees and incurred interest. Fixed started 30-day periods charge 4% simple interest on their period-start principal, preserving fractional atomic carry. Repayment credits original principal oldest first, recovers actual advances once and protects cash for original obligations not yet covered. Remaining charges settle in economic due order across categories with stable ties. Principal clearance alone cannot grant completion or new joins while charges remain. Interest entries, catch-up cursors and repayment work are bounded; oversized allocations fail before receiving cash and may be split into exact smaller receipts without changing rounding.

Validation: `cargo test -p rosca --locked`: 32 passed, 0 failed; formatting and whitespace checks passed. Cases include $150-to-$100 principal repayment, retained $6 interest, next-period $4 interest, original-period backing, atomic carry across 25 periods, exact retries, charge order and charge-only debt.

Records: [decision 0032](decisions/0032-phase-12-loans-repayments.md), [evidence 0030](evidence/0030-phase-12-loans-repayments.md).

## Phase 13 — default refund funding groups (2026-11-07)

Normal and standalone refund snapshots catch up the complete onchain circle registry before freezing the matured default registry. Discovery, route selection and assignment use bounded cursors, stable claim identities and fixed day-90 amounts. Existing assignments cannot be moved out of an older blocked group. A standalone snapshot proves no available normal route before committing claims, adds no payout date or 48-hour delay, and settles only after all claims are funded. Normal payouts and refunds share a full-funding gate. The funding_status view reports combined requirements and explicitly marks incomplete refund discovery. A future restoration seam remains internal and inactive; no discretionary cancellation or post-benefit restoration is exposed.

Validation: `cargo test -p rosca --locked`: 37 passed, 0 failed; formatting and whitespace checks passed. Cases cover unmaterialized defaults, deterministic routing, existing blocked assignments, protected original-period cash, partial funding, full standalone snapshots, normal payout equality and exact settlement retries. The official CLI WASM build succeeded, but the initial 191,802-byte artifact exceeded the observed 131,072-byte Testnet code-size limit. A size optimization/release-readiness correction remains Phase 15 work. Public Testnet currently reports protocol 30; pinned CLI 28.1.0 warned that its settings decoding may be incomplete. No dependency upgrade was made.

Records: [decision 0033](decisions/0033-phase-13-default-refund-groups.md), [evidence 0031](evidence/0031-phase-13-default-refund-groups.md).

## Phase 14 — operations and Testnet preparation (2026-11-07)

Added a public-data SQLite scheduler and exact request journal, unsigned ABI-validated command drafts, onchain-cursor lifecycle planning, loan/default/refund work, bounded event ingestion, custody reconciliation, nine-circle seeding, successor calendars and a fresh Testnet manifest/runbook. Signing stays outside the editor and the tool has no broadcast path. Funding transaction success does not retire an underfunded goal. Added bounded maintenance for all new financial records and indexes and made the existing build wrapper executable. No treasury, relayer, outgoing pause, upgrade or additional financial caller authority was introduced.

Validation: 37 native contract tests and 27 standard-library operations tests passed. Formatting and whitespace checks passed. Testnet settings were read without signing; observed code-size limit 131,072 bytes and protocol 30. The current ABI/artifact needs size reduction and reviewed protocol compatibility before a release candidate. Public account selection, signing, deployment and live scenarios remain unperformed.

Records: [decision 0034](decisions/0034-phase-14-operations-preparation.md), [evidence 0032](evidence/0032-phase-14-operations-preparation.md).

## Phase 15 — compact artifacts and integrated local verification (2026-11-07)

The user-authorized fresh deployment uses one policy core and an immutable
core-bound reserve holding separately reconciled controlled cash. Numeric
read/maintenance requests, positional records/events and stable error/schema
sidecars reduce the core to 128,755 bytes; reserve is 13,447 bytes. Both fit the
observed 131,072-byte code limit. Constructor bindings and deployment ordering
are explicit; no migration, role withdrawal or financial-rule change was added.

Validation: 43 native cases passed; 42 regression cases passed with release-WASM
fixtures; the ignored release case passed all six full-duration/cohort histories.
31 operations cases passed. ABI sidecars, formatting and whitespace checks passed.
The substantial 12-member activation used 160 writes and 86,188 write bytes,
within known returned Testnet limits. Exact hashes/resources and test-only
shadow-budget limits are recorded in evidence. Local fixtures use a token double.

Live protocol-30 simulation with actual SAC/signatures, archival recovery and
larger lifetime history resources remain unverified. Formal-default entitlement
restoration remains unavailable. These are explicit remaining gates, not an
assertion that compilation or local cases fully approve a public release.

Records: [decision 0035](decisions/0035-phase-15-compact-release.md),
[evidence 0033](evidence/0033-phase-15-compact-release.md).

## Phase 16 — public Testnet preparation, live work pending (2026-11-07)

Generated three public Testnet identities at the user's request, with the combined
administrator/operator also serving as deployer. Private material remains in the
native CLI identity store outside the repository and was not read into the editor.
The public release inventory pins Phase 15 commit `ce30868`, both artifact hashes,
all five schema hashes, both public salts and independently checked expected IDs.
Unsigned upload/create commands preserve hashes; nine December 1 launch drafts
match the exact exported ABI. No draft command was executed.

The manifest RPC's read-only CLI response confirms Testnet passphrase and protocol
30. The initial Python HTTP 403 was resolved with descriptive request headers;
the actual tool then read matching network metadata. Live event ingestion remains
unverified. Prepared funding targets and a live scenario matrix; no faucet,
trustline, signature, upload, deployment, live smoke case or financial transfer
has been performed. Signing remains external and the concrete transaction gate
in AGENTS.md still applies. Phase 16 is **not complete**. Real dates, archival
recovery, current-protocol preflight and actual SAC/signature behavior require
subsequent evidence; local lifecycle results do not stand in for that work.

Records: [decision 0036](decisions/0036-phase-16-testnet-preparation.md),
[evidence 0034](evidence/0034-phase-16-testnet-preparation.md),
[live scenario matrix](evidence/0034-phase-16-scenarios.md).

## Phase 15 follow-up — separate loan management (2026-11-07)

At the user's request, moved loan state, interest/carry, debt indexes, repayment
receipts and deterministic allocation into `contracts/loans`, authorized only by
its immutable core binding. Core retains default snapshots, original circle
obligations and reserve cash orchestration. Repayment token failure rolls back
all three contracts. Existing loan RPC signatures/result schemas and all
financial terms stay unchanged; the constructor adds `loans` and read selector
40 exposes `loan_manager_address`. No direct member/administrator loan authority,
asset custody or callback into core/reserve was added to the manager.

Core is 125,985 bytes (2,770 / 2.15% smaller); reserve remains 13,447 and loans
is 16,112. Validation passed 45 native cases, 44 release-WASM fixture regressions,
all six full WASM duration/cohort histories and 32 operations cases. ABI sidecars,
formatting and whitespace checks passed. Loan fault/retry checks cover manager
origination/count, interest, receipts, original obligations and cash rollback.
Measured loan repayment and 12-member activation fit the known resource fields;
SDK model/token-double limitations and prior public/archival evidence gaps remain.

The deployment tooling requires all three hashes and schema 3, includes manager
events and binds its journal to manager identity/code. The previous pair drafts
are superseded pending their separate Phase 16 preparation refresh. No live
transaction or new identity was created. Unrelated starter deletions are left
outside the refactor commit.

Records: [decision 0037](decisions/0037-loan-manager-contract.md),
[evidence 0035](evidence/0035-loan-manager-contract.md).

## Phase 16 refresh — three-contract preparation finalized (2026-11-08)

Finalized schema-3 release/deployment/launch inventories after the loan-manager
extraction. The manifest pins implementation commit `42a5467`, all three exact
WASM hashes, five sidecar hashes and fresh public salts. Reserve and loans are
bound to the future core; all three expected IDs independently match the pinned
CLI's offline derivation. Six unsigned upload/create steps preserve code hashes.
All nine December 1 launch requests match the exact exported core ABI. Existing
public role accounts/funding targets remain unchanged and no new keys were made.

A clean Git archive of implementation commit `42a5467` rebuilt offline with the
pinned official wrapper and reproduced all three verified release hashes. The
user's subsequent starter cleanup commit `1ce5420` is preserved. Artifact/schema
hashes, constructor inputs, draft consistency and whitespace checks passed for
this finalization; financial test suites were not repeated for documentation
and inventory changes. Earlier evidence records their actual passing results.

The refactor and unsigned preparation are finalized. Public Phase 16 remains
pending specific transaction authorization, live preflight and external signing.
No funding, trustline, upload, deployment, circle creation or financial transfer
was performed. Historical network observations stay dated November 7. Actual SAC,
signatures, protocol compatibility, archival recovery and larger histories remain
unverified; formal-default entitlement restoration remains unavailable.

Records: [decision 0038](decisions/0038-three-contract-release-preparation.md),
[evidence 0036](evidence/0036-three-contract-release-preparation.md).

## Phase 16 — funded rehearsal accounts and faucet-budget gate (2026-11-08)

At the user's request, opened the Stellar/Circle faucet pages in Brave, retained
the three existing role accounts, and generated five proposed six-month member
accounts for slots 2–6. All eight accounts received 10,000 Testnet XLM each from
Friendbot. The operator and five members created authorized native Circle USDC
trustlines; their signed Testnet transactions and Horizon observations are
recorded. All six observed USDC balances are zero. One ordinary Circle claim
attempt for member slot 2 stopped at human verification without an automatic
challenge interaction or retry. No successful Circle claim, reserve top-up,
circle, enrollment or other RoSCA financial transaction is recorded. Circle's
displayed limit is 20 USDC per address per blockchain every two hours.

Live read-only preflight confirms the Testnet passphrase, healthy protocol-30 RPC
and native USDC SAC precision of seven decimals. All three existing artifact
hashes and five sidecar hashes match the reviewed release inventory. Existing
local verification passed: 45 Rust cases with 0 failures and 1 intentionally
ignored exact-WASM lifecycle case, 32 Python operations cases and ABI checks.
No build or financial source change was made.

The requested entire member schedule cannot fit 20 USDC under the current $180
minimum payout; the cheapest supported full schedule is $165.60. A proposed
separate $18 six-month Testnet circle would keep five slot-2–6 member totals
within $20 while leaving slot 1 pool-owned, but its payout-grid exception remains
unapproved and unimplemented. Existing protocol rules and release artifacts are
preserved. Real November-cohort dates cannot be accelerated for a complete live
test today.

Automatic approval review rejected sending the three internal WASMs to the public
RPC for upload simulation because specific artifact-exposure approval was
missing; the requested approval remains pending. No artifact upload simulation,
upload or deployment succeeded. Contract authorization, protocol compatibility,
Circle human verification/funding, full live lifecycle and archival evidence
remain outstanding. Phase 16 is **not complete**.

Records: [decision 0039](decisions/0039-testnet-faucet-budget.md),
[evidence 0037](evidence/0037-testnet-faucet-rehearsal.md),
[public accounts](../config/testnet-smoke-accounts.json),
[XLM funding](../config/testnet-smoke-funding.json),
[USDC trustlines](../config/testnet-smoke-trustlines.json),
[read-only preflight](../config/testnet-smoke-preflight.json),
[conditional scenario](../config/testnet-smoke-plan.json),
[Circle trial](../config/testnet-smoke-circle-faucet.json).

## Phase 16 — isolated Testnet immediate checks complete (executed 2026-11-08; reviewed 2026-11-10)

The user approved exactly an $18 six-month circle in a separately built,
default-off `testnet-rehearsal` core. Its five slot-2–6 schedules total 19.80,
19.26, 18.00, 17.64 and 17.28 USDC. Slot 1 is left vacant for later pool-owned
activation; first-time member history is not bypassed. Rates, accounting,
refund/default/loan rules, real dates and ordinary payout configurations remain
unchanged. The isolated core is 126,056 bytes with SHA-256
`fe1c0a85bd4e97f84cb41f52aca78cead9a490e7b8edf31b823f3aa393b86e19`.
All three previous standard artifact hashes are preserved.

All five members and the operator now have confirmed 20-USDC Circle grants,
120 USDC total. The user completed the visible human verifications and claims;
no CAPTCHA was automated or bypassed. Explicit artifact-exposure approval
resolved the previous automatic-review gate. Three standard and three rehearsal
upload simulations succeeded against public protocol-30 Testnet. Three focused
feature-enabled and two default-build rules cases passed; earlier 45 native,
32 operations and ABI results are recorded separately, not represented as a
fresh full feature regression campaign.

The user separately authorized six deployment transactions, the 20-USDC pool
top-up, synthetic assessments/enrollments, all thirty scheduled contributions,
payment retries and a disposable 0.1-USDC exit/refund/retry check. All six
deployment transactions are now confirmed, with expected constructor IDs,
independently verified code hashes and initial zero-custody reads. Main circle
creation, the 20-USDC pool top-up, all five assessments, five main enrollments
and all thirty installment payments succeeded. Every member's first payment was
retried with no additional transfer. A disposable enrollment received 0.1 USDC,
exited within the allowed window and refunded the whole amount, including its
paid service-fee portion. Refund retry returned the original receipt without a
second transfer and restored custody exactly; only disposable capacity was
released.

The run completed on November 8 at 07:20:31 UTC. Its 80 operation records contain
59 confirmed signed transactions, 17 successful read-only operations, three
expected simulation rejections (conflicting payment identity, early activation
and early completion) and one local CLI JSON-number parser rejection before
broadcast. The corrected assessment simulation and actual issuance succeeded;
no failed onchain transaction is claimed. All 92 recorded operational checks
passed. Final saved custody is 111.98 USDC actual/controlled cash: 20 pool cash
and 91.98 protected refund escrow. Fees collected, payout cash, funded discounts,
receivables and backing shortfall are zero. Five prepaid main enrollments retain
their original capacity and remain incomplete before cutoff.

November 10 finalization reviewed that completed run and executed only
`python3 scripts/testnet/rehearsal.py reconcile`. At 07:57:26 UTC, protocol-30
ledger 5,654,774, the fresh report confirms 111.98 USDC in the reserve and member
wallet remainders 0.20/0.74/2.00/2.36/2.72, totaling 8.02. All 120 USDC reconcile;
the core, loan manager and operator each hold zero. No new transaction, test
suite or WASM build was performed during finalization. November 8 remains the
execution date, and original transaction/check counts remain unchanged.

Activation still awaits November 15 at 00:00 UTC, the first deadline November 28
and first payout November 30; all are 03:00 Nairobi. Six real rounds end April
30, 2027. The empty disposable circle must be cancelled at cutoff. The future
action inventory is unsigned; no scheduler was installed and no future action
was broadcast. Prepayment cannot stand in for activation, funded payouts or a
complete public lifecycle. Phase 16 remains incomplete.

Records: [decision 0040](decisions/0040-isolated-testnet-rehearsal.md),
[evidence 0038](evidence/0038-isolated-testnet-rehearsal.md),
[isolated release](../config/testnet-rehearsal-release.json),
[simulations](../config/testnet-rehearsal-simulations.json),
[execution journal](../config/testnet-rehearsal-execution.json),
[fresh final balances](../config/testnet-rehearsal-final-balances.json),
[unsigned future actions](../config/testnet-rehearsal-follow-up.json),
[confirmed Circle grants](../config/testnet-smoke-circle-faucet.json).
