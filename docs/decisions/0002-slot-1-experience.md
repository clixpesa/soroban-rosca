# 0002: Unlock slot 1 after two fully paid circles

Date / status: 2026-10-31 / confirmed by the user

Context and user requirement:
AGENTS.md required two fully paid circles for slot 1. Protocol plan sections 2.5
and 10 instead required three completed circles for slots 1 and 2. The user was
asked which rule should govern implementation and answered:
"Follow AGENTS.md: slot 1 unlocks after two fully paid circles."

Verified sources / versions / environment:
The workspace AGENTS.md, protocol plan, and the user's explicit reply in this
development session. This record contains no member assessment data.

Decision:
Require at least two fully paid circles before a member may claim slot 1. There
is no completed-circle restriction on slot 2. All slots remain subject to the
other eligibility, capacity, suspension, uniqueness, and enrollment checks.
Late payment alone does not prevent a fully paid circle from counting.
Update sections 2.5 and 10 of the plan to match this confirmed rule.

Reason and tradeoff:
Resolve conflicting instructions before implementing enrollment. This changes
early-slot access relative to the previous plan; payout amounts and fee/reward
schedules are unchanged.

Effect on acceptance, privacy, custody or bounty evidence:
Future enrollment must enforce the slot-1 threshold from objective completed
obligations. No enrollment state or financial transaction exists in Phase 01.

Unresolved gate / follow-up:
Implement completion tracking and enrollment with attestation validation in a
later phase. No approval for other product-rule changes is implied.

Supersedes (if applicable): previous wording of plan section 2.5 and invariant 5.
