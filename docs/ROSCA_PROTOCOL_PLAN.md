# RoSCA on Stellar: Product and Implementation Plan

**Status:** consolidated working specification for review and implementation planning  
**Development environment:** VS Code, Rust, Soroban, Stellar CLI  
**Initial asset:** Circle-issued native USDC on Stellar  
**Networks:** Stellar Testnet first; Mainnet only after review and staged rollout

**Testnet rehearsal exception confirmed:** 2026-11-08 —
[decision 0040](decisions/0040-isolated-testnet-rehearsal.md). This narrowly scoped
exception is described in section 2.1; standard product economics remain below.

**Latest policy confirmation:** 2026-11-05 — [decision 0024](decisions/0024-standalone-refund-only-funding-groups.md),
following [decision 0023](decisions/0023-charge-loan-repayment-allocation.md),
[decision 0022](decisions/0022-foregone-service-fees-after-default.md),
[decision 0021](decisions/0021-payment-allocation-charge-boundaries.md), and
[decision 0020](decisions/0020-deadline-funding-default-policy.md).
The financial lifecycle policies below are confirmed directions for subsequent
implementation. Phases 07–15 now implement and locally exercise the lifecycle;
see [status](status.md) for actual evidence and remaining release gates.

## 1. Purpose and product model

Build a Soroban protocol for rotating savings and credit circles (ROSCA). Each circle has a fixed payout amount, duration, participant count, start cohort, payout schedule, and slot-based contribution schedule. Members contribute USDC on schedule; one member receives the circle payout in each round. Early payout slots pay higher fees, while later slots receive discounts funded from the contingency pool.

The contract coordinates funds and records verifiable participation. Bank and mobile-money statement review stays offchain. An authorized assessor submits a minimal attestation of eligibility and sustainable monthly contribution capacity. The contract derives affordable payout eligibility from that capacity, existing commitments, duration, and slot pricing without publishing statements or a detailed score.

## 2. Product rules

### 2.1 Circle sizes and payout amounts

| Duration | Participants | Payout rounds |
|---:|---:|---:|
| 6 months | 6 | 6 |
| 10 months | 10 | 10 |
| 12 months | 12 | 12 |

These participant counts define the full slot capacity and round count. On
2026-11-04 the user permitted continuation with up to two vacant slots funded
by the contingency pool, without reducing payout amounts, rounds, or the
remaining members' terms. Three or more empty slots at cutoff require
cancellation, with no operator override; see section 2.5.1,
[decision 0012](decisions/0012-enrollment-exits-pool-vacancies-refunds.md), and
[decision 0013](decisions/0013-mandatory-underfilled-cancellation.md).

The payout amount must be divisible by 6, 10, and 12. Their least common multiple is 60, so valid amounts are multiples of **$60** from **$180 through $24,000**, inclusive: **398 payout amount choices**. The first three are $180, $240, and $300.

For the separately identified Testnet faucet rehearsal only, the user approved
exactly an **$18 payout for a six-month circle** on 2026-11-08. A default-off
`testnet-rehearsal` build feature admits that additional configuration. Five
fresh members take slots 2–6, with full scheduled pay-ins of $19.80, $19.26,
$18.00, $17.64 and $17.28; slot 1 is a pool-owned vacancy. Each member's six
on-time installments fit a single 20-USDC faucet grant. Gross vacancy principal
and member discounts require $19.08 of pool funding before recoveries/fees.
Rates, token precision, funding guards, original real calendar dates and all
other financial rules remain applicable. This does not authorize other small
payouts, a different duration, accelerated clocks, or Mainnet deployment. Keep
its build output, hashes, manifest and three deployed instances distinct from
the standard release. See [decision 0040](decisions/0040-isolated-testnet-rehearsal.md).

The base contribution for a member is payout amount divided by duration. Their actual scheduled contribution is adjusted by the slot's total fee/reward percentage, spread evenly over the circle's contribution periods. Positive percentages are fees; negative percentages are discounts/rewards.

### 2.2 Slot fee and reward schedules

Percentages apply to the payout amount over the full circle. The corresponding amount is allocated evenly over that member's contribution periods.

| Slot | 6 months | 10 months | 12 months |
|---:|---:|---:|---:|
| 1 | 14% | 15% | 16% |
| 2 | 10% | 12% | 14% |
| 3 | 7% | 9% | 11% |
| 4 | 0% | 6% | 7% |
| 5 | −2% | 3% | 4% |
| 6 | −4% | 0% | 1% |
| 7 | — | 0% | 0% |
| 8 | — | −2% | 0% |
| 9 | — | −4% | −2% |
| 10 | — | −6% | −4% |
| 11 | — | — | −6% |
| 12 | — | — | −8% |

As a schedule-level check, these produce net fee income after rewards of 25% of payout across all six members in a 6-month circle, 33% across all ten in a 10-month circle, and 33% across all twelve in a 12-month circle. They are not a promise of protocol profit: pool advances, defaults, and operating costs affect the actual balance.

### 2.3 Initial circles and successors

At launch, create nine opening circles: three payout amounts ($180, $240, and $300) for each of the three durations. Each circle is a distinct instance with its own exact start date and enrollment state.

When a circle fills, the operator may create a successor for the same amount and duration in the next available start cohort. Demand may justify multiple circles with the same amount, duration, and start cohort. The operator may also create a specific circle. Circle terms become immutable once a member joins; administrative changes should be limited to narrowly defined, auditable operations.

The earlier proposed two-month staggering is superseded by the clarified start cohorts below: circles may start on the 1st or 15th. Successors use the next available cohort rather than a fixed two-month interval.

### 2.4 Start cohorts, join cutoffs, and payouts

A circle opens **one calendar month before its cohort date, on the same day of the month**: the November 1 cohort opens October 1, and the November 15 cohort opens October 15. The user explicitly corrected the 15th-cohort opening on 2026-10-31. The 1st and 15th refer to **circle start cohorts**; recurring payouts are on the 30th or 15th, respectively. The nominal payout month stays attached to the round even when February's actual payout moves into March. See [decision 0005](decisions/0005-phase-03-calendar.md).

| Start cohort | Join cutoff | First payout | First contribution deadline |
|---|---|---|---|
| Starts on the 1st | 15th of the start month | 30th of the start month; March 1 for nominal February | Exactly 48 hours before payout (e.g. Nov 28 for Nov 30) |
| Starts on the 15th | 1st of the following month | 15th of the following month | Exactly 48 hours before payout (e.g. Dec 13 for Dec 15) |

All named dates occur at **00:00 UTC** (03:00 Africa/Nairobi). The enrollment time window is `opens_at <= now < join_cutoff`: joining stops at the start of the named cutoff date. A payout is eligible from its stored payout timestamp, subject to funding and all other lifecycle checks. The confirmed next-lifecycle payment rule is inclusive: `now <= contribution_deadline` is on time; lateness and missed-deadline processing apply only when `now > contribution_deadline`. This does not move the joining cutoff. Phase 05's narrower implemented payment boundary is described in section 5.1.

Thereafter, the 1st cohort pays on the **30th even in 31-day months**, and the 15th cohort pays on the 15th each month. When a nominal February round would use the 30th, schedule its actual payout on **March 1** and subtract exactly **172,800 seconds** for its contribution deadline: **February 27 in ordinary years and February 28 in leap years**. This corrects the earlier fixed February 27 example. Continue later rounds by nominal month: February's March 1 payout is followed by March's March 30 payout. Store every actual deadline and payout as an explicit Unix-second timestamp; the chain does not run scheduled jobs itself.

| Example cohort | Scheduled opening | Join cutoff | First contribution deadline | First payout |
|---|---|---|---|---|
| November 1, 2026 | October 1, 2026 | November 15, 2026 | November 28, 2026 | November 30, 2026 |
| November 15, 2026 | October 15, 2026 | December 1, 2026 | December 13, 2026 | December 15, 2026 |
| February 1, 2028 | January 1, 2028 | February 15, 2028 | February 28, 2028 | March 1, 2028 |

