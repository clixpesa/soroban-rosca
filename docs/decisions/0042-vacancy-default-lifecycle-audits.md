# 0042: Full-circle vacancy and default audit scenarios

Date: 2026-11-10 (Africa/Nairobi)
Status: implemented and verified locally

The user requested the missing whole-circle scenarios after identifying that
the original 18-case audit covered fully enrolled, on-time members only. Extend
that existing local harness and portable verifier, retaining its standard
release WASMs, mock USDC, synthetic identities and mocked authorization.
Production financial implementations, calendar rules and amounts are unchanged.

Add three representative six-month, 180-USDC, February 1, 2028 scenarios:

1. **Slot 1 vacant:** only slots 2–6 enroll. Activation snapshots one pool-owned
   position. The pool funds its original six 30-USDC base installments and
   recovers its 180-USDC payout internally. The five actual members retain their
   original schedules and payouts. No borrower, fee income or completion is
   fabricated for the vacancy.
2. **Pre-payout default:** all slots enroll. Slot 5 pays one 29.40-USDC installment
   and stops. Process default one second after the first missed deadline plus
   90 days, before slot 5's payout. Freeze its cash credit and charge offsets,
   replace remaining principal, settle its positive refund through the normal
   funding group, and redirect its payout to the pool. Continue all six rounds;
   the replaced member does not earn a completed-circle credit.
3. **Post-payout default:** all slots enroll. Slot 2 pays its first two 33-USDC
   installments, receives 180 USDC, then stops. After the inclusive day-90 cure
   boundary, recognize the remaining 120-USDC contribution principal once,
   retaining due fees/charges separately and waiving future unpaid service fees.
   The pool covers the remaining circle funding. After every round settles,
   repay principal first, then remaining charges including started-period loan
   interest; retry the charge payment and finalize member completion.

Each case records activation ownership, all group readiness and per-period
coverage components, final original obligations, default snapshots and retries,
refund assignment/settlement/retry, loan processing/repayment/retry where
applicable, and final member/circle/debt states. The independent checker derives
cash movements and expected fee/reward/default amounts from the original
schedule, checks original dates and completion eligibility, and rejects duplicate
transfers, new principal for already recognized coverage, unresolved final
liabilities and fake vacancy members. Internal pool recoveries are explicitly
distinguished from external member payouts.

`--suite all` is the default: 18 existing on-time cases plus these three cases.
`--suite on-time` retains the original coverage; `--suite adverse` isolates the
three additions. The additional cases use one duration/amount/cohort, rather
than claiming every default combination across the full payout grid. The prior
completed report remains immutable and keeps its original 18-case scope.

This does not implement formal-default entitlement restoration, extend TTL
coverage, fork public chain state, or authorize a public transaction. See
[evidence 0040](../evidence/0040-vacancy-default-lifecycle-audits.md).

The completed standard-release-WASM run passed all 21 scenarios and its portable
verifier. It contains 1,773 installments, 186 round settlements (184 external
member payouts and two internal pool recoveries), 186 payout retries and 5,167
activities. The complete native regression rerun also passed 47 tests with no
failures; its ignored WASM matrix was executed separately. The three added
cases retain zero terminal payout/refund/advance/fee-receivable balances, and the
post-payout loan's principal and interest clear before member completion.
