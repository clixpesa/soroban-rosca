# 0015: Four logical roles across three accounts

Date / status: 2026-11-04 / user-confirmed initial arrangement; implementation pending

Context and user requirement:
The user proposed combining administrator and operator while keeping the
assessor and guardian separate. After an explanation of each role and the
three-account mapping, the user confirmed: "lets proceed with my proposed
arrangement."

Verified sources / versions / environment:
The user's proposal/confirmation, the preceding role explanation, protocol plan
section 6, and decisions 0008–0014. This is a product-policy record; no new
SDK/API, dependency, live-network, or runtime claim is made.

Decision:
Use the following initial mapping, with one holder for each logical role:

| Account | Roles |
| --- | --- |
| Account 1 | Administrator and operator |
| Account 2 | Assessor |
| Account 3 | Guardian |

The three account identities are distinct. Administrator/operator sharing is
explicitly permitted and selected; assessor and guardian remain separate from
that account and each other. These labels are policy placeholders, not live
addresses, created accounts, or assigned signers.

The administrator manages role appointments/removals. Administrator handover
retains the previously confirmed incoming acceptance requirement. The operator
creates circles/successors, tops up the reserve, and may finalize required
cancellations. The assessor submits minimal monthly-capacity claims after
offchain review; the contract derives affordable payout eligibility. The guardian
pauses and resumes new enrollment, preserving existing payment/allowed exit and
refund paths. Role assignment alone adds no withdrawal, payout-redirection,
economic-change, or upgrade permission.

Reason and tradeoff:
The user's arrangement combines role management and daily circle operations
in one account while retaining separate assessment and enrollment pause controls.
The administrator still appoints/removes the assessor and guardian; their distinct
accounts do not remove that agreed role-management authority.

Effect on acceptance, privacy, custody or bounty evidence:
This changes the proposed role/account mapping only. No contract source,
financial rule, liability, circle record, role assignment, or token balance was
changed. Current Phase 04 code still has its constructor-fixed operator.

Unresolved gate / follow-up:
The preceding questions on individual assessment revocation authority and one
current assessment versus multiple usable assessments remain unanswered. This
confirmation does not select them, role-rotation/handover cancellation or expiry,
multisignature rules, extra role holders, treasury withdrawals, or upgrades.
Continue to distinguish future policy from current runtime code.

Supersedes (if applicable): decision 0008's separate administrator/operator
account direction, and later notes treating initial role cardinality/address
separation as wholly unresolved. Auditable role management, incoming-admin
acceptance, and all other confirmed policies remain in force. No deployment
or storage migration is performed or authorized here.
