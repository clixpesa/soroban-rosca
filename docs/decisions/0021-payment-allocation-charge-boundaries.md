# 0021: Proportional payments, charge boundaries, and group funding

Date / status: 2026-11-05 / user-confirmed policy details and post-payout principal clarification; implementation pending

Context and user requirement:
After the explanation of the remaining decisions in decision 0020, the user
selected proportional partial payments, cumulative charge rounding, completed
24-hour daily-fee periods, cure priority at day 90, a two-assessment penalty cap,
interest principal snapshots, day-90 default refunds, and equal treatment of
payouts and queued default refunds within a funding group. The user also asked
for an explanation of later-advance interest timing and described post-payout
debt as the difference between payout and contributions. The latter formula
needed clarification against the earlier coverage-based debt model. The user
then explicitly selected "$150 principal; unpaid fees and charges remain separate
(recommended)" for a $180 payout and $34.20 paid ($30 contribution plus $4.20
service fee). That clarification is recorded below together with its day-90
recognition consequence; gross paid fees do not reduce contribution principal.

Verified sources / versions / environment:
The user's six responses on 2026-11-05; protocol plan sections 2.6, 4, 5, and 11;
decisions 0003, 0004, 0019, and 0020. These are product/accounting choices, not
SDK/API or network claims. No new external research, dependency version,
deployment configuration, or live-state inspection is needed for this record.

Decision:

1. **Proportional partial payments.** Allocate partial installment cash
   proportionally between the installment's stored contribution and service-fee
   components. For a $34.20 installment containing $30 contribution and $4.20
   service fee, a $17.10 payment credits $15 contribution and $2.10 service fee.
   Oldest overdue installments still receive payment before charges. Token-unit
   reconciliation must preserve each component's scheduled total; this choice
   does not create member credit for pool-funded discounts or coverage. Ordering
   among charge categories remains a separate detail.
2. **Penalty and daily-fee rounding.** Extend cumulative rounding down with
   fractional-atomic carry to the 3% penalty and 1% daily fee, alongside the
   previously selected loan-interest rule. Do not discard fractional units on
   each processing call. For the same economic payment/accrual history, changing
   call boundaries must not change the cumulative assessed charge. Preserve the
   existing earliest-period rule for scheduled installment components and
   already-determined totals distributed across periods.
3. **Completed days and the two-penalty cap.** A daily fee becomes due only
   after a completed 24-hour interval from the second missed installment's
   payout timestamp. Retain the frozen second-miss installment-arrears base,
   simple 1% rate, full-cure stopping condition, and maximum 30 chargeable days.
   Assess 3% no more than twice per uncured arrears episode: once after the first
   missed scheduled deadline and once after the second missed deadline. Retain
   the agreed aggregate unpaid overdue installment base, including embedded
   service fees and excluding prior charges. No third or later assessment is
   allowed in that episode, and old installment arrears do not keep attracting
   3% after loan conversion. Daily fees take over under their separate payout-
   anchored start; the cap does not move that start to a deadline or to day 60.
4. **Cure priority at day 90.** A full payment at exactly the scheduled day-90
   timestamp completes a cure before conversion. Process conversion only
   strictly afterward if the episode remains unresolved; processing delay does
   not shift its scheduled day-90 principal/accrual basis. Full cure still
   requires all overdue installments and required accrued charges, and cannot
   override unrelated eligibility, capacity, or other debt restrictions.
5. **Interest principal and retained monthly charges.** Measure the initial
   applicable principal at the day-90 timestamp. A started 30-day period retains
   its full simple 4% charge when principal is reduced during that period; the
   next period uses the remaining outstanding principal. For example, a period
   starting with $100 incurs $4; if principal falls to $20 during that period,
   the $4 remains due and the following period incurs $0.80, absent other
   principal changes. The example assumes a principal reduction and does not
   select how a gross repayment is allocated between principal and charges.
   Interest does not compound. Later coverage of contribution obligations already
   recognized at day 90 does not create new principal or a second interest clock,
   as explained below; no retroactive charge on genuinely new obligations is
   authorized.
6. **Pre-payout default refunds fixed at day 90.** For an unresolved default
   before the member has received a payout, fix refund credit and deductions at
   the scheduled day-90 point, subject to the exact-timestamp full-cure priority.
   Start with actual member-paid installment cash only. Deduct unpaid service
   fees already due, plus applicable unpaid penalties and daily fees, once.
   Already collected service fees remain part of that actual-payment credit and
   are not deducted again under this selection; future fees not yet due are not
   deductible. Retain a positive refund as a liability even if settlement is
   delayed; excess applicable charges create debt under the loan policy. This
   changes the earlier broader applicable-service-fee wording, without changing
   the separate fully protected enrollment exit/cancellation refund rules.
