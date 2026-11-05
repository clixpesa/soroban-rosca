# 0023: Principal-first loan repayment and oldest-due charges

Date / status: 2026-11-05 / user-confirmed policy; implementation pending

Context and user requirement:
The remaining repayment-allocation question was how a payment too small to clear
all balances should reduce installments, contribution principal, fees, penalties,
daily fees, and loan interest. The user accepted the proposed order: "lets use
the recommended order." This record fixes that order without changing the
previously agreed proportional installment allocation or default fee waiver.

Verified sources / versions / environment:
The user's explicit acceptance and preceding recommendation, protocol plan
sections 5.1, 5.4–5.5 and 11, and decisions 0021–0022. This is a product/accounting
policy record; no new SDK/API, network, asset, or dependency claim requires
external research.

Decision:

1. **Before conversion.** Apply payment to overdue installments in oldest-due
   order. Preserve each installment's proportional contribution/service-fee
   split, including partial payments. Once overdue installments are cleared,
   apply remaining payment to assessed penalties and accrued daily fees in
   oldest-due order. Full cure still requires all overdue installments and
   applicable charges, with the existing exact-day-90 cure priority.
2. **After conversion.** Apply repayment to remaining contribution principal
   first, crediting the corresponding original contribution obligations oldest
   first. Then settle retained unpaid service fees, penalties, daily fees, and
   loan interest in oldest-due order across those categories. The category list
   is not a fixed category-priority sequence. If no contribution principal is
   owed, proceed to actual remaining balances; this rule does not invent a
   contribution loan for a pre-payout default.
3. **Interest effect.** Principal repayment reduces the balance used for the
   next scheduled 4% interest period. The current started period's charge
   remains incurred in full under the existing monthly convention. Unpaid
   interest, service fees, penalties, and daily fees remain separate receivables;
   none is capitalized into contribution principal or forgiven by this order.
4. **Example.** With $150 contribution principal, $6 current-period interest,
   and $14 retained fees/other charges, allocate a $50 repayment entirely to
   contribution principal. The remaining balances are $100 principal and $20
   charges, totaling $120. With no further principal changes before the next
   period starts, that period incurs $4 interest. The existing $6 interest is
   still owed until a later payment reaches that charge.
5. **Reconciliation and backing.** Principal payments must credit the original
   contribution obligations once. Recover an actual pool advance where one
   exists; preserve backing for still-unfunded future circle liabilities where
   the recorded principal preceded pool funding. Do not treat the same receipt
   as both a recovered advance and fresh funding, or collect a settled original
   obligation again. Allocation applies within the identified enrollment/loan;
   it does not authorize an arbitrary sweep of another circle's obligations.
6. **Remaining obligations and boundaries.** Clearing contribution principal
   alone does not establish fully paid completion or restore membership while
   required charges remain unpaid. Preserve assessment, capacity, and other
   debt checks. Exclude future service fees waived by decision 0022 completely;
   the repayment order neither revives them nor grants additional waivers.
   Use the scheduled conversion/cure boundary and original due times, rather
   than delayed processing time, to determine the applicable stage and age.
   Deterministic handling of equal due times is implementation work and grants
   no discretionary operator priority.

Reason and tradeoff:
Contribution-principal priority restores contribution capital sooner and reduces
the next period's interest-bearing balance. Retained charges may be collected
later, but remain fully owed. Oldest-due charge settlement provides a consistent
order without changing the charge amounts, their separate accounting, or the
requirement to clear all applicable balances.

Effect on acceptance, privacy, custody or bounty evidence:
This is a policy/documentation step. No repayment entry point, token transfer,
contract source, public/storage encoding, dependency, network setting, or role
changes. Current Phase 05 still implements only full installments strictly
before the earliest unpaid deadline and no default/loan lifecycle. No tests,
builds, simulations, signatures, deployments, broadcasts, or runtime/security
validation are claimed. Decision 0022 and earlier historical records are
preserved unchanged.

Unresolved gate / follow-up:
Implement the allocation with authenticated receipt identity, atomic component
reconciliation, exact advance recovery/payout backing, and auditable allocations
in the later financial lifecycle. Charge/loan repayment allocation is now
resolved. Standalone default-refund settlement when no subsequent payout group
exists remains a separate decision; optional new powers/features remain
unavailable until separately authorized.

Supersedes (if applicable):
The open charge-category and loan-repayment allocation questions in decisions
0020–0022 and the prior plan/status. Earlier numbered records remain historical
and unchanged. Proportional pre-conversion installments, full started-period
interest, noncompounding, exact day-90 cure priority, future-fee waiver, capacity
reservations, and protected fund liabilities remain in force.
