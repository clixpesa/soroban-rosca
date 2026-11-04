# 0010: Retain existing assessments after assessor removal; derive payout eligibility

Date / status: 2026-11-04 / user-confirmed policy; implementation pending

Context and user requirement:
The user selected "1B" for assessor removal, then "2: B" and clarified that
the attestation informs how much a member can pay monthly, which in turn
informs their payout amount. The user requested an explanation of question 3
on early payments; no option for that question has been accepted.

Verified sources / versions / environment:
The user's response, the preceding question definitions, the current protocol
plan, and decisions 0008–0009. Source inspection of the existing rules and
schedule modules confirms the established member installment uses base plus
fee minus reward. No new SDK/API, dependency, or live-network claim is made.

Decision:

1. Removing an assessor prevents further issuance by that assessor but leaves
   assessments issued while authorized usable for new joins until their recorded
   expiry unless individually revoked, subject to other validity checks. Role
   removal alone must not invalidate those assessments. Future implementation
   must preserve authorization-at-issuance provenance rather than require the
   issuer to retain its role at every join. Removal does not extend an expiry
   or restore an individually revoked claim; revocation authority is still open.
2. The assessor supplies sustainable monthly contribution capacity. Do not add
   independent assessor-set payout caps for 6-, 10-, or 12-month circles.
   Derive affordable payout eligibility from the requested duration and actual
   slot installments, including fees/discounts, and capacity remaining after
   other circle commitments in each scheduled month. Preserve the payout grid,
   slot-1 completion rule, status/validity checks, and unique membership rules.

Reason and tradeoff:
Administrative assessor replacement need not force immediate reassessment of
all members. Individual claim revocation remains a separate mechanism. Deriving
payout eligibility keeps the financial capacity claim focused on what a member
can sustainably contribute monthly rather than adding independent payout caps.

Effect on acceptance, privacy, custody or bounty evidence:
This changes future eligibility policy, not existing circle economics or member
balances. It grants no power to redirect payouts or forgive payment obligations.
The clarification about monthly capacity selects how financial eligibility is
derived; it does not discard the existing minimal status, issuer, validity, and
version metadata needed to establish an authorized assessment. Raw assessment
documents remain offchain.

Unresolved gate / follow-up:
Early-payment capacity reservation/release remains undecided. In particular,
paying one installment cannot establish affordability for all other overlapping
months. Also finalize individual revocation authority, claim replacement/version
rules, arrears and lower reassessed capacity, enrollment cancellation/underfilling,
and remaining role controls before affected implementation. No code, tests,
claims, enrollments, role assignments, or transactions were created by this step.

Supersedes (if applicable): resolves assessor-removal and independent-versus-
derived payout-cap questions left open in decisions 0008–0009. Historical
records remain unchanged. The current Phase 04 runtime remains in place.
