# 0018: Confirmed deadline funding, cure, and default policies

Date: 2026-11-05 (Africa/Nairobi)

## User direction and scope

The user proposed six groups of lifecycle rules, requested a conflict review,
and then accepted the review's recommendations: "proceed with your
recommendations". This step records those accepted policies and identifies
details for which no choice had been recommended or confirmed. It does not
implement the financial lifecycle or authorize a transaction.

The main balance effects are recurring 3% assessments on unpaid scheduled
installments, full payment of accrued charges for cure rather than their
redistribution, suspension despite partial shortfalls, and started 30-day simple
loan interest. Payout and refund recovery guards preserve member credit without
duplicate benefits. Deadline-based funding requires no buffer but never permits
an underfunded payout or expenditure of protected enrollment refund cash.

## Files changed

- [Protocol plan](../ROSCA_PROTOCOL_PLAN.md): updated activation/funding,
  deadline equality, partial payments, penalties, cure/suspension, day-90 loans,
  refund queueing, payout restoration, interest rounding, and external execution
  policy. Preserved the current Phase 05 implementation boundary and narrowed
  the remaining decision list.
- [Agent instructions](../../AGENTS.md): aligned financial invariants and
  policy/implementation boundaries with the confirmed plan, and corrected its
  existing protocol-plan link to the file under `docs/`.
- [Status](../status.md): added the confirmed-policy milestone, retained the
  actual code capability boundary, and replaced resolved decision-table entries
  with the remaining specific gates.
- [Decision 0020](../decisions/0020-deadline-funding-default-policy.md) and
  [decision index](../decisions/README.md): recorded accepted recommendations,
  provenance, superseded directions, financial effects, and unresolved details.
- This evidence record and the [evidence index](README.md).

Prior numbered decision/evidence records remain historical. No contract source,
tests, dependencies, storage/public encodings, build scripts, or network
configuration changed.

## Sources and inspection

Read AGENTS.md, the protocol plan, status, record indexes, and the relevant
existing decisions. Two delegated documentation reviews distinguished accepted
recommendations from unresolved questions and checked cross-document consistency.
Those reviews are policy/source inspection, not runtime proof or a security
audit.

The official [Stellar contract execution model](https://developers.stellar.org/docs/learn/fundamentals/contract-development/contract-lifecycle#execution)
was retrieved through Stellar Raven during the preceding conflict review and
supports the need for transaction-triggered external execution. No new API,
dependency version, asset address, or network capability is asserted here;
no fresh network-state inspection was needed for this policy record.

## Actual validation and limitations

- Read the documentation changes against the accepted recommendations and
  checked the distinction between confirmed policy and unimplemented behavior.
- `git diff --check` completed successfully for the documentation changes.
- A local Markdown target-path inspection checked 132 links across the seven
  changed documents. It first identified the existing incorrect root-plan link
  in AGENTS.md; after correction, every checked local target path existed.
  This checks path existence only, not external URLs or fragment anchors.
- Git status and scoped diff inspection showed only the seven documentation
  files listed above; contract, dependency, and configuration paths had no diff.
- No tests were added or run. No build, simulation, deployment, signature,
  transfer, or other broadcast was performed. No runtime correctness, security
  audit, or release readiness is claimed.

## Remaining gates

See [plan section 11](../ROSCA_PROTOCOL_PLAN.md#11-decisions-to-finalize-before-implementation)
and [decision 0020](../decisions/0020-deadline-funding-default-policy.md).
Fine-grained partial-payment allocation, penalty/daily-charge rounding,
daily/conversion boundaries, interest principal/repayment timing, exact
default-refund deductions/timing, scarce-fund
priority and no-next-payout settlement, post-settlement recovery, and outgoing
execution/emergency authority remain explicit follow-up. None was silently
selected by this documentation step.
