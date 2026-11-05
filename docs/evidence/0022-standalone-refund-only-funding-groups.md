# 0022: Standalone refund-only funding groups

Date: 2026-11-05 (Africa/Nairobi)

## User direction and liability effect

The user approved the recommendation: "great proceed with the standalone
refund-only funding group". [Decision 0024](../decisions/0024-standalone-refund-only-funding-groups.md)
records the selected fallback route.

When no subsequent normal payout group is available, all currently eligible,
unassigned matured default refunds enter a deterministic fixed snapshot. Keep
their day-90 amounts, report the aggregate funding requirement/shortfall
immediately, and wait for full group funding before keeper/admin settlement.
This requires no new circle, payout date, or additional 48-hour waiting period.
It does not guarantee funding, change normal circle dates, or extinguish an
unfunded liability.

Existing blocked-group assignments remain intact. Later claims enter a later
group. Use only cash available for the new group, preserving protected enrollment
refund cash and prior allocations; no claim is assigned or paid twice. The
fallback does not change loan repayments, refund formulas, or caller privileges.

## Files changed in this step

- [Protocol plan](../ROSCA_PROTOCOL_PLAN.md): added section 4.1, aligned refund
  and funding rules/invariants, and closed the tracked no-future-group question.
- [Agent instructions](../../AGENTS.md): synchronized the standalone route and
  its funding, timing, assignment, and custody protections.
- [Status](../status.md): recorded the policy and closed the final item in the
  previously tracked lifecycle-policy list, preserving the implementation and
  validation boundary.
- [Decision 0024](../decisions/0024-standalone-refund-only-funding-groups.md) and
  [decision index](../decisions/README.md).
- This evidence record and the [evidence index](README.md).

The working tree already contained the preceding fee-waiver and repayment-order
documentation, including untracked decisions 0022–0023 and evidence 0020–0021.
Preserve that work and historical records. Contract source, tests, dependencies,
storage/public encodings, build scripts, network settings, and deployment state
are unchanged. Current Phase 05 code does not implement this refund route.

## Inspection and validation scope

Read AGENTS.md, the protocol plan, status, and the record inventories. A delegated
read-only policy check identified the fixed-claim, equal-group, protected-cash,
existing-assignment, timing, and current-capability consistency points. This is
documentation inspection, not a security audit or runtime proof. No new SDK/API,
asset, dependency, or network claim required external research.

- `git diff --check` completed successfully for the documentation changes.
- A local Markdown target-path inspection checked 169 links across the seven
  documents changed by this step; every local target path existed. This checks
  path existence only, not external URLs or fragment anchors.
- SHA-256 comparisons confirmed that preceding decisions 0022–0023 and evidence
  0020–0021 were unchanged from this step's starting state.
- Git status included both preceding uncommitted policy documentation and this
  step's additions. Scoped diff inspection showed no contract, dependency, or
  configuration changes.
- A final delegated read-only consistency check found no actionable contradiction
  across the plan, AGENTS.md, status, decision 0024, and this record.

No tests were added or run. No build, simulation, deployment, signature, transfer,
or other broadcast was performed.
