# 0026: Proposed Phase 07–16 implementation sequence

Date / status: 2026-11-07 (Africa/Nairobi) / planning analysis; sequence proposed

## Context and user requirement

The user asked to analyze the remaining implementation through Testnet testing,
split into phases starting at Phase 07. Phase 06 has activation and protected
enrollment refunds in source, with compilation/runtime verification pending.

## Verified sources / versions / environment

Read the protocol plan, current status, decisions 0020–0025, contract modules,
configuration and build inventories. Retrieved current official Stellar
documentation through Context7 for controlled-time testing, public Testnet
limitations, simulation and archival preparation. Links appear in the
[roadmap](../IMPLEMENTATION_ROADMAP.md). Dependency pins were not changed.

## Decision

Record a proposed sequence: 07 cumulative obligations/partial payments;
08 arrears/cure; 09 groups/coverage; 10 payouts/recovery; 11 formal default;
12 loans; 13 default refund settlement; 14 operations/preparation;
15 local verification/release candidate; 16 public Testnet testing.

This is an implementation-planning decision, not a user-confirmed financial
rule or authorization to execute those phases. Preserve all existing protocol
economics and role boundaries. Keep full controlled-time lifecycle evidence
separate from real-calendar Testnet smoke/soak evidence.

## Reason and tradeoff

The existing receipt-presence model must become cumulative obligation state
before partial payment, charges, completion and defaults can reconcile. Complete
group discovery and cash reservation must precede outgoing payout/default-refund
settlement. Separate default snapshots from loan and refund execution to bound
review while retaining their integration requirements.

## Effect on acceptance, privacy, custody or evidence

Documentation only. No contract behavior, storage, dependencies, configuration,
asset binding or authority changed. No secrets or personal assessment data were
requested. No build, test, simulation, security audit or transaction was performed.

## Unresolved gate / follow-up

The roadmap is pending implementation. Fix reproducible tracking of nonsecret
tool pins; verify Phase 06 and subsequent changes when verification is requested.
Keep unselected optional powers unavailable. Before live Testnet work, prepare
the concrete release manifest and obtain specific transaction authorization.

Supersedes: no financial-policy decision. Expands the unnumbered remaining-work
list in status into proposed delivery phases.