From scheduled opening to cutoff, the 1st cohort has 42–45 days for enrollment and the 15th cohort has 45–48 days. For the November examples above those windows are 45 and 47 days. Both cohorts follow the same calendar-month opening rule; month lengths and cutoff dates mean the day counts differ. The cutoff is 14–15 days before first payout. An operator-created circle recorded after its scheduled opening has only the remaining time before cutoff; the record must retain its actual creation time separately. Phase 03 allows creation before cutoff and fixes terms at creation, with no edit or cancellation entry point; see [decision 0006](decisions/0006-phase-03-circle-records.md).

### 2.5 Enrollment and first-time members

- A member selects an open slot in an existing circle and must satisfy the current credit attestation, payout limit, and contribution capacity across overlapping circles.
- Multiple simultaneous circles are allowed only when their combined scheduled contributions fit the member's assessed capacity. Capacity is not checked independently for each circle: a $60 monthly limit cannot support overlapping scheduled obligations of $40 plus $30. This policy was confirmed on 2026-11-04; see [decision 0008](decisions/0008-roles-attestations-capacity.md).
- Group combined contributions by their scheduled calendar month, using each stored round's nominal year/month. The user selected this monthly rule on 2026-11-04; see [decision 0009](decisions/0009-guardian-review-capacity-months.md). A nominal February contribution counts in February even when its payout occurs March 1; the March round counts separately in March. This is not a rolling 30-day window.
- Reserve the member's full scheduled contribution calendar when accepting enrollment. Early payment settles the installment but leaves its original amount counted in its scheduled month when evaluating further joins, including future scheduled months paid in advance. Paying early does not replenish monthly capacity or move the contribution into its actual payment month. Check every affected month of the proposed join. Completion/payment status and monthly capacity reservations are separate. The user selected this rule on 2026-11-04; see [decision 0011](decisions/0011-scheduled-capacity-reservations.md). Enrollment cancellation is addressed in section 2.5.1.
- On 2026-11-05 the user confirmed that arrears block new joins. A lower reassessment also blocks a new join if any remaining scheduled nominal month already exceeds the current assessed capacity, even when that month does not overlap the proposed circle. Otherwise, check the proposed schedule against combined monthly reservations. Existing commitments, amounts, and payment paths remain unchanged. Paid installments still consume their original scheduled month's capacity. This rule governs new enrollment, without choosing late-charge, cure, or default processing; see [decision 0019](decisions/0019-phase-05-roles-enrollment.md).
- The assessor supplies monthly contribution capacity, not independent payout caps for each duration. For a requested join, derive payout eligibility by checking the circle's actual scheduled member installments, including its slot fee/discount, against capacity remaining after other circle commitments in each affected month. Preserve the global payout grid and other eligibility rules. The user confirmed this choice on 2026-11-04; see [decision 0010](decisions/0010-assessor-removal-derived-payouts.md).
- Slot 1 is unavailable to a first-time member until the member has completed at least two circles.
- Slot 2 has no completed-circle restriction; all other eligibility and capacity checks still apply. This rule was confirmed on 2026-10-31; see [decision 0002](decisions/0002-slot-1-experience.md).
- A circle counts as completed for this purpose when the member has fully paid their obligations. Timely payment is not required for completion, but late payment can reduce the member's future payout limit.
- The contract must enforce unique membership, slot availability, cutoff, eligibility, payout limit, and any suspension before accepting enrollment.
- The join cutoff and first contribution schedule above are confirmed.

For this new-join check, remaining months are the current and future nominal
calendar months. A reservation's month ends at 00:00 UTC on the first day of the
next nominal month; elapsed month totals may be pruned without treating payment
as released capacity. Unpaid obligations remain tracked independently, so a
nominal February installment still blocks a new join through arrears after its
month total has elapsed, including when its payout falls on March 1.

### 2.5.1 Enrollment exits, pool-funded vacancies, and early collections

The user confirmed these policy directions on 2026-11-04; see
[decision 0012](decisions/0012-enrollment-exits-pool-vacancies-refunds.md):

- A member may leave through `join_cutoff - 172,800 seconds`, inclusive:
  voluntary exit requires `now <= exit_deadline`. The user confirmed equality
  in [decision 0014](decisions/0014-enrollment-timing-boundaries.md). Joining
  remains allowed strictly before cutoff; the join cutoff itself does not move.
- A circle may continue with up to two vacant slots. The contingency pool
  funds those slots using the pool-replacement model and receives their slot
  payouts. Keep the original slot count, round dates, payout amount, and
  enrolled members' installments. This is not permission for an underfunded
  payout or a promise of unlimited reserve liquidity.
- Vacant slots have no defaulting borrower: record them as pool-owned positions,
  with pool cash funding and payout recovery separately accounted for. Do not
  create member debt, penalties, loans, refund credit, or fictitious collected
  service fees for nonexistent members. Do not count both a pool-owned payout
  recovery and a member payout for the same slot.
- Three or more empty slots at cutoff **require cancellation**, with no
  operator override, as confirmed in
  [decision 0013](decisions/0013-mandatory-underfilled-cancellation.md). Determine
  the count from actual member enrollment at cutoff before assigning any pool
  positions. At least 4, 8, or 10 members are needed for 6-, 10-, or 12-month
  circles, respectively, for eligibility to continue.
- Any enrolled member or operator may finalize that required cancellation at
  or after cutoff, release cancelled-circle capacity reservations, and preserve
  the historical circle record and dates. There is no autonomous cancellation
  job. Pending finalization does not allow such a circle to activate, accept
  further contributions, fund vacant payout slots, or pay out. Refund settlement
  remains allowed and the full pre-cutoff refund liabilities stay protected.
- This threshold concerns vacancies **at enrollment cutoff**. Later member
  defaults follow the existing default model; they do not retroactively cancel
  a circle or impose a two-position cap on subsequent default coverage.
- Member contributions may be collected from the circle's cohort timestamp,
  inclusive: `now >= starts_at`, while enrollment remains open. The start is
  the 1st or 15th cohort date at 00:00 UTC, not its earlier opening date, as
  confirmed in [decision 0014](decisions/0014-enrollment-timing-boundaries.md).
  Do not require final enrollment closure/full enrollment merely to accept
  those permitted early collections. Other authorization and lifecycle checks
  still apply; contribution-deadline equality follows section 5.1, separately
  from the joining and exit boundaries.
- For an allowed enrollment exit or cancellation of the circle, refund actual
  member-paid USDC collected before cutoff, including any installment service
  fee collected. Exclude pool-funded discounts, advances, and pool-owned slot
  funding. No cancellation deduction was selected. This enrollment refund is
  separate from the existing pre-payout **default** refund, which deducts its
  applicable charges under section 5.5.
- Early collections that remain refundable must stay fully backed and separately
  accounted for, including the refundable fee portion. They cannot be spent as
  available contingency reserve or surplus while those refund liabilities remain.

Joins accepted when `exit_deadline < now < join_cutoff` are binding immediately
because voluntary exit has closed. Disclose that condition when accepting such
joins. At exactly `exit_deadline`, the inclusive exit rule still applies. The
guardian's pause of new enrollment does not remove an existing member's allowed
exit/refund rights. The confirmed November 1 example uses November 1 00:00 UTC
for collections, November 13 00:00 UTC as the last permitted exit timestamp,
and November 15 00:00 UTC as the excluded joining cutoff. All are 03:00 Nairobi.

On 2026-11-05 the user accepted enrollment finalization at or after cutoff for
eligible circles with zero, one, or two actual vacancies, without a reserve
buffer or a requirement to prefund all future vacant-slot installments. See
[decision 0020](decisions/0020-deadline-funding-default-policy.md). Release
pre-cutoff escrow only when the corresponding enrollment refund rights have
ended; protected exit/cancellation liabilities remain backed until settled.
Activation does not authorize spending unavailable cash. Funding deficits are
assessed at contribution deadlines and funded during the following 48-hour
window, with full funding required before the affected payout can execute.
Three-vacancy cancellation remains mandatory; neither an unfunded eligible
circle nor a late funding transaction silently changes terms or creates a new
cancellation rule. Original dates and history are retained.

### 2.6 USDC precision and payment of network fees

