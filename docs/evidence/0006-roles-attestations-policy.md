# 0006: Confirmed role, attestation, and enrollment-capacity policy

Date: 2026-11-04 (Africa/Nairobi)

The user accepted all three recommended options presented during the policy
discussion. [Decision 0008](../decisions/0008-roles-attestations-capacity.md)
records the exact scope: separate administration with acceptance-based
handover, assessor-authorized onchain claims, and combined scheduled capacity
across overlapping circles. Follow-up parameters remain explicitly open.

## Files changed in this policy-record step

- `AGENTS.md`: keep role, claim, and combined-capacity guidance consistent.
- `docs/ROSCA_PROTOCOL_PLAN.md`: record the confirmed choices in enrollment,
  attestation, administration, invariants, and remaining decisions.
- `docs/status.md`: distinguish confirmed policy from current runtime behavior.
- `docs/decisions/0008-roles-attestations-capacity.md`: confirmation record.
- `docs/decisions/README.md`: decision index.
- `docs/evidence/0006-roles-attestations-policy.md`: this evidence record.
- `docs/evidence/README.md`: evidence index.

Phase 04 source and documentation changes already in the working tree were
preserved. This step does not claim those earlier changes as new policy work.

## Work and validation scope

Read the instructions, current plan, status, decision/evidence indexes, and
Phase 04 record before editing. Inspected the policy edits and ran
`git diff --check`; it exited 0.
No tests, builds, simulations, runtime checks, dependency updates, deployment,
transactions, or live network-state inspection were performed in this step.
No external technical documentation lookup was needed to record the user's
product choices; this work makes no new SDK compatibility claim.

No contract source, role assignment, claim record, enrollment, token balance,
or circle economics changed. Next questions concern pause authority/scope,
attestation validity/lifecycle, and enrollment-capacity details. They are
questions, not accepted defaults.
