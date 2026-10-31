# 0003: Exact installment allocation and separate cash/receivable accounting

Date / status: 2026-10-31 / user-confirmed allocation and fee rules;
implementation boundary recorded below

Context and user requirement:
The user requested Phase 02 with interactive resolution of unclear rules.
Phase 01 status identifies installment allocation and explicit accounting as the
next scope. The existing contract exposes full-circle terms only.

Verified sources / versions / environment:

- Protocol plan sections 2.2, 2.6, 4, 5.1, 5.5, and 5.6.
- The user selected "Earliest periods (recommended)" for component allocation.
- The user selected "Full installment remains owed (recommended)" for missed
  installments, including separate unpaid fees and recognition on cash receipt.
- SDK remains pinned to 28.0.0. Context7 returned official SDK documentation for
  contract types and environment-backed vectors; the installed pinned source is
  used to check API details. See the Phase 02 evidence record for validation.

Decision:
For a nonnegative total T split across N periods, every period gets T / N atomic
units; the first T % N periods each get one more unit. Apply this independently
to base, fee, and reward totals. Member pay-in is base + fee - reward. Apply this
allocation to already-determined charge totals distributed over remaining
installments; it does not choose interest accrual or rounding conventions.

The member continues to owe the full scheduled installment when covered by the
pool. Record the payout-funding advance and unpaid service fee as separate
receivables. For a $34.20 installment comprising $30 base and $4.20 fee, coverage
moves $30 of pool cash to payout funds and records $30 advance receivable plus
$4.20 unpaid fee. No $4.20 fee cash exists until collection. A discounted
installment's reward subsidy funds the payout but is not extra member debt.

Phase 02 implements schedule/funding views and a pure accounting kernel.
Cash is partitioned into payout, pool, reserved-reward, and reserved-refund
buckets; their sum equals accounted controlled cash. Receivables and cumulative
fee/reward counters stay outside that equality. Recovering an advance returns
cash to the pool without funding the same payout again. Reserve top-ups do not
create member contribution credit.

The kernel is arithmetic, without stored circles, token calls, or public
mutating contract entry points. It does not establish balances held by a token
contract. Lifecycle integration must combine authorization, a verified token,
unique installment records, actual atomic transfers, and persistence. A retry
must not apply a posting twice. Full-payment and pool-coverage quotes are
alternative paths, never simultaneous funding for the same installment.

Reason and tradeoff:
This implements the next accounting layer without selecting unresolved calendar,
attestation, role, default, or withdrawal policies. All current regular schedules
divide exactly: one percent of a $60 payout step is 6,000,000 atomic units, which
is divisible by 6, 10, and 12. The remainder rule matters for redistributed
charges and future indivisible totals.

Effect on acceptance, privacy, custody or bounty evidence:
The contract remains read-only. Funded cash and outstanding debt remain distinct.
No sensitive assessment data, signing material, or network transaction is needed.
Compilation alone cannot establish accounting correctness or release readiness.

Unresolved gate / follow-up:
Default-refund credit was subsequently clarified in [decision 0004](0004-actual-payment-refund-credit.md).
Resolve interest rounding, partial-payment allocation, deadline
and cure ordering, default/refund settlement, reserve policy, roles, and
attestations before affected lifecycle entry points. Tests still require an
explicit request; each network broadcast requires specific authorization.

Supersedes (if applicable): the installment-allocation gate in Phase 01;
no change to payout grid, slot rates, or full-circle economics.
