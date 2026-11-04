# 0012: Enrollment exits, pool-funded vacancies, and pre-cutoff refunds

Date / status: 2026-11-04 / user-confirmed directions; timing and activation details pending

Context and user requirement:
The user specified that a member may leave 48 hours before cutoff, a circle
may continue with two missing members, more than two missing members permits
cancellation under option A, and collections may begin after the start date
while enrollment continues. The user then clarified: "Empty slots are funded
from the contigency pool, just like defaults are funded. Collected contributions
before cut of are refunded."

Verified sources / versions / environment:
The user's two responses, their preceding questions, plan section 2.5.1, and
the existing pool-replacement and actual-payment accounting rules. No new
SDK/API, dependency, live-network, or runtime claim is made.

Decision:

1. Voluntary exit ends 48 hours before join cutoff. The proposed timestamp is
   `join_cutoff - 172,800 seconds`; whether equality is accepted remains open.
   The join cutoff itself is unchanged.
2. A circle may continue with up to two vacant slots, funded by the contingency
   pool using pool-owned positions whose slot payouts return to the pool.
   Preserve the original slot capacity, rounds, dates, payout amount, and
   enrolled members' installments. Separately track pool funding and payout
   recovery. A vacant slot has no borrower: do not create member debt, penalties,
   loans, refund credit, or fictitious collected service fees for it.
3. With more than two missing members, an enrolled member or operator may
   finalize cancellation after cutoff, release the cancelled circle's capacity
   reservations, and retain its historical record and dates. The user's "can"
   permits cancellation; it does not yet require automatic/mandatory cancellation
   or establish any discretion to continue beyond the two-vacancy threshold.
4. Contributions may begin after the circle start while enrollment continues.
   The working interpretation is the cohort date, not the earlier opening;
   the exact timestamp boundary remains to be confirmed. Final enrollment
   closure or full enrollment is not a prerequisite for these early collections.
5. An allowed enrollment exit or circle cancellation refunds actual member-paid
   USDC collected before cutoff, including collected installment service fees,
   without a selected cancellation deduction. Exclude pool-funded discounts,
   advances, and vacant-slot funding. This is separate from default refunds,
   which retain their applicable-charge rules. Refundable collections, including
   fees, must remain fully backed and separately accounted for rather than
   available reserve or surplus until the refund liability ends.

Reason and tradeoff:
The pool can support limited vacancies without changing existing members'
economics. Earlier collections overlap enrollment and permitted exits, so they
create protected refund liabilities before enrollment outcomes are final.

Effect on acceptance, privacy, custody or bounty evidence:
This records future financial policy; it does not fund a slot, collect money,
refund a member, cancel a circle, or alter current contract code. Pool funding
does not authorize an underfunded payout or promise unlimited reserve liquidity.
Capacity release and token refund settlement remain distinct accounting actions.

Unresolved gate / follow-up:
Confirm exact exit equality, cohort-start payment boundary, and informed consent
for joins during the final 48 hours when voluntary exit is closed. Define vacancy
reserve/liquidity gates, final activation/cancellation rules, and mandatory versus
permitted cancellation above two vacancies. No automatic cohort rollover, late
joining, or reduced payout economics is selected. Claim lifecycle, arrears,
reassessment effects, and remaining role controls remain separate open work.

Supersedes (if applicable): resolves the main exit, vacancy funding, early
collection, and refund directions left open in decision 0011. Earlier records
remain historical. Current Phase 04 runtime and deployment state are unchanged.
