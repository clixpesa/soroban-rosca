# 0020: Deadline funding, partial payments, cure, and default policy

Date / status: 2026-11-05 / user-confirmed policy; contract implementation pending

Context and user requirement:
The user proposed deadline-based funding without a reserve buffer, partial and
late contributions, suspension/default and cure rules, queued refunds, loan
terms, and automated operations. The subsequent review identified conflicts
between the second missed monthly deadline and a day-60 fee start, a
zero-payment-only suspension trigger, and restoration of an already executed
payout. The user then instructed: "proceed with your recommendations". This
records the recommended choices accepted by that instruction; questions for
which the review only requested clarification remain open below.

Verified sources / versions / environment:
The user's proposals, the review, and the user's explicit acceptance on
2026-11-05; protocol plan sections 2.4–2.6, 4, 5, 6.2, and 11; decisions 0003,
0004, 0012–0014, and 0019. The official
[Stellar contract execution model](https://developers.stellar.org/docs/learn/fundamentals/contract-development/contract-lifecycle#execution)
was retrieved through Stellar Raven during the preceding review: contract
execution requires an invocation within a transaction. No new SDK API,
dependency version, network configuration, or live-state claim is introduced.

Decision:

1. **Activation and funding.** Finalize enrollment after cutoff for circles with
   zero, one, or two actual member vacancies, without requiring a reserve buffer
   or advance funding of their entire remaining lifetime. Three or more cutoff
   vacancies still require cancellation. Release only enrollment escrow whose
   refund liability has ended, preserving protected refunds and member economics.
   Funding and outgoing payment remain subject to actual cash backing.
2. **Deadline shortfalls.** Calculate aggregate cash deficits across circles
   sharing a contribution deadline, allowing the scheduled 48 hours before
   payout for top-ups. Update the shortfall after payments, recoveries, and
   top-ups; the initial report is not a permanently fixed amount. Include
   required vacancy funding, scheduled discounts, payout funding, and unfunded
   queued default refunds without counting the same obligation twice. Distinguish
   required cash from borrower debt and unpaid fee receivables. If funding is
   still insufficient at payout time, retain the liability, block the affected
   underfunded payout, and alert the administrator. The funding window is not a
   guarantee and does not authorize reduced payouts, changed nominal dates,
   cancellation for an otherwise eligible circle, or use of protected refunds.
3. **Partial and late payment.** Accept partial contributions through the exact
   deadline: `now <= contribution_deadline` is on time; late processing begins
   only when `now > contribution_deadline`. Retain named dates at 00:00 UTC and
   the confirmed February exceptions. Continue accepting payments after the
   deadline to clear arrears and charges. Apply payments to the oldest overdue
   scheduled installment balances before charges. Where the pool has already
   covered funding, recover the recorded advance rather than fund the payout
   again; collect the separate fee receivable only on actual receipt.
4. **Recurring penalty.** At each applicable missed scheduled deadline, assess
   3% on the then-unpaid scheduled member installment balances, including their
   embedded service-fee component. Exclude previously assessed penalties, daily
   fees, and interest from the base. Partial payments reduce the unpaid balance;
   neither a retry nor delayed processing creates a second assessment for the
   same deadline.
5. **Suspension and daily fees.** Suspend after two consecutive deadlines with
   unpaid installment balances, including partial-payment shortfalls. A token
   payment does not avoid suspension while balances remain unpaid. Freeze the
   simple 1% daily-fee base at the second missed deadline, start daily fees after
   that round's payout timestamp, stop them on full cure, and cap accrual at
   30 chargeable days. Later advances do not increase the frozen base. The second
   monthly miss is roughly 28–31 days after the first, rather than day 60 from
   that first miss; the capped fee period need not end at day-90 conversion.
6. **Cure and the 90-day episode.** Anchor the 90-day clock to the earliest
   uncured missed scheduled deadline in the enrollment, not the transaction that
   eventually processes it. Partial payments reduce debt without resetting the
   clock. Clear all overdue installments and required accrued charges to cure,
   stop daily fees, and reset the episode; paying only its oldest installment
   does not cure other arrears. Full clearance replaces the earlier direction to
   redistribute cure charges across remaining installments. Charges still due
   after the final installment remain payable; circle completion does not itself
   start loan interest before the episode's day-90 conversion. Restoration does
   not override assessment validity, capacity, other arrears, or existing join
   restrictions. Completion credit requires all applicable obligations to be paid.
7. **Payout restoration.** Cure may restore the original slot payout entitlement
   only while that payout has not executed. A circle still being active is
   insufficient: the pool may already have received the redirected slot payout.
   No second payout or duplicate refund is authorized. An already executed pool
   payout or default refund requires explicit reconciliation before any further
   entitlement; that additional recovery policy is not selected here.
8. **Default refunds and excess charges.** Before member payout, retain actual
   member-paid contribution cash as the credit basis, excluding pool advances
   and discount subsidies. Deduct applicable service fees, penalties, and daily
   fees once, excluding charges already settled separately. Refund a positive
   remainder; excess applicable charges create debt under the loan policy,
   without automatically starting interest before the conversion point. A
   member who has already received their payout has debt and no pre-payout
   refund. Enrollment exit/cancellation refunds remain separate and include
   collected service fees under their existing protected-refund rules.
9. **Queued default refunds.** Record an unpaid default refund liability
   immediately once entitlement is established. Include its unfunded amount once
   in the next deadline deficit report and settle when funding is available.
   Queuing does not extinguish the liability, create available reserve, or permit
   spending cash already backing enrollment refunds.
10. **Loan periods and rounding.** Convert unresolved debt at the 90-day point
    to 4% simple interest using fixed 30-day periods from conversion. Each
    started period counts as a full period on its outstanding principal; do not
    add previous interest to principal. Later advances require their own accrual
    start and cannot attract retroactive interest. Use integer token units,
    retain fractional-atomic remainders, and apply a documented cumulative
    rounding-down rule. USDC remains seven-decimal; token precision alone does
    not decide rounding direction. Detailed principal snapshots, repayment
    effects, and later-advance timing remain specified as follow-up below.
11. **Execution.** Use an external scheduled keeper to submit contract calls,
    with administrator manual fallback. Both automated and manual calls must
    enforce identical timing, recipient, funding, authorization, and idempotency
    rules. Delayed execution must not move charge/default clocks. Offchain
    monitoring delivers alerts; the contract neither wakes itself nor obtains
    top-up funds automatically. Manual intervention confers no economic override.

Reason and tradeoff:
The policy permits just-in-time reserve funding and gradual repayment without
pretending that a 48-hour window guarantees liquidity. Objective unpaid-balance
triggers prevent nominal payments from evading suspension. Explicit separation
of member debt, cash advances, fees, refunds, and payout recovery preserves exact
reconciliation and prevents a recovered installment or restored slot from being
paid twice. Full started-period interest is deliberately different from prorated
interest; its remaining mechanics need explicit specification before code.

Effect on acceptance, privacy, custody or bounty evidence:
This is a policy/documentation step, not a contract implementation or transaction
authorization. The current Phase 05 code still accepts only full installments
strictly before the earliest unpaid deadline and exposes no activation, outgoing
refund, payout, late/default, or loan lifecycle. No test, build, simulation,
deployment, token transfer, live role change, or runtime/security validation is
claimed. Dependencies, network inventories, privacy requirements, original circle
economics, and protected enrollment-refund rights remain unchanged.

Unresolved gate / follow-up:

- Allocation of scarce pool cash between circles, payouts, and queued default
  refunds; behavior and settlement when no next payout/deadline exists.
- Caller permissions for activation, deadline processing, payouts and refunds;
  outgoing-payment pause/resume authority and scope; keeper incentives and
  bounded processing that preserves complete aggregate shortfall reporting.
- Allocation within a partially paid installment's base/fee components and
  within charges/loan repayments, beyond oldest overdue installments first.
  Fractional-atomic rounding/carry for 3% penalties and 1% daily fees also remains
  to be specified; the selected loan-interest rule does not silently extend to
  those charge calculations.
- Exact chargeable-day intervals and boundary equality for daily accrual, exact
  day-90 payment/conversion ordering, and cross-circle suspension/restoration
  interactions beyond existing new-join restrictions.
- The lifecycle event at which default refund entitlement crystallizes, and
  any reconciliation/recovery policy after a pool payout or default refund has
  already settled.
- Exact principal snapshots for full started interest periods, consequences of
  principal repayments within a period, later-advance accrual timing, and final
  fractional-remainder treatment under cumulative rounding down.
- Applicable service-fee deductions at each default transition; no authority to
  deduct all future scheduled service fees is inferred.
- Surplus withdrawal/floor rules, fee sponsorship, contract implementation,
  runtime verification, and Testnet lifecycle work remain separate milestones.

Supersedes (if applicable):
The unresolved activation buffer, deadline equality, partial-payment permission,
penalty recurrence, suspension trigger, day-90 anchor, partial-month convention,
and interest-rounding direction in prior plan/status records and decisions 0003,
0004, 0012, and 0019; the earlier redistribution of cure charges across remaining
installments. Historical records and the bounded Phase 05 implementation evidence
remain unchanged. Prior calendar rules, member economics, three-vacancy mandatory
cancellation, capacity reservations, role arrangement, and actual-payment-only
refund basis remain in force.
