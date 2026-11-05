# 0022: Future unpaid service fees are foregone at formal default

Date / status: 2026-11-05 / user-confirmed policy; implementation pending

Context and user requirement:
The remaining post-conversion question concerned scheduled service fees that
would become due after day 90, outside the already-recorded contribution
principal. After reviewing the distinction between those future fees and fees
already due, the user confirmed: "great lets treat future unpaid service fees
as foregone once formal default occurs at day 90".

Verified sources / versions / environment:
The user's explicit confirmation, the preceding recommendation, protocol plan
sections 5.4–5.5 and 11, and decision 0021. This is a financial-policy record;
no new SDK/API, asset, network, or dependency claim requires external research.

Decision:

1. **Scheduled cutoff.** If an arrears episode remains uncured at its scheduled
   day-90 default boundary, forgo the unpaid portion of service fees whose
   scheduled due timestamps are strictly after that boundary. Apply this rule
   to both pre-payout and post-payout formal defaults. Fees already due at or
   before the boundary remain payable under their existing accounting rules.
2. **Cure and processing.** Preserve full-cure priority at exactly day 90.
   Finalize formal default only afterward if the episode remained unresolved;
   a timely cure does not trigger the waiver. Earlier temporary pool coverage
   or suspension does not waive fees during the cure window. Delayed processing
   uses the scheduled day-90 cutoff, not the transaction's execution date.
3. **Foregone income.** A waived future fee is no longer a member obligation,
   fee receivable, loan principal, or interest-bearing amount. Do not record a
   fictional service-fee payment from the pool to itself, collected fee income,
   or a payout-funding deficit for that waived fee. Preserve auditable scheduled
   terms and waiver history rather than treating the amount as collected cash.
4. **Principal and existing charges.** Preserve post-payout remaining
   contribution principal and its agreed 4% simple loan interest. Preserve
   unpaid fees already due, applicable penalties/daily fees, and the existing
   pre-payout refund deductions, without counting any charge twice. Later pool
   funding of contribution obligations already in the day-90 principal still
   creates neither additional principal nor another interest clock.
5. **Limited waiver.** Only future unpaid service fees are foregone. This
   decision creates no new refund of fees already collected and does not alter
   the separately agreed enrollment or default refund rules. For a later
   installment containing $30 contribution and an unpaid $4.20 service fee,
   the pool funds the $30 and the protocol forgoes the $4.20.
6. **Other obligations and records.** Preserve contribution schedules,
   discounts, payout/refund backing, capacity reservations, and participation
   history. Completion must exclude waived future fees from the member's
   outstanding obligations while still requiring all remaining applicable
   obligations to be paid; the waiver does not itself grant completion credit.

Reason and tradeoff:
After formal default, pool takeover and the agreed debt/refund lifecycle replace
future installment service-fee collection. The protocol forgoes that expected
income while retaining contribution recovery and charges already due. A fixed
scheduled cutoff prevents processing delays from changing the waived amount.

Effect on acceptance, privacy, custody or bounty evidence:
This is a documentation/policy step. No contract source, storage encoding,
dependency, token balance, network setting, or role changes. No tests, builds,
simulations, signatures, transfers, deployment, or runtime/security validation
are claimed. The Phase 05 implementation boundary remains unchanged.

Unresolved gate / follow-up:
Implement the waiver with persistent identity and exact receivable reconciliation
in the later default lifecycle. The current later-scheduled-service-fee question
is resolved; hypothetical new fees or other new financial products are not
authorized. Charge/loan repayment allocation and standalone default-refund
settlement without a future payout group remain separate decisions.

Supersedes (if applicable):
The direction preserving future scheduled service-fee obligations after formal
default in the plan and decision 0021, and its unresolved treatment of those
later-due fees. Historical numbered records remain unchanged. Existing due fees,
loan principal/interest, cutoff/cure priority, and all other economic protections
remain in force.