Use Circle's native USDC asset on Stellar only for the first release. Token address/issuer configuration must be network-specific and verified at deployment. Future local stablecoins should be added through explicit supported-asset configuration, not by accepting arbitrary tokens.

Use integer arithmetic in USDC's smallest units (Stellar USDC has 7 decimal places). No cent-level rounding is applied. For a nonnegative total allocated across periods, use the integer quotient in every period and add one atomic unit to each of the earliest periods until the remainder is exhausted. Allocate base contribution, fee, and reward independently, then calculate each member installment as base plus fee minus reward. This allocation rule was confirmed on 2026-10-31. It preserves each component total exactly; the current payout grid and fixed rates already divide evenly across the supported durations. Apply the same allocation rule to any already-determined total that is distributed across periods; this arithmetic rule does not itself authorize spreading cure charges into future installments.

For next-lifecycle 3% penalties, 1% daily fees, and 4% loan interest, use integer
arithmetic, retain fractional atomic-unit remainders, and round each cumulative
nonnegative charge category down to whole atomic units. Splitting calls or
payments for the same economic payment history must not change charges solely
through repeated rounding or discarded remainders. Preserve separate bases and
charge identities; carry does not authorize interest-on-interest or combining
unrelated members' fractions. Partial principal repayments affect subsequent
interest periods under section 5.4. Token precision alone does not choose
rounding direction. Avoid floating-point arithmetic.

Users pay RoSCA service fees and obligations in USDC. Network transaction fees are a separate concern: integrate a relayer/fee-forwarder flow that can sponsor XLM network costs and collect an authorized, bounded USDC transaction fee if enabled. Clearly disclose that charge. Sponsored network fees do not remove the need for an account/wallet, valid authorization, or any required USDC trustline/token authorization.

## 3. Credit attestation and member risk

### 3.1 Offchain assessment, onchain claim

The assessor reviews bank and/or mobile-money statements offchain, estimates the contribution amount the person can sustain consistently, and signs a compact attestation. Do not store statements, transaction history, identity documents, or detailed reasons onchain.

The confirmed issuance route is an assessor-authorized onchain transaction containing only the minimal claims below. The assessor authenticates that submission through the network's account authorization; the member does not need to carry a separately signed portable certificate for this release. The user selected this route on 2026-11-04; see [decision 0008](decisions/0008-roles-attestations-capacity.md).

Assessments must be reviewed every 90 days. As selected from the new-join validity options on 2026-11-04, an issued assessment may permit new joins for at most 90 days from issuance, subject to its recorded expiry and other eligibility checks; see [decision 0009](decisions/0009-guardian-review-capacity-months.md). Renewal requires a new assessor-authorized review/submission; expiry does not renew the claim automatically. Expiry blocks new joins but does not cancel existing circle commitments or require renewal merely to continue an existing circle.

Removing an assessor prevents further issuance by that assessor but does not automatically invalidate assessments issued while authorized. Those assessments may still permit new joins until their recorded expiry unless individually revoked, subject to the other claim-validity and eligibility checks. Preserve the assessor's authorization-at-issuance provenance; do not require the issuer to retain the assessor role throughout a valid assessment's lifetime. The user selected this behavior on 2026-11-04; see [decision 0010](decisions/0010-assessor-removal-derived-payouts.md). Role removal does not renew, extend, or restore an individually revoked assessment.

The user subsequently confirmed both lifecycle choices in
[decision 0016](decisions/0016-assessment-revocation-replacement.md):

- The administrator may revoke an individual assessment. Its issuing assessor
  may also revoke it while that issuer still holds assessor authority. Another
  assessor has no issuer-based revocation authority over that claim.
- Each member has one current assessment. A new authorized assessment replaces
  the previous one; expiration or revocation of the newer assessment never
  restores an older assessment. These transitions govern future joins without
  rewriting existing circle commitments.

The initial implementation retains a persistent current record/version for each
member. Versions start at 1 and advance by one. An identical current-version
submission returns the original record, including any later revocation, without
renewing validity or publishing another submission event. An expired or revoked
assessment remains recorded; it is not deleted to reset version history. Typed
events retain prior audit hashes. Issuance rejects future issued-at timestamps,
expired claims, negative capacity, zero policy versions, and intervals exceeding
90 days; current validity ends at the expiry timestamp. This layer records
claims and validates their status/time only. Circle affordability, enrollment,
completion tracking, and member financial settlement require their own stored
lifecycle checks; assessment validity alone is insufficient.

An attestation should contain:

- member Stellar account (or an appropriately privacy-preserving account reference);
- eligibility status: eligible, ineligible, or suspended;
- maximum sustainable total monthly contribution capacity across overlapping circles, in USDC atomic units;
- no independent assessor-set payout caps by duration: derive payout eligibility from monthly capacity remaining after existing commitments and the requested circle's duration and scheduled slot fee/discount;
- evidence categories reviewed (bank statement, mobile-money statement, or both), not the underlying records;
- assessment-policy version and optional opaque audit reference;
- issued-at and expiry timestamps;
- issuer identity/role and verifiable signature;
- version/nonce and revocation or replacement mechanism.

The contract authorizes the assessor when an assessment is issued. Before a join, validate that issuance provenance, expiry, nonce/version, revocation, and status, without invalidating the claim merely because the assessor was later removed. Derive affordable payout eligibility from the member's monthly capacity and requested circle terms. Keep previous attestations or their hashes/event references for auditability. A new attestation applies to future joins; it must not silently rewrite existing circle terms.

### 3.2 Participation history and limit review

Record objective participation events onchain: contributions, payment timestamps, missed deadlines, penalties, pool advances, cure/repayment, completion, payout, suspension, and outstanding debt. After each completed circle, an authorized risk service/assessor reviews both the original offchain evidence (as permitted) and onchain history, then issues a revised signed attestation that may raise or lower the limit.

Keep suspension distinct from a reduced limit. A late payment can lower future capacity without automatically banning the member. Two consecutive missed installment deadlines trigger lifecycle suspension under section 5.3, even when partial payments were made. Cure removes that episode's restriction only after its required obligations are cleared; it does not replace an expired assessment, reverse an assessor's independent eligibility decision, or excuse arrears elsewhere. Provide a reason code category or audit reference without publishing sensitive details.

## 4. Funds, contingency pool, and accounting

Use explicit accounting buckets/ledgers for:

1. member contributions held for circle payouts;
2. service fees credited to the contingency pool;
3. discount/reward subsidies from the contingency pool toward payout funding (reducing member pay-in, with no separate reward payment);
4. pool advances made for missed member contributions;
5. penalties and daily fees owed;
6. member refunds/credits;
7. post-default loan principal and interest;
8. any protocol amount eligible for withdrawal under a separately defined policy.

Do not treat the contract's token balance as a single unallocated pot. Maintain liabilities and reserve availability per token and reconcile every transfer against ledger changes. Collected circle fees flow to the contingency pool first. The pool can start with zero reserve; fees accumulate there and an operator may top it up. Define a governance-controlled withdrawal policy that cannot withdraw funds backing member payouts, rewards, refunds, or outstanding advances.

Fees collected during refundable enrollment remain encumbered by the full
enrollment refund liability in section 2.5.1; recording a fee does not make its
cash available for other spending. Pool-owned vacant slots also need their own
cash/recovery ledger, rather than fictional borrower receivables or fee income.

No reserve buffer is required by the confirmed next-lifecycle policy. Assess
aggregate cash deficits for circles sharing a contribution deadline and allow
top-ups before their payouts, exactly 48 hours later. Include actual payout
funding needs, vacant-slot funding, scheduled discounts, and unfunded queued
default refunds without counting the same cash requirement twice. Net these
against cash genuinely available for those obligations; borrower debt and unpaid
service-fee receivables are not cash. Recompute outstanding shortfalls after
partial/late payments, top-ups, and settlements. A covered installment remains
one obligation, not both a new payout-funding need and an advance recovery.

The funding window is an operational target, not guaranteed liquidity. All
payouts in a shared-deadline funding group must wait until that entire group is
fully funded. Queued default refunds assigned to the group rank equally and
are included in its full-funding requirement; do not prefer one circle or payee
by paying it while another group liability remains unfunded. Preserve separately
backed enrollment exit/cancellation refunds rather than consuming their cash for
this group. Bounded grouping, cash reservation, and retry processing must keep
the full-funding gate intact without double assignment of a liability.

