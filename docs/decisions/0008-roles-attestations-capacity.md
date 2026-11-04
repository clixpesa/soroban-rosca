# 0008: Separate administration, assessor-submitted claims, combined capacity

Date / status: 2026-11-04 / user-confirmed policy; implementation pending

Context and user requirement:
The user requested an interactive discussion to resolve roles, attestations,
and enrollment. Three questions were presented with recommended choice A for
each. The user replied: "nice proceed with recommened decisions for each."
This record captures those three choices without treating unanswered follow-up
parameters as approved.

Verified sources / versions / environment:
The user's explicit choices and the repository's protocol plan, status, and
Phase 04 decision 0007. This is a product-policy record; no new SDK/API claim,
dependency/version selection, external research, or network state is relied on.
The current implementation still has a constructor-fixed operator and no
administrator, assessor claims, enrolled members, or member-capacity ledger.

Decision:

1. A separate administrator appoints and removes operators, assessors, and
   guardians. Role changes must be auditable. Administrator handover requires
   the incoming administrator's acceptance; a proposed successor alone does
   not take control. This does not establish a multisignature requirement,
   withdrawal/upgrade power, exact role cardinality, or a full role matrix.
2. An authorized assessor submits a transaction containing minimal eligibility
   and capacity claims. This release uses assessor-authorized onchain submission
   rather than portable assessor-signed certificates carried by members or
   relayers. Bank/mobile-money assessment stays offchain; no raw documents,
   transaction history, identity records, or sensitive reasons may be included.
3. Members may join several simultaneous circles only if their combined
   scheduled contributions fit their assessed capacity. A $60 monthly limit
   cannot support overlapping $40 and $30 monthly obligations. Separate
   per-circle capacity checks are insufficient. The precise time bucket and
   reservation/release rules remain to be agreed before implementation.

Reason and tradeoff:
Separate administration permits role replacement without implicitly giving
the operator all governance powers. Acceptance-based handover requires the
incoming authority to participate. Assessor-submitted claims keep the initial
issuance route focused. Combined capacity prevents multiple individually
acceptable joins from exceeding the member's total sustainable contribution.

Effect on acceptance, privacy, custody or bounty evidence:
These decisions govern future administration and enrollment. Existing circle
amounts, schedules, fees, discounts, contributions, and payout/default rules
are unchanged. No account or signer has been appointed and no claim or
membership has been created. Claim updates must preserve existing circle
terms; this decision adds no assessor power to cancel or redirect an enrolled
member's payout or change their obligation to complete payment.

Unresolved gate / follow-up:

- Guardian/admin pause and resume permissions, affected operations, and the
  treatment of scheduled obligations during an emergency.
- Claim validity, sequence/replacement and replay policy, revocation, removal
  and replacement of assessors, and direct versus derived payout limits.
- The contribution-capacity time bucket, full-schedule reservations, treatment
  of early payments and arrears, release of capacity, and reduced capacity on
  a later assessment.
- Enrollment commitment/cancellation, underfilled-circle behavior, member
  consent, and objective fully-paid completion tracking for slot 1.
- Role cardinality/address separation and administrator handover lifecycle
  details. Multisignature, treasury withdrawals, and upgrades were not selected
  by accepting these three choices.

Contract code must not silently fill these policy gaps. Ask targeted follow-up
questions before implementing affected behavior. Current Testnet custody
remains as implemented in Phase 04; no migration is designed by this decision.

Supersedes (if applicable): the protocol plan's ambiguity over independent
versus combined contribution capacity and portable versus assessor-submitted
claim issuance. Decision 0007 remains the description of current runtime code;
the separate administrator is a confirmed future policy, not a claim that the
constructor-fixed operator has already been replaced.
