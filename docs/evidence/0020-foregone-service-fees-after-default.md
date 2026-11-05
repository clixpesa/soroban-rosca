# 0020: Foregone future unpaid service fees at formal default

Date: 2026-11-05 (Africa/Nairobi)

## User direction and financial effect

The user confirmed: "great lets treat future unpaid service fees as foregone
once formal default occurs at day 90". [Decision 0022](../decisions/0022-foregone-service-fees-after-default.md)
records the selected waiver and superseded policy.

Unpaid service fees with stored due timestamps strictly after the scheduled
day-90 default cutoff are foregone for pre-payout and post-payout defaults.
Fees already due at or before the cutoff remain owed. Earlier pool coverage or
suspension does not waive fees; full cure at the exact day-90 timestamp still
prevents formal default. Late processing cannot move the cutoff or collect
fees that should have been waived.

Foregone fees are not member debt, loan principal/interest, fictional pool fee
income, or payout-funding deficits. Contribution principal, discounts, accrued
charges, the agreed 4% simple interest, and capacity reservations remain intact.
Waived fees cease to be collectible/completion obligations without becoming
member-paid cash or automatic completion credit. The rule introduces no new
refund of already-collected fees and preserves existing refund policies.

## Files changed

- [Protocol plan](../ROSCA_PROTOCOL_PLAN.md): added section 5.5.1, aligned loan
  and completion wording and invariants, and closed the current lifecycle's
  later-service-fee question in the remaining-decision list.
- [Agent instructions](../../AGENTS.md): recorded the fixed default fee-waiver
  rule without granting discretionary administrator powers.
- [Status](../status.md): recorded the confirmation and removed the resolved
  "New obligations after conversion" item from the open table.
- [Decision 0022](../decisions/0022-foregone-service-fees-after-default.md) and
  [decision index](../decisions/README.md).
- This evidence record and the [evidence index](README.md).

Earlier numbered decision/evidence records remain historical and unchanged.
Contract source, tests, dependencies, storage/public encodings, build scripts,
network configuration, and deployment state are unchanged. Current Phase 05
code does not implement the default/loan/waiver lifecycle.

## Inspection and validation scope

Read AGENTS.md, the protocol plan, status, and record indexes before editing.
A delegated read-only policy check identified the cutoff, cure, delayed
processing, prepaid-fee, accounting, completion, and capacity consistency points.
This was documentation inspection, not runtime validation or a security audit.
No new platform/API, dependency, asset, or network claim required research.

- `git diff --check` completed successfully for the documentation changes.
- A local Markdown target-path inspection checked 150 links across the seven
  changed documents; all local target paths existed. This checks path existence
  only, not external URLs or fragment anchors.
- Git status and scoped diff inspection showed only the seven documentation
  files listed above, with no contract, dependency, or configuration diff.
- A final delegated read-only consistency check found no actionable contradiction
  across the plan, AGENTS.md, status, decision 0022, and this record.

No tests were added or run. No build, simulation, deployment, signature, transfer,
or other broadcast was performed.
