# 0004: Pre-payout default credits actual member payments only

Date / status: 2026-10-31 / confirmed by the user

Context and user requirement:
During Phase 02 the user clarified that a reward is a discount on the installment:
the member pays only the discounted amount and receives no separate reward
payment. The contract's scheduled amounts already followed that rule.

The prior protocol plan sections 5.5 and 5.6 and AGENTS.md additionally included
earned pool-funded discounts when calculating a pre-payout default refund.
The user was asked explicitly whether credit after a $28.80 paid installment
should start at $28.80 or at $30 including the $1.20 pool subsidy. The user chose:
"$28.80 credit: actual payment only".

Verified sources / versions / environment:
The user's explicit clarification and choice in this session; protocol plan
sections 4, 5.5, 5.6, and invariant 9; AGENTS.md's pre-payout refund invariant.
This is a product decision, not an external SDK or asset claim.

Decision:
Before payout, calculate member credit from actual member-paid USDC contribution
cash only. Subtract applicable service fees, penalties, and daily fees once.
Exclude all pool-funded discount subsidies and advances from member-paid credit.
Refund the positive remainder, subject to the future refund settlement policy.
The member's normal payment remains the discounted scheduled amount.

For the $180 six-month slot-6 example, the member pays $28.80 and the pool funds
$1.20 of payout cash. After that payment, refund credit starts at $28.80 before
charges. The $1.20 subsidy creates neither member debt nor member refund credit.
An installment funded wholly by the pool adds no actual-member-payment credit.
There is no pre-payout refund path after the member has received their payout.

Reason and tradeoff:
This changes the refund basis relative to the prior plan: the pool retains the
discount-funded portion when taking over a defaulted slot. Payout amounts,
discount rates, and the member's scheduled payment remain unchanged.

Effect on acceptance, privacy, custody or bounty evidence:
Align the protocol plan and AGENTS.md with the explicit rule. Add a read-only
refund calculation that accepts actual paid contributions and deductible charges;
its output is not proof of payment, refund eligibility, or available reserve.
Excess charges are reported separately and do not automatically create a loan
or additional debt entry. No token transfer or member data is required.

Unresolved gate / follow-up:
Define which charges apply at each lifecycle transition, deduct charges settled
separately only once, and enforce actual installment payments from stored records.
Resolve refund settlement when reserve is insufficient, pause behavior, and
authorization before implementing any refund transfer.

Supersedes (if applicable): the earlier inclusion of earned pool-funded discounts
in plan sections 5.5 and 5.6 and AGENTS.md's pre-payout refund invariant.