If the group remains underfunded at its payout timestamp, block its outgoing
settlement, retain all liabilities, and emit an overdue-funding alert. The
administrator can retry processing once the group is sufficiently funded. Keep
the original nominal payout dates and record actual settlement times; timely
payout remains the operating target, not permission to transfer nonexistent
cash. Do not reduce payouts, rewrite schedules, or spend protected refund cash.
When no subsequent normal payout group is available, use the standalone
refund-only funding route in section 4.1 rather than requiring a new circle.

### 4.1 Standalone refund-only funding groups

On 2026-11-05 the user confirmed
[decision 0024](decisions/0024-standalone-refund-only-funding-groups.md).
If no subsequent normal payout group is available, form a standalone group from
all currently eligible, unassigned, matured default-refund claims in a
deterministic fixed snapshot. Each refund retains its amount fixed at day 90;
group creation and delayed funding do not recalculate it or create a new fee.
Freeze membership before outgoing settlement. Later eligible claims belong to a
later group rather than continually enlarging one already funded or processing.

Calculate the group's total cash requirement and emit its aggregate shortfall
immediately. Count only cash genuinely available for this group; exclude
protected enrollment exit/cancellation refund cash, other payout liabilities,
and funds committed to existing groups. Preserve group backing before and
through bounded settlement. All refunds in the group wait until the whole group
is funded; no caller may select a preferred recipient while another included
claim remains unfunded.

Once fully funded, the external keeper or administrator may trigger settlement
under the same eligibility, recipient, backing, and retry guards used by the
normal lifecycle. No new circle, scheduled payout date, or additional 48-hour
waiting period is required: these refunds are already owed. If funding remains
insufficient, retain the liabilities and outstanding shortfall alert; manual
intervention cannot authorize an underfunded settlement. Ordinary circle payout
timestamps and their 48-hour funding window remain unchanged.

A refund already assigned to an earlier blocked payout group stays with that
group and its full-funding condition; do not extract or reassign it into a
refund-only group to bypass equal treatment. Maintain one current group
assignment and settle each refund once, with auditable membership, funding, and
settlement identities. This route is for queued default refunds only. It does
not merge already-backed enrollment refunds into a reserve-dependent queue,
change borrower loan repayments, or grant extra callers/discretionary powers.

## 5. Contribution, payout, and late/default lifecycle

### 5.1 Regular payment and payout

- Each member owes their slot-adjusted installment by two days before the relevant payout.
- A payment is recorded against the correct circle, member, and installment, with idempotent handling to prevent double credit.
- On payout date, pay the designated slot holder the circle payout, subject to the circle's required balance and default/replacement rules.
- If payment collection or reserve coverage is insufficient, do not make an underfunded payout. Emit an actionable shortfall event/report for the keeper/operator and allow topping up before payout.

The user accepted the following next-lifecycle payment policy on 2026-11-05 in
[decision 0020](decisions/0020-deadline-funding-default-policy.md), refined by
[decision 0021](decisions/0021-payment-allocation-charge-boundaries.md) and
[decision 0023](decisions/0023-charge-loan-repayment-allocation.md):

- Allow partial as well as full member-authorized payments through the exact
  contribution deadline, inclusive. A missed deadline exists only strictly
  afterward; payment at the deadline is on time.
- Accept later payments to clear arrears and applicable charges. A late payment
  must first account for the scheduled missed deadlines it crosses; delaying
  processing cannot erase penalties or reset the default clock.
- Before loan conversion, apply repayments to the oldest overdue installment
  balances before charges.
  Allocate a partial installment proportionally between its scheduled
  contribution and service-fee components: half of a $34.20 installment with
  $30 contribution and $4.20 fee pays $15 contribution and $2.10 fee. Preserve
  cumulative component totals in atomic units without creating a new member
  obligation through rounding. After overdue installments, pay assessed
  penalties and accrued daily fees in oldest-due order across both categories.
  Full cure still requires all overdue installments and applicable charges.
  After conversion use section 5.4's principal-first order instead of applying
  the pre-conversion proportional installment split to a loan repayment.
- Repayment of a pool-covered installment recovers the recorded advance and
  unpaid fee receivable; it does not fund that installment's payout a second
  time. Partial payments reduce actual outstanding member obligations and the
  relevant cash shortfall without creating fictional fee income.

**Historical Phase 05 implementation boundary:**

For Phase 05, the user selected a bounded payment implementation on 2026-11-05:
accept complete, identified on-time installments strictly before the earliest
unpaid contribution deadline in that enrollment. Payments at or after that deadline
remain rejected by the current code pending next-lifecycle implementation;
decision 0020 selects the later policy without modifying that implementation.
Collection still begins at `starts_at` inclusive,
uses actual member-authorized USDC transfers, and must reject duplicate funding.
Arrears in another circle block new joins but do not block an otherwise on-time
payment toward an existing enrollment. Within the target enrollment, paying a
future period cannot bypass an earlier unpaid deadline.
Pre-cutoff collections, including fees, remain protected for allowed enrollment
refunds. Timely exits, mandatory underfilled cancellation, and their refund
liabilities are in scope. Actual refund transfers, activation/vacancy reserve
gates, payout execution, pool coverage, and default/deadline processing remain
later-phase work. See [decision 0019](decisions/0019-phase-05-roles-enrollment.md).

Pre-cutoff escrow has no release entry point in Phase 05; implementing the
confirmed eligible-circle activation and funding policy remains later work. On-time post-cutoff
collections in a circle with fewer than three cutoff vacancies follow the
existing regular installment accounting: actual member payment and scheduled
pool subsidy fund base payout cash, while collected fees enter pool cash.
This allocation neither activates the circle nor executes a payout. Every
collection still identifies its member and period, records its actual paid
amount separately from subsidies, and preserves nominal-month reservations.

**Historical Phase 06 implementation boundary (2026-11-07):**

The current operator may finalize eligible enrollment at or after cutoff,
snapshot actual members and at most two pool-owned vacancy schedules, and
release active members' pre-cutoff escrow. No reserve buffer or lifetime
prefunding is required. Released cash and new post-cutoff full payments post
only member-funded contribution principal (`base - reward`) to payout cash and
collected service fees to pool cash. Scheduled discounts stay explicitly
unfunded by period until later deadline-group funding; this changes allocation
timing without changing any amount owed or promised. Full stored-balance backing
remains required; unallocated direct token transfers are not credited as reserve.
Post-cutoff on-time contributions do not depend on an activation transaction.

Protected exit/cancellation refunds remain in escrow and may now be claimed
once by the recorded member, including collected installment fees and excluding
pool-funded sums. Stored enrollment identity fixes the recipient and amount;
persistent receipts retain settlement history even after slot reuse. The
guardian's enrollment pause and later assessment changes do not block claims.
These already-backed refunds remain separate from default-refund funding groups.

Phase 06 retains Phase 05's full/strictly-before-deadline payment acceptance.
Partial/late/exact-deadline contributions, vacancy cash funding/recovery, payout
groups/execution, default refunds, penalties, cures, and loans remain subsequent
bounded work. Activation's immutable snapshot is not proof of full payout
funding. Future grouping must preserve original period attribution and future
prepaid principal. Stored enrollment/roster encodings changed; no migration or
live upgrade is supplied. See
[decision 0025](decisions/0025-phase-06-activation-enrollment-refunds.md).