7. **Fully funded groups with equal ranking.** Treat payouts and queued
   default refunds assigned to the same deadline funding group equally. Wait
   until the whole group's cash requirements are funded before starting its
   outgoing settlement; do not choose a preferred circle or refund recipient
   when only part of the group can be funded. The target remains full payouts
   on the stored payout dates. If funding fails to arrive in time, retain
   liabilities, original nominal dates, and shortfall alerts. The administrator
   can retry processing once the group is sufficiently funded, with the same
   eligibility, backing, recipient, and retry guards as the scheduled executor.
   Funding the group does not permit spending protected enrollment refund cash,
   invent an additional 48-hour window, or guarantee on-time disbursement when
   funding was late.

Confirmed post-payout principal and explanation of later advances:

The user selected $150 remaining contribution principal for a $180 payout and
$34.20 paid ($30 contribution plus $4.20 service fee), with unpaid fees/charges
separate. This supersedes the gross-cash interpretation of $145.80: paid fees
do not reduce contribution principal. Combined with the selected day-90 principal
snapshot, payout minus paid contribution recognizes the whole remaining
post-payout contribution obligation at day 90, including future scheduled
contribution principal, rather than increasing that same principal again with
each later pool transfer. Keep contribution principal, unpaid fees, and charges
separately accounted for; the $150 itself is not silently increased by them.

Preserve promised discounts using the remaining stored member-funded
contribution schedule: total scheduled base minus scheduled rewards, less actual
member contribution cash credited, excluding service-fee cash. For a $180
six-month slot-5 member with five $29.40 payments, this is $176.40 minus $147,
leaving $29.40. Raw payout-minus-cash would give $33 and incorrectly turn the
$3.60 discount into debt. The subsidy reduces the contractual member obligation;
it is not fictional member-paid credit.

For example, a $150 contribution principal recorded at day 90 stays $150 when
the pool funds $30 of that already-counted circle obligation on day 105, absent
member repayment. It does not become $180 or gain another interest clock. This
answers the later-advance question for already-included post-payout contribution
principal. A genuinely new obligation outside the day-90 balance needs its own
recognition/interest policy, not automatic backdating. This post-payout
recognition choice does not turn pre-payout slot replacement or vacant positions
into whole-circle borrower loans.

Principal repayments credit their original scheduled contribution obligations,
oldest first, so subsequent collection cannot charge them again. Keep fee
obligations, nominal-month capacity reservations, and fully-paid completion
requirements separate. No contract implementation changes in this record.

Reason and tradeoff:
Proportional allocation preserves the relationship between actual contribution
cash and service fees during gradual payment. Cumulative fractional carry keeps
small payments and processing frequency from changing charges through rounding.
The two-assessment cap bounds penalties before daily fees; completed-day accrual
and exact day-90 cure priority remove timing ambiguity. Fixed interest-period
charges support the selected full-month convention. Equal funding-group
treatment avoids preference but can delay the whole group if any included cash
requirement remains unfunded.

Effect on acceptance, privacy, custody or bounty evidence:
This records financial policy for later implementation. It changes no contract
source, token balance, storage encoding, dependency, live role, or network
configuration. Phase 05 still implements only full installments strictly before
its earliest unpaid deadline and no outgoing/default/loan lifecycle. No tests,
builds, simulations, signatures, deployments, transfers, or runtime/security
validation are claimed. Core slot schedules, payout grid, protected enrollment
refunds, and privacy constraints remain in force.

Unresolved gate / follow-up:

- Recognition/interest treatment of genuinely new obligations outside the
  day-90 loan balance; later cash coverage of already-counted post-payout
  contribution principal does not create such an obligation.
- Ordering among charges and loan repayment components after oldest overdue
  installments, plus deterministic atomic-unit reconciliation of proportional
  component allocations.
- A settlement route for queued default refunds when no subsequent payout
  deadline exists, preserving the chosen equal-treatment group principle.
- Additional recovery following an already executed slot payout or refund needs
  an explicit reconciliation policy; no duplicate entitlement is authorized.
- Additional caller permissions, keeper incentives, outgoing-payment emergency
  authority, withdrawals/surplus, and fee sponsorship are optional features that
  remain unavailable unless separately authorized. Batching, retry identities,
  and aggregate reporting are implementation work, not new economic discretion.

Supersedes (if applicable):
Decision 0020's uncapped recurring-penalty direction is replaced by a maximum of
two assessments per uncured episode. This resolves its open proportional
allocation, penalty/daily rounding, daily-period, day-90 equality, interest-period
repayment effect, pre-payout refund finalization/service-fee scope, and scarce-
fund ranking questions. Historical decisions are retained unchanged. The confirmed
post-payout principal clarification replaces incremental recognition of that
same contribution principal with whole-remaining-principal recognition at day
90, preserving discounts and separate fees/charges. No current code capability
is expanded by this policy record.
