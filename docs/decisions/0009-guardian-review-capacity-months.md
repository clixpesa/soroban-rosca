# 0009: Guardian pause/resume, 90-day review, scheduled-month capacity

Date / status: 2026-11-04 / user-confirmed policy; implementation pending

Context and user requirement:
Following decision 0008, the user chose: "let the Guardian both pause and
resume. let assessments be reviewed every 90days. for 3. keep A."
The questions concerned new enrollment, claim validity for new joins, and
scheduled calendar-month versus rolling-window contribution capacity.

Verified sources / versions / environment:
The user's explicit choices, the preceding question definitions, the protocol
plan, current status, and decision 0008. This is a policy record, with no new
SDK/API, dependency, or live-network claim. The existing Phase 04 contract
still has no guardian, assessment, or member-enrollment implementation.

Decision:

1. The guardian may both pause and resume new enrollment. An administrator's
   separate approval is not required for the guardian to resume enrollment.
   Contributions, repayments, and reserve top-ups remain available during
   this enrollment pause, subject to their ordinary authorization and rules.
   This choice does not grant pause powers over outgoing payments or change
   circle deadlines, installments, or existing member obligations.
2. Assessments are reviewed every 90 days. In the context of the selected
   validity question, an assessment permits new joins for at most 90 days
   from issuance; a fresh review and authorized assessment submission is
   needed to extend that permission. There is no automatic renewal. Expiry
   prevents new joins but does not require renewal to complete existing
   circle commitments or independently cancel existing payout rights.
3. Combined contribution capacity is grouped by each round's scheduled
   calendar month, using its stored nominal year and month. Do not use the
   actual payout month or a rolling 30-day window. A nominal-February round
   whose payout falls on March 1 remains in February's capacity bucket;
   March's own scheduled round remains in March. Under the confirmed calendar,
   contribution deadlines also fall in the corresponding nominal month.

Reason and tradeoff:
The guardian can reverse an enrollment pause without waiting for a separate
authority. The 90-day review interval fixes when eligibility for new joins
must be refreshed. Scheduled-month grouping follows the recurring contribution
schedule and preserves February's obligation despite its shifted payout date.

Effect on acceptance, privacy, custody or bounty evidence:
These are future role and enrollment policies. No guardian was appointed,
assessment reviewed or submitted, member enrolled, or transaction executed.
Existing economics, payment obligations, and default rules are unchanged.
Assessment records remain minimal; bank/mobile-money statements and sensitive
assessment details stay offchain. This record does not establish automated
review jobs, payouts, contract pause calls, or runtime correctness.

Unresolved gate / follow-up:
Claim sequence/replacement, revocation and assessor-removal effects, direct
versus derived payout limits, capacity reservation/release and early-payment
treatment, arrears and reduced assessed capacity, enrollment cancellation and
underfilled-circle handling, and objective completion tracking remain open.
Outgoing-payment emergency controls and remaining role/handover details also
need separate decisions. Do not infer any of those policies from these choices.

Supersedes (if applicable): resolves the corresponding pause-authority,
assessment-validity, and capacity-time-bucket questions left open by decision
0008. That record remains historical; its three confirmed policy choices are
preserved. No runtime code or deployed-state migration is changed here.
