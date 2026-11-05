# 0019: Payment allocation, charge boundaries, and equal funding groups

Date: 2026-11-05 (Africa/Nairobi)

## User direction and financial effects

The user selected proportional partial-payment allocation; cumulative rounding
down with fractional carry; completed 24-hour daily-fee periods; full-cure
priority exactly at day 90; a maximum of two 3% penalties per uncured episode;
retained full-period interest after midperiod principal repayment; day-90
pre-payout refunds deducting unpaid service fees already due; and equal ranking
of payouts and queued default refunds until their whole group is funded.

An asynchronous clarification resolved the post-payout payment credit basis:
"$150 principal; unpaid fees and charges remain separate (recommended)" for a
$180 payout and $34.20 paid ($30 contribution plus $4.20 service fee). Together
with the user's day-90 principal measurement, this recognizes the whole
remaining post-payout contribution principal then. Later pool cash funding of
those already-counted obligations does not add principal or another interest
clock. Preserve contractual discounts using remaining scheduled member-funded
contributions, rather than turning a pool subsidy into borrower debt.

The selected refund deduction rule leaves paid service fees in actual-member
cash credit and deducts only unpaid due service fees plus unpaid penalty/daily
charges once. Offset a fee receivable once; never leave the same amount in debt
after deducting it from a refund. Group funding may delay all assigned payouts
and refunds together; retain scheduled dates, liabilities, and actual settlement
times rather than pretending late funding arrived on time.

## Files changed

- [Protocol plan](../ROSCA_PROTOCOL_PLAN.md): current financial rules, invariant
  updates, the later-advance explanation, and the narrowed remaining decisions.
- [Agent instructions](../../AGENTS.md): synchronized financial invariants and
  the unchanged implementation boundary.
- [Status](../status.md): current confirmed policies, post-payout clarification,
  and the remaining limited financial details.
- [Decision 0021](../decisions/0021-payment-allocation-charge-boundaries.md) and
  [decision index](../decisions/README.md): provenance, confirmed rules,
  consequences of the clarification, superseded directions, and follow-up.
- This evidence record and the [evidence index](README.md).

Prior numbered records, including decision 0020 and evidence 0018, remain
historical and unchanged. Contract source, tests, dependencies, storage/public
encodings, build scripts, and network settings are unchanged.

## Sources and validation scope

Read AGENTS.md, the protocol plan, status, decision 0020, and the record indexes.
Delegated read-only policy checks compared the selected rules and financial
invariants, including the difference between gross cash, contribution principal,
discounts, fees, and later cash coverage. These are documentation inspections,
not runtime correctness checks or a security audit. No new SDK/API, asset,
network, or dependency claim required external research.

- `git diff --check` completed successfully for the documentation changes.
- A local Markdown inspection checked 140 target paths across the seven changed
  documents; all existed. This checks local path existence only, not external
  URLs or fragment anchors.
- Git status and scoped diff inspection showed only the seven documentation
  files listed above, with no contract/dependency/configuration diff.
- Re-read current policy passages for stale pending-formula and superseded-rule
  wording, and corrected the contribution-principal arithmetic and separate
  receivable wording identified in the delegated review.

No tests were added or run. No build, simulation, deployment, signature,
transfer, or other broadcast was performed. Policy confirmation changes no
current Phase 05 entry point: payments remain full and strictly before the
earliest unpaid deadline, and no outgoing/default/loan lifecycle is enabled.

## Remaining financial details

The exact repayment ordering among charges/loan components, recognition and
interest treatment of genuinely new obligations outside the day-90 loan, and
standalone refund settlement when no future payout group exists remain to be
specified. Later funding of already-counted post-payout contribution principal
does not reopen the new-obligation question. Additional emergency powers,
withdrawals, sponsorship, keeper rewards, and extra callers can remain disabled;
batching and atomic reconciliation are implementation work.
