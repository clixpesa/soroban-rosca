# 0021: Confirmed charge and loan repayment allocation

Date: 2026-11-05 (Africa/Nairobi)

## User confirmation and balance effect

After the repayment-allocation review, the user selected the recommendation:
"lets use the recommended order." [Decision 0023](../decisions/0023-charge-loan-repayment-allocation.md)
records the accepted ordering.

Before conversion, pay overdue installments oldest first, preserving each
installment's proportional contribution/service-fee split; then pay assessed
penalties and accrued daily fees oldest due. After conversion, pay remaining
contribution principal first and then retained due fees, penalties, daily fees,
and incurred loan interest oldest due across categories. Use economic due times,
not delayed processing dates. Same-time ordering remains deterministic
implementation work without administrator discretion.

Principal-first payment lowers subsequent interest-period bases while retaining
interest already incurred and all other real obligations. Waived fees remain
excluded. Payment must recover an actual advance or preserve backing for an
original not-yet-funded circle obligation without duplicate funding/collection.
No charge is forgiven or capitalized, and principal clearance alone cannot grant
completion or restoration while required balances remain unpaid.

## Files changed in this step

- [Protocol plan](../ROSCA_PROTOCOL_PLAN.md): distinguished pre/post-conversion
  repayment rules, added the accepted allocation and example, synchronized
  invariants, and closed the allocation decision.
- [Agent instructions](../../AGENTS.md): synchronized repayment priority and
  accounting protections.
- [Status](../status.md): recorded the confirmation and removed the resolved
  allocation row, retaining the no-future-group refund question.
- [Decision 0023](../decisions/0023-charge-loan-repayment-allocation.md) and
  [decision index](../decisions/README.md).
- This evidence record and the [evidence index](README.md).

The working tree already contained the preceding fee-waiver documentation and
untracked decision 0022/evidence 0020 when this step began. Preserve that work
and earlier numbered records; this step does not rewrite their history. Contract
source, tests, dependencies, storage encodings, build scripts, network settings,
and deployment state are unchanged. The current Phase 05 code still lacks the
late/default/loan repayment lifecycle described by this policy.

## Inspection and validation

Read current AGENTS.md, the protocol plan, status, and record inventories. A
delegated read-only policy inspection checked the pre-conversion proportional
split, post-conversion principal priority, chronological charge ordering, and
cash-backing/completion guards. This is documentation inspection, not a security
audit or runtime validation. No external API or dependency research was needed.

- `git diff --check` completed successfully for the documentation changes.
- A local Markdown target-path inspection checked 160 links across the seven
  documents changed by this step; all local target paths existed. This checks
  path existence only, not external URLs or fragment anchors.
- SHA-256 comparisons confirmed that the pre-existing decision 0022 and evidence
  0020 files were unchanged from this step's starting state.
- Git status included both the preceding uncommitted fee-waiver work and this
  step's additions. Scoped diff inspection showed no contract, dependency, or
  configuration changes.

No tests were added or run. No build, simulation, deployment, signature, token
transfer, or other broadcast was performed.