Soroban contracts do not wake themselves at a deadline. Use an external scheduled
keeper service to submit lifecycle transactions, with administrator/operator
fallback. Both automated and manual calls must enforce the same funding, timing,
recipient, and idempotency checks. Other callers' permissions remain to be
selected. After each contribution deadline has passed, assess its aggregate USDC
shortfall from the deadline's payment state and emit an event including the
scheduled date, affected circle references, and total top-up needed. Delayed
execution does not move financial clocks or manufacture another 48-hour window.
Offchain monitoring delivers alerts and requests top-ups; the event is neither
an automatic offchain transfer nor proof that funding will arrive. This follows
the official [Stellar contract execution model](https://developers.stellar.org/docs/learn/fundamentals/contract-development/contract-lifecycle#execution).

### 5.2 First miss and cure window

- When an installment is missed, the contingency pool covers its remaining payout-funding shortfall, subject to available cash, so the circle can stay current. The member owes only the unpaid remainder of the slot-adjusted installment, including its unpaid service-fee component; prior payments remain credited. Separate the payout-funding advance receivable from the unpaid service-fee receivable; recognize collected fee cash only on actual receipt. For a wholly unpaid $180 six-month slot-1 installment, $30 moves from pool cash to payout funds and $4.20 remains an unpaid fee; the member owes $34.20 before late charges (the full-installment example confirmed on 2026-10-31). For a discounted slot, the pool also funds the scheduled reward subsidy; that subsidy is not extra member debt. Pool coverage neither collects a fee nor funds the payout twice.
- Assess a 3% late penalty at the first and second missed installment deadlines only, with **at most two assessments per uncured arrears episode**. Each assessment uses all then-unpaid overdue scheduled installment balances, including their embedded service-fee component; decision 0021 caps frequency without replacing the previously agreed total-arrears base. Exclude penalties, daily fees, and loan interest from that base. For a $100 installment with $40 paid on time, the unpaid $60 attracts $1.80. Preserve per-deadline identities and the episode assessment count across retries and delayed processing. After the second assessment, daily fees follow section 5.3; do not charge a third 3% or continue 3% penalties on converted old debt. A later separate episode can start only after full cure resets the earlier one.
- At the next contribution deadline, the member is expected to clear two successive installments (the missed installment plus the current one), together with applicable charges.
- Cure requires clearing all overdue installments and required accrued charges for the episode, rather than paying only its first missed installment. Partial payments reduce debt but do not reset an unresolved episode's clock. Full clearance through the day-90 timestamp inclusive clears the episode's suspension/new-join restriction, subject to all other assessment, capacity, and debt checks. Require accrued cure charges to be paid for restoration; this supersedes the former rule spreading them over future installments. If no future installments remain, retain the charges as payable obligations; their existence alone does not start interest before the episode's scheduled day-90 conversion. A cured case does not create a new interest-bearing loan.

### 5.3 Second miss, suspension, daily fee, and ongoing advances

Suspend the member when two consecutive scheduled installment deadlines have
been missed with unpaid installment balances. A token partial payment does not
prevent suspension; the criterion is unpaid obligations, not zero payment
activity. The contingency pool covers the member's future contributions through
the circle end, subject to actual cash availability and the underfunded-payout
guard. Coverage and suspension must not block payments on existing commitments.

- The 1% daily fee is simple and applies to the total arrears frozen at the **second missed deadline**. Example: if the arrears at that point are $68.40, the fee accrues on $68.40, not on the growing pool-advance total.
- Measure daily-fee accrual from the second missed installment's payout timestamp. The first 1% becomes due only after one complete 86,400-second period; charge no fee for a merely started day. Count completed 24-hour periods up to full cure or the current calculation time, capped at 30. Full cure clears the episode's overdue installments and required accrued charges. Partial payments alone do not stop accrual or reset the frozen base. Later coverage does not increase that daily-fee base; whether it creates additional loan principal depends on the reconciled debt model in sections 5.4–5.5.
- Emit events for suspension, frozen arrears base, daily-fee start/end/accrual, each pool advance, and amount due.

The second monthly miss is about 28–31 days after the first missed deadline,
not day 60 on that clock. For example, November 28, 2026 is day 0; December 28
is the second missed deadline (day 30); its payout is December 30 (day 32);
and February 26, 2027 is day 90. The 30-day daily-fee cap does not need to end
exactly at day-90 conversion. Delayed processing does not shift this timeline.

### 5.4 90-day conversion to loan

Anchor each enrollment's unresolved arrears episode to its earliest uncured
missed scheduled contribution deadline, not the processing transaction's date.
The default/loan conversion timestamp is that deadline plus 90 days
(7,776,000 seconds). Partial payment and keeper delay do not restart the clock.
Clear the clock only on full cure of the episode; a subsequent separate miss
starts a new episode. Full payment at the exact day-90 timestamp completes cure
before conversion. Processing conversion or fixing a default refund must wait
until that timestamp has passed, using the day-90 balance after all timely cure
payments; transaction ordering at that timestamp must not defeat the cure right.

For an episode still unresolved after the inclusive day-90 cure boundary,
measure loan principal as of day 90 and apply 4% **simple monthly** interest.
For post-payout default, recognize the whole remaining member contribution
principal under section 5.5, including its future scheduled portion. Keep unpaid
fees and charges separately accounted for under the loan policy. Reconcile
covered installments with those obligations rather than adding the same
installment and its coverage again. Retain unpaid service fees already due by
the day-90 cutoff, late penalties, and daily fees as separate receivables once,
without capitalizing
them into the selected contribution principal. Excess default-refund deductions create debt
under this loan policy, rather than silently disappearing or charging interest
before the conversion timestamp.

Use fixed 30-day periods measured from conversion, counting a started partial
period as a full period. The first period uses the day-90 principal snapshot;
each following period uses the remaining principal at its start. A period's
charge is retained after a principal repayment within that period, and previously
charged interest never enters principal. A $100 period incurs $4; if $80 of
principal is repaid halfway through it, retain that $4 and use $20 for the next
period's $0.80 charge. Full cure exactly at day 90 avoids conversion and its
first-period charge. Delayed processing does not move the scheduled periods.
Use the cumulative integer rounding/carry rule in section 2.6 and keep the
30-day daily-fee cap separate from loan interest.

**Confirmed repayment allocation:** under
[decision 0023](decisions/0023-charge-loan-repayment-allocation.md), apply a
post-conversion repayment to the target loan's remaining contribution principal
first, crediting its original scheduled contribution obligations oldest first.
Only after that principal is cleared, settle retained unpaid service fees,
penalties, daily fees, and incurred loan interest in oldest-due order across
all those charge categories. The list of categories is not a fixed category
priority. Where a converted debt has no contribution-principal component, do
not create one merely to allocate a payment; apply the charge order to its
remaining recorded obligations without duplicating a converted balance.

Use each charge's economic due timestamp, not the date a delayed transaction
happened to record it. Stable same-time ordering is an implementation detail
and grants no administrator discretion to choose which liability is reduced.
Waived future service fees are excluded. Unpaid charges and interest stay
separate; prioritizing principal neither forgives them nor capitalizes them
into contribution principal. Clearing principal alone does not establish full
repayment, completion, or restored eligibility while required balances remain.

For example, $150 contribution principal plus $6 incurred current-period
interest and $14 retained other charges totals $170. A $50 repayment leaves
$100 principal and $20 charges, still $120 owed. Retain the already-incurred
$6 interest; if principal stays $100 until the next period, that period's
interest is $4. This policy does not reduce the charge for the period already
started or change the agreed noncompounding interest rule.

Later pool cash transfers are not automatically new loan principal. Under the
confirmed post-payout model, the whole remaining contribution principal is
already recognized at day 90. Later coverage of those same installments funds
already-counted obligations and cannot add principal or a second interest clock.
For example, if $150 remaining contribution principal is recorded at day 90,
paying $30 of its scheduled circle funding on day 105 does not raise that loan
to $180. Under section 5.5.1, future unpaid service fees are foregone at formal
default rather than becoming new fee debt after conversion. Later pool funding
creates neither additional member contribution principal nor fictitious fee
income. The current lifecycle therefore needs no separate interest clock for
later scheduled service fees. Any new fee/product outside these confirmed terms
requires its own future policy, not inference from a later pool cash transfer.

### 5.5 Default before or after payout

**Member defaults before receiving their payout:**

- The pool replaces the member's contribution obligation through circle end so other members are paid as scheduled.
- Redirect the defaulting member's future slot payout to the contingency pool, which now carries the slot's funding risk.
- Determine the member's account credit from actual member-paid USDC contributions, less only unpaid service fees already due and applicable unpaid penalties/daily fees at day 90. Exclude pool-funded discounts/rewards and advances from member credit; a discount only reduces the installment the member pays. Refund any positive balance to the member from the pool; do not take the entire credit merely because the pool assumes the slot. The actual-payment-only basis was confirmed on 2026-10-31 in [decision 0004](decisions/0004-actual-payment-refund-credit.md); [decision 0021](decisions/0021-payment-allocation-charge-boundaries.md) narrows the service-fee deductions and fixes the amount at day 90.
- Track the replaced slot, pool-funded installments, and redirected payout separately to avoid counting the payout as both a member asset and a pool recovery.

Fix the pre-payout default refund as of day 90 for a member who has not received
their payout, after honoring the inclusive cure boundary. Deduct only unpaid
service fees already due plus unpaid penalties and daily fees once; exclude
future undued service fees and fees/charges already paid. Actual member-paid
credit includes embedded paid service fees, so those already-paid fees are not
subtracted again under this new choice. A fee receivable offset against member
credit is extinguished once, rather than also left as outstanding debt. Charges
exceeding member credit create debt under section 5.4 without duplicate offsets.

If free pool cash cannot settle the positive default refund, persist the unpaid
liability and include its unfunded amount once in the next aggregate funding
group. It ranks equally with that group's payouts, and all group settlements
wait for full funding. The refund amount is not recalculated merely because
settlement is delayed. Do not borrow already-backed enrollment refund cash.
When no subsequent payout group is available, use section 4.1's standalone
refund-only group. An existing group assignment still prevents duplicate
assignment or bypass of that group's full-funding requirement.

Cure may restore the original member's payout entitlement only while that slot's
payout is unexecuted. Circle incompleteness alone is insufficient: a pool-owned
recovery can already have occurred in a still-running circle. Do not pay the same
slot twice or restore a second benefit after a settled default refund. Any
restoration following an executed payout or refund requires an explicit
reconciliation policy before implementation; none is authorized by this record.

**Member defaults after receiving their payout:**

- The pool covers remaining installments so the circle is not affected.
- There is no payout to redirect and no pre-payout credit refund. At day 90 recognize the member's whole remaining contribution principal, keeping unpaid fees and applicable charges separately accounted for.
- Apply the daily fee and 90-day loan conversion rules above. If the debt remains unpaid after conversion, track repayments against principal and simple interest transparently.

The user clarified that a $180 payout with $34.20 previously paid ($30
contribution and $4.20 service fee) leaves $150 contribution principal, with
unpaid fees and charges separate. Paid service fees do not reduce contribution
principal. Together with the selected day-90 principal snapshot, this recognizes
the whole remaining post-payout contribution obligation at that point, rather
than adding it installment by installment as later cash coverage occurs.

Calculate that obligation from the member's stored schedule: scheduled member
contribution total, net of its promised pool-funded discounts, less actual
member contribution cash already credited. For a fee-bearing slot with no
discount this is payout minus paid contribution principal. Preserve discounted
slots too: a $180 slot-5 six-month member who paid five $29.40 installments owes
the remaining scheduled $29.40 contribution principal, not $33. The $3.60
full-circle discount must not become borrower debt. Pool subsidies themselves
are neither member-paid credit nor additional borrower debt. Never add recorded
advances for those same contribution obligations again. This change concerns
post-payout default; it does not convert pool-owned vacancies or pre-payout slot
replacement funding into a new whole-circle borrower loan.

Principal repayments credit the corresponding original scheduled contribution
obligations, oldest first, so ordinary collection cannot charge that contribution
again. Cash repaying an actual pool advance recovers that advance; cash for an
original contribution obligation not yet pool-funded must preserve its circle's
payout backing. Do not treat one payment as both free pool recovery and a second
credit to the same payout liability. Recognition or repayment of loan principal
does not release nominal-month
capacity reservations or create completion credit before all remaining applicable
member obligations are paid. Service fees already due remain owed; the explicit
waiver in section 5.5.1 removes future unpaid service fees from that obligation
check without treating them as member payments.

### 5.5.1 Foregone service fees at formal default

On 2026-11-05 the user confirmed [decision 0022](decisions/0022-foregone-service-fees-after-default.md):
once an episode reaches formal default at its scheduled day-90 boundary, forgo
unpaid service fees whose stored contribution deadlines are strictly after that
boundary. This applies to both pre-payout and post-payout defaults. Service fees
already due at or before day 90 remain payable, subject to the existing refund
offset rules and no double collection.

Use the scheduled default cutoff regardless of processing delay. Full cure at
the exact day-90 timestamp still wins before conversion; a cured episode does
not trigger this formal-default waiver. Earlier temporary pool coverage or
second-miss suspension alone does not waive fees during the cure window.

Waived future fees are foregone protocol fee income, not member debt, loan
principal, an interest-bearing receivable, or a fee the pool pays itself. For
an unpaid future $30 contribution plus $4.20 service fee, the pool supplies the
required $30 payout funding and the protocol forgoes the $4.20 fee. Do not include
that foregone fee as a cash deficit requiring a top-up. Record the waived amount
separately from collected fees and retained unpaid fees so reconciliation and
history remain auditable.

This waives only future fees that remain unpaid; it creates no new refund of
already-collected fees and leaves the existing pre-payout default and enrollment
refund rules intact. Preserve contribution principal, contractual discounts,
the agreed 4% simple loan interest, and all other members' payout economics.
Original schedule/history and capacity reservations remain intact; waived fees
are no longer collectible obligations or a condition of fully-paid completion,
and are never counted as member-paid cash. No discretionary administrator fee
waiver or new financial entry point is authorized by this policy record.

### 5.6 Discounts, rewards, and arrears examples

For negative slot percentages, the contingency pool covers the difference between the base contribution and the discounted pay-in. Record the pool-funded discount for each period separately from the actual USDC paid by the member. The member pays only the discounted installment and receives no separate reward payment. For a pre-payout default refund, credit only actual member-paid USDC contributions before subtracting applicable charges; do not include the pool-funded subsidy. For example, after one fully paid $28.80 installment in slot 6 of a $180 six-month circle, the refund credit starts at $28.80 before applicable charges, not $30. Pool coverage of an unpaid installment creates no member-paid refund credit.

Example for a $180 six-month circle: base installment is $30. Slot 5 has a 2% total discount ($3.60 over six periods), so its installment is $29.40 and the pool funds $0.60 per period. Slot 6's 4% discount gives a $28.80 installment, with $1.20 per period from the pool. Any indivisible atomic-unit remainder follows the deterministic schedule rule in section 2.6.

## 6. Contract architecture

Keep the first release small and auditable. A possible split is:

- **Circle manager:** creation, immutable circle parameters, slots, enrollment, start dates, and round state.
- **USDC/payment accounting:** token transfers, installment records, fee/reward allocation, and member credits.
- **Contingency and default ledger:** pool balance/liabilities, advances, penalties, suspensions, refunds, and loans.
- **Credit attestation verifier:** authorized assessor keys, signed attestation validation, nonce/version, expiry, and revocation.
- **Administration:** role assignment, pause controls, configuration updates, and narrowly scoped emergency recovery.
- **Optional fee-forwarder integration:** transaction gas sponsorship and bounded USDC network-fee collection, separated from circle economics.

These can begin as one contract if that materially reduces cross-contract risk and complexity; preserve module boundaries in code and storage. Do not split into multiple deployed contracts without a clear trust/accounting benefit.

Use role-based permissions for operator, assessor, guardian/pauser, treasury, and upgrade authority. Apply OpenZeppelin Stellar utilities where appropriate, such as access control, pausing, and fee abstraction. Pin exact crate versions and review the library's maturity/security status at implementation time. Prefer immutable deployment for core financial rules; if upgrades are required, use a documented migration process, timelock/multisig governance, user-visible upgrade events, and tests against old storage versions.

### 6.1 Confirmed role-management policy

The administrator appoints and removes operational role holders, with auditable
changes. Administrator handover requires the incoming administrator's acceptance;
proposing a successor alone does not transfer control. These responsibilities
were confirmed in [decision 0008](decisions/0008-roles-attestations-capacity.md).

The user subsequently approved four logical roles held by three distinct
accounts for the initial arrangement; see
[decision 0015](decisions/0015-three-account-role-arrangement.md):

| Account | Roles | Responsibilities |
| --- | --- | --- |
| Combined authority | Administrator and operator | Role management plus circle creation/successors, reserve top-ups, and authorized cancellation finalization. |
| Assessor | Assessor | Offchain assessment and authorized submission of monthly contribution-capacity claims. |
| Guardian | Guardian | Pause and resume new enrollment under section 6.2. |

The combined administrator/operator, assessor, and guardian accounts are distinct
from one another, with one holder for each role in this initial arrangement.
Sharing the administrator/operator account replaces the earlier separate-account
direction in decision 0008. The assessor and guardian retain their separate
permissions; the administrator retains the power to appoint/remove their holders.

On 2026-11-05 the user confirmed the Phase 05 rotation model in
[decision 0019](decisions/0019-phase-05-roles-enrollment.md):

- Keep administrator and operator combined through every handover. A proposal
  alone transfers neither role; the incoming account must accept before both
  roles transfer atomically.
- The current administrator may immediately replace the single assessor or
  guardian. Preserve three distinct accounts, excluding this contract's own
  address, and emit auditable changes. Atomic replacement removes the old
  holder's role without an intermediate vacancy or additional role holder.
- The current administrator may cancel or replace a pending administrator
  proposal. A pending proposal has no automatic expiry. Acceptance must still
  validate the current role configuration and account separation.
- Use native account authorization without adding a separate contract-level
  multisignature requirement. Account-level signer policies remain external
  to these contract role rules.

Role assignment does not authorize changes to existing circle economics,
withdrawal of protected funds, payout redirection, or a contract upgrade.
Assessor replacement preserves prior issuance provenance and assessment validity
under section 3.1. Guardian replacement preserves the current enrollment pause
state; it does not itself pause or resume enrollment.

The fresh-deployment constructor remains
`__constructor(operator, assessor, guardian, usdc)`, establishing the three initial
role holders. Phase 05 adds authorized rotation and acceptance-based handover
under the rules above; no live role addresses have been selected or assigned,
and no storage migration or live role change is authorized by implementation.

### 6.2 Confirmed enrollment pause policy

The guardian may both pause and resume new enrollment, as confirmed on 2026-11-04; see [decision 0009](decisions/0009-guardian-review-capacity-months.md). Resuming enrollment does not require a separate administrator approval. The administrator retains the confirmed power to appoint/remove guardians.

This enrollment pause leaves contributions, repayments, and reserve top-ups available. It does not change existing installment amounts, schedules, or commitments. Emergency controls over outgoing payments are a separate unresolved policy; this decision does not authorize a guardian to freeze or redirect existing payouts.

The contract stores a guardian-controlled enrollment pause flag with authenticated
pause/resume and idempotent repeats. Circle creation, reserve deposits, and
assessment updates are not blocked by it. Stored enrollment must enforce this
guard without adding it to existing payment or allowed exit/refund paths.

Next-lifecycle automation and administrator fallback do not grant new emergency
authority. The identity allowed to pause/resume outgoing payments and the exact
transfer scope remain undecided. Manual calls cannot bypass the same financial
guards that apply to a scheduled keeper transaction.

## 7. Contract operations and events

Expose clear entry points for:

- initialize asset, roles, policy configuration, and initial circles;
- create a circle and successor;
- submit/replace/revoke a credit attestation;
- join a circle/claim a slot;
- contribute and record payment;
- process a deadline and request aggregate reserve top-up;
- top up contingency reserve;
- execute payout;
- cure arrears, distribute cure costs, suspend/restore member;
- cover installments, redirect a defaulted payout, calculate/refund pre-payout credit;
- convert debt to a loan, accrue simple interest, and accept repayment;
- pause/resume sensitive entry points and update authorized roles/configuration.

Emit indexed events for circle creation/fill, membership, attestation changes (without sensitive contents), payments, missed deadlines, penalty assessments, reserve shortfalls, top-ups, pool advances, payouts, suspensions, cures, refunds, default conversions, loan repayments, role changes, and upgrades. Events should make it possible for an indexer and operator dashboard to reconstruct operational status.

## 8. VS Code development workflow

1. Install Rust toolchain, Stellar CLI, and the Soroban WASM target using the current official Stellar instructions. Install VS Code Rust Analyzer and TOML support.
2. Scaffold a Rust Soroban project with the Stellar CLI; organize contract, integration tests, scripts, deployment configuration, and operator documentation in version control.
3. Pin Rust, Stellar SDK/CLI, OpenZeppelin Stellar Contracts, and relayer versions. Keep Testnet and Mainnet configuration separate and keep secret keys out of source control.
4. Develop core accounting and state transitions first. Build local/native contract tests and WASM artifacts. Use local network/sandbox testing before Testnet.
5. Add event indexing, keeper/deadline processing, and a minimal operator workflow for reserve alerts and top-ups.
6. Deploy to Testnet with Circle's official Testnet USDC configuration, verify the derived token/SAC contract, test wallet authorization/trustline flows, and run the complete circle lifecycle with test assets.
7. Run the same release candidate with Mainnet parameters and a read-only deployment rehearsal. Independently verify WASM hash, constructor/init args, asset contract, and role addresses before Mainnet deployment.

### Confirmed deployment architecture (2026-11-07)

Following the compact-ABI and reserve split, the user requested separate loan
management to reduce core size further. The fresh release has three immutable
contracts. The core owns circles, default snapshots, permissions and original
obligations. The reserve holds all controlled USDC in separately reconciled
buckets and accepts financial instructions only from its bound core. The loan
manager owns loan balances, 4% started-period simple interest with atomic carry,
repayment receipts, member debt indexes and deterministic repayment allocation.
Only the bound core can originate, process or repay loans; the manager holds no
tokens and makes no callback into the core or reserve.

The core supplies the confirmed day-90 snapshot and original due obligations.
It authorizes the member, applies the manager's allocations to those original
obligations, recovers actual advances once, protects unfinanced originals, and
receives USDC through the reserve. All three participate in one atomic
invocation; token failure rolls back loan state, receipts and original postings.
Principal-first allocation, economic due ordering, exact cure boundaries, fees,
discounts, eligibility and roles do not change. No new withdrawal, upgrade or
administrator discretion is introduced.

Derive all three IDs from the public deployer and distinct reviewed salts.
Deploy reserve and loan manager against the future core ID, then construct the
core against both. All three artifacts and ABI sidecars form one fresh release;
no migration of previous storage is provided. See
[decision 0037](decisions/0037-loan-manager-contract.md), refining the earlier
[reserve split](decisions/0035-phase-15-compact-release.md).

## 9. Testnet and Mainnet release plan

### Testnet

- Use Stellar Testnet and the official Circle USDC Testnet asset; derive/verify the Soroban token contract address for the network rather than copying a contract ID between networks.
- Use three distinct Testnet role accounts: combined administrator/operator, assessor, and guardian. A separate deployer is optional. Treasury, relayer, upgrade and outgoing pause powers remain unavailable. Use test credentials only.
- Seed all nine launch circles and exercise each duration, slot schedule, cutoff, payout date, February rollover, refund, reward, cure, suspension, pool advance, and loan path.
- Confirm unauthorized callers cannot create circles, change roles, submit attestations, withdraw protected funds, or alter locked terms.
- Transaction sponsorship and USDC fee forwarding remain outside the initial release; enabling either requires separate review and policy.
- Run a full simulated circle for every duration, plus edge cases for partial USDC atomic units and insufficient contingency balance. Test that underfunded payout is rejected and the aggregate top-up alert includes all due circles.

### Mainnet readiness and deployment

- Use only Circle's official Stellar Mainnet USDC asset configuration, checked immediately before deployment. Treat the issuer/asset and derived contract address as deployment configuration that must be reviewed, not hard-coded assumptions copied from Testnet.
- Select a production RPC provider or operate suitable infrastructure; do not depend on public Testnet settings or unverified public endpoints.
- Obtain independent security review of contracts, accounting invariants, signatures, role controls, failure/recovery paths, and relayer integration. Complete legal/compliance review for the operating jurisdictions and the savings/credit product.
- Set production multisig/role separation, key custody, monitoring, incident response, pause/unpause process, reserve reporting, and user support procedures.
- Deploy a limited pilot with explicit circle caps and sufficient operational reserve/top-up capacity. Verify contract IDs and configuration on a block explorer and through an independent script. Only then expand circle creation and limits.
- Publish source, build instructions, deployed WASM hash, asset configuration, admin roles, and user-facing terms. Keep a tested incident and migration plan.

## 10. Security and accounting invariants

The implementation must preserve these invariants:

1. A circle cannot pay out more than its funded balance plus an explicitly authorized contingency advance.
2. Each slot has exactly one member or a clearly recorded pool replacement; each payout is executed at most once.
3. Member payments, discounts, fees, penalties, pool advances, refunds, and loan balances reconcile in atomic USDC units.
4. A member's proposed installment schedule must fit assessed monthly capacity after combined obligations across overlapping circles; payout eligibility is derived rather than separately attested. A member cannot occupy multiple slots in one circle or join after cutoff. Reserve the full schedule by nominal calendar month; installments still count in their scheduled months after early payment. Arrears or any remaining month already above current reassessed capacity block new joins, without changing existing commitments. Allowed enrollment exits and mandatory circle cancellation release the corresponding reservations while preserving history and refund liabilities. Assessments permit new joins for at most 90 days from issuance; expiry does not cancel existing commitments.
5. A member cannot claim slot 1 until two circles have been fully paid. Slot 2 has no completed-circle restriction; all other enrollment checks still apply.
6. A revised credit attestation cannot rewrite an existing circle's terms.
7. Suspension follows two consecutive missed installment deadlines despite partial payments. Apply at most two 3% assessments per uncured episode, with none thereafter on converted old debt. The simple daily-fee base is frozen at the second missed deadline; fees accrue only for completed 24-hour periods after its payout date, stop on full cure, and never exceed 30 chargeable days.
8. The 90-day clock starts at the earliest uncured missed scheduled deadline and resets only on full cure, including a full payment exactly at day 90 before conversion. Count each obligation once; 4% simple interest uses started 30-day periods with principal measured at day 90 and subsequent period starts. Retain a started period's charge after midperiod principal repayment. Penalties, daily fees, and interest round cumulatively down in atomic units with fractional carry and never compound.
9. Pre-payout default refunds are fixed at day 90 from actual-member-payment credit less unpaid service fees already due and unpaid penalties/daily fees once, excluding pool-funded discounts and advances. Post-payout default has no pre-payout refund; recognize its whole remaining scheduled member contribution principal at day 90, preserving discounts and keeping unpaid fees/charges separately accounted for. Later funding of already-counted obligations does not increase debt.
10. Protected payout, reward, refund, and debt-recovery liabilities cannot be withdrawn as protocol surplus.
11. No reserve buffer is required, but a 48-hour funding window never authorizes an underfunded group settlement. Payouts and queued default refunds in a shared-deadline group rank equally and wait until the whole group is funded. Keep unpaid liabilities, original nominal dates, and actual settlement times separately.
12. Cure cannot execute a slot payout twice or duplicate a settled refund. Keeper and administrator fallback calls enforce the same financial checks; delayed execution does not shift liability clocks.
13. Formal day-90 default forgoes future unpaid service fees with stored due times strictly after its scheduled cutoff, for both pre-payout and post-payout cases. Fees already due remain owed; waived fees create no debt, interest, fictional pool fee income, or payout-funding deficit. Full cure exactly at day 90 prevents that episode's default waiver.
14. Before conversion, repay overdue installments oldest first with proportional contribution/fee allocation, then penalties/daily fees oldest due. After conversion, repay contribution principal first, then all retained charges and incurred interest oldest due across categories. Principal-first payment preserves incurred charges and reduces only later interest-period bases; no balance is forgiven, capitalized, collected twice, or freed from its payout backing by allocation alone.
15. A queued default refund remains settleable without a future circle or normal payout group. Standalone refund-only groups snapshot all currently eligible unassigned claims, preserve fixed amounts and existing assignments, exclude protected/committed cash, and wait for full group funding. Keeper/admin settlement needs no extra 48-hour wait and never changes ordinary circle payout dates.

## 11. Decisions to finalize before implementation

The user accepted [decision 0020](decisions/0020-deadline-funding-default-policy.md)
and refined it in [decision 0021](decisions/0021-payment-allocation-charge-boundaries.md).
The latter confirms proportional partial installments, cumulative charge
rounding/carry, completed 24-hour daily-fee periods, exact day-90 cure priority,
a maximum of two 3% assessments per uncured episode, day-90/period-start principal
snapshots, retained started-period interest, day-90 pre-payout refunds with unpaid
due service fees only, and equally ranked fully funded deadline groups.
The user's $150 clarification also fixes post-payout contribution principal:
recognize the whole remaining member-funded contribution obligation at day 90,
with fees/charges separate and no duplicated later advance.
In [decision 0022](decisions/0022-foregone-service-fees-after-default.md), the user
also confirmed that unpaid service fees scheduled after formal day-90 default
are foregone, closing the later-service-fee recognition/interest question for
the current lifecycle. Fees already due, contribution principal, and the agreed
loan interest remain unchanged.
In [decision 0023](decisions/0023-charge-loan-repayment-allocation.md), the user
confirmed the pre-conversion installment-first and post-conversion
contribution-principal-first repayment order, followed by oldest-due charges.
The charge/loan repayment-allocation question is resolved.
In [decision 0024](decisions/0024-standalone-refund-only-funding-groups.md), the
user confirmed standalone refund-only funding groups when no subsequent normal
payout group is available. Those groups use fixed eligible/unassigned claim
snapshots and immediate shortfall reporting, with full funding before settlement
and no additional 48-hour wait. Existing blocked-group assignments and protected
cash remain intact. The no-future-group refund-route question is resolved.
These are policy confirmations, not implementation. Earlier role, assessment,
capacity, enrollment, calendar, and protected-refund rules remain in force.
Phase 07 supersedes the historical payment boundary with cumulative partial
payments through the deadline inclusive. Phases 08–13 implement arrears,
funding, payouts, formal default, loans and fixed refund funding groups.
Formal-default payout restoration remains unavailable; an exact-day-90 full
cure prevents conversion. See status for verification and release limits.

The lifecycle-policy questions tracked in decisions 0020–0024 are now resolved
for the confirmed scope. This closes that policy backlog, not the implementation,
runtime verification, security review, or deployment milestones.

Proportional component rounding/reconciliation, batch limits, group membership
snapshots, retry identities, and complete aggregate reporting are implementation
work; they confer no discretion to change the selected economic outcomes.
Extra caller permissions, outgoing emergency pause powers, keeper rewards,
post-settlement recovery, withdrawals/surplus, and fee sponsorship can remain
unavailable. Any such feature needs its own explicit policy before enablement;
it is not a prerequisite to recording these confirmed choices or developing
unaffected basic lifecycle paths.

Record decisions in versioned protocol parameters and user-facing terms before deployment. Changes to circle economics should only apply to circles created after the change.

## 12. Official references

- [OpenZeppelin Stellar Contracts](https://docs.openzeppelin.com/stellar-contracts)
- [OpenZeppelin Stellar Fee Abstraction](https://docs.openzeppelin.com/stellar-contracts/fee-abstraction)
- [OpenZeppelin Stellar Access Control](https://docs.openzeppelin.com/stellar-contracts/access/access-control)
- [OpenZeppelin Stellar Pausable](https://docs.openzeppelin.com/stellar-contracts/utils/pausable)
- [Stellar CLI installation](https://developers.stellar.org/docs/tools/cli/install-cli)
- [Stellar contract lifecycle](https://developers.stellar.org/docs/learn/fundamentals/contract-development/contract-lifecycle)
- [Stellar contract deployment guide](https://developers.stellar.org/docs/tools/cli/cookbook/upload-deploy)
- [Circle USDC on Stellar](https://www.circle.com/multi-chain-usdc/stellar)

Check these official references again when setting up the repository because CLI commands, library versions, network parameters, and asset contract addresses can change.
