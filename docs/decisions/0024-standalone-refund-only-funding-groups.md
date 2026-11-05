# 0024: Standalone refund-only funding groups

Date / status: 2026-11-05 / user-confirmed policy; implementation pending

Context and user requirement:
Queued default refunds remain owed even when there is no subsequent circle
payout group to receive them. The user accepted the proposed standalone route:
"great proceed with the standalone refund-only funding group". This resolves
the remaining no-future-group refund question without requiring a new circle
or changing the established group-funding protections.

Verified sources / versions / environment:
The user's explicit acceptance and preceding recommendation, protocol plan
sections 4, 5.5 and 11, and decisions 0021–0023. This is a product/accounting
policy record; no new SDK/API, network, asset, or dependency claim requires
external research.

Decision:

1. **Standalone route.** When no subsequent normal payout group is available,
   create a refund-only funding group from a deterministic snapshot of all
   currently eligible, unassigned, matured default-refund claims. No new circle
   or scheduled circle payout date is required to settle these already-owed
   liabilities.
2. **Fixed claims and membership.** Preserve each refund's amount fixed at day
   90 under the existing cure, deduction, and eligibility rules. Freeze group
   membership before disbursement; later eligible claims enter a later group
   rather than continually enlarging one already being funded or processed.
   Group formation confers no discretion to select preferred recipients.
3. **Funding and timing.** Immediately report the group's aggregate cash
   requirement and shortfall. Every refund in that group waits until the whole
   group is funded. Once funded, the group becomes settleable without waiting
   for another circle, a new payout date, or an additional 48-hour period.
   The normal contribution-deadline-to-payout window is not a new waiting period
   for this standalone route. Funding delay retains the refund liabilities and
   their fixed amounts rather than cancelling or recalculating them.
4. **Protected cash.** Count only cash genuinely available to this group.
   Preserve protected enrollment exit/cancellation refund cash, other payout
   liabilities, and cash already committed to existing groups. Never allocate
   the same cash to two groups or treat the contract's total balance as free
   reserve.
5. **Existing assignments.** A refund already assigned to an older blocked
   payout group stays in that group. Do not extract or duplicate it in a
   refund-only group to evade the older group's full-funding requirement. Each
   claim has one current group assignment and can be settled only once, with
   retry-safe identity.
6. **Execution.** The external keeper or administrator fallback can trigger
   processing under the same eligibility, fixed-recipient, funding, backing,
   authorization, and retry guards. This authorizes no new permissionless
   caller model, discretionary redirection, or override of a funding gate.
   Bounded batches and snapshot/receipt mechanics are implementation work that
   must preserve the selected group outcome.
7. **Example and preserved scope.** Refunds of $40 and $60 require $100. With
   $70 of eligible available cash, report a $30 shortfall and keep both refunds
   pending. After the $30 top-up, both become payable. Ordinary circle payout
   dates and equal treatment within their normal funding groups are unchanged.
   This route concerns queued default refunds; already-backed enrollment
   exit/cancellation refunds retain their separate rules.

Reason and tradeoff:
An existing refund liability must not depend on new enrollment or future circle
creation. A standalone group supplies a settlement route while retaining full
group funding, equal treatment, fixed member credit, and protected-fund backing.
A fixed snapshot avoids a moving funding target, while preserving existing
assignments prevents the new route from bypassing an older blocked group.

Effect on acceptance, privacy, custody or bounty evidence:
This is a policy/documentation step. No refund entry point, token transfer,
contract source, storage/public encoding, dependency, network setting, or role
changes. Current Phase 05 still implements only its bounded enrollment and
full strictly-before-deadline payment scope, with no outgoing/default/loan
lifecycle. No tests, builds, simulations, signatures, deployments, broadcasts,
or runtime/security validation are claimed. Earlier numbered records and
the preceding uncommitted documentation are preserved.

Unresolved gate / follow-up:
Implement deterministic eligible-claim discovery, group snapshots and unique
assignments, exact cash reservation, aggregate shortfall reporting, bounded
settlement, and retry receipts in the later financial lifecycle. The current
no-future-group refund policy question is resolved. Optional extra powers and
financial features remain unavailable until separately authorized; this record
does not enable a live transaction.

Supersedes (if applicable):
The unresolved no-subsequent-payout-group refund route in prior plan/status and
decisions 0020–0023. Historical numbered records remain unchanged. Day-90 refund
amounts, protected enrollment refunds, original circle payout calendars, full
funding gates, and existing group assignments remain in force.
