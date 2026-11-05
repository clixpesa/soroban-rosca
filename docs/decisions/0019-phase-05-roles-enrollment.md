# 0019: Phase 05 roles, new-join gates, and bounded payments

Date / status: 2026-11-05 / user-confirmed policy; bounded Phase 05 implementation complete

Context and user requirement:
The user requested role rotation/handover, stored member enrollment, and
member-specific authorized token/accounting transitions. The protocol plan left
role lifecycle details, arrears/lower reassessed capacity, and contribution
deadline equality unresolved. The user selected all three recommended choices
presented for Phase 05. This record extends the earlier confirmed rules; it does
not infer approval from a default selection or elapsed time.

User-confirmed decisions:

1. Retain one combined administrator/operator through handover. The administrator
   immediately replaces the single assessor or guardian while preserving three
   distinct accounts. Administrator handover transfers both roles only after
   incoming acceptance. The current administrator may cancel or replace a
   pending handover, which has no automatic expiry. Use native account
   authorization without an additional contract-level multisignature rule.
2. Block new joins when the member has arrears or any remaining scheduled nominal
   calendar month already exceeds current reassessed capacity. This includes
   months outside the proposed circle's overlap. Existing commitments and their
   payment paths stay unchanged. The proposed circle must also fit the combined
   reserved contribution calendar, including actual slot fees/discounts. Paying
   early does not release any scheduled month's capacity.
3. Implement full on-time installments, timely enrollment exits, mandatory
   underfilled cancellation, and protected refund liabilities. Payments at or
   after the target enrollment's earliest unpaid deadline wait for the unresolved
   deadline rules. Arrears elsewhere block new joins without blocking otherwise
   on-time payment toward another existing enrollment; paying a future period
   cannot bypass the target enrollment's earlier unpaid deadline.
   Actual refund transfers, payouts, coverage, and default/deadline processing
   remain later work. Eligible-vacancy activation/reserve gates remain undecided.

Preserved rules and accounting effects:

- The constructor establishes the same three-account arrangement. Rotation
  confers no upgrade, withdrawal, payout-redirection, or economic-change power.
  Replacing an assessor does not invalidate previously authorized issuance;
  replacing a guardian does not change the stored enrollment pause flag.
- Member authorization must bind circle, member, slot, installment identity,
  and relevant invocation arguments. Stored joins must enforce opening/cutoff,
  unique active membership/slot ownership, current claim validity and issuance
  provenance, slot-1 experience, suspension, pause, and combined monthly capacity.
- Collection begins at the cohort timestamp inclusive. Joining ends strictly
  before cutoff. Voluntary exit is allowed through cutoff minus 172,800 seconds
  inclusive. Joins strictly after the exit deadline are binding and must disclose
  that condition. Enrollment pause must not remove an existing member's allowed
  exit/refund rights or ordinary payment path.
- Reserve the full schedule in each stored nominal month at enrollment. Allowed
  exit or mandatory circle cancellation releases that enrollment's reservations
  and retains history. Payment and completion do not otherwise release capacity.
  Remaining months mean the current and future nominal months; elapsed totals
  may be pruned at 00:00 UTC on the first day of the following nominal month.
  Unpaid obligations remain independently tracked after month totals expire.
- Three or more actual member vacancies at cutoff require cancellation before
  any pool-owned vacancy assignment. Delayed finalization cannot allow further
  contributions, activation, vacancy funding, or payout for that failed circle.
- All actual pre-cutoff member-paid USDC, including fees, remains fully backed
  for allowed enrollment exits/cancellation. Discounts, coverage, and pool-owned
  funding create no member refund credit. Refund liabilities are recorded
  separately; this phase supplies no outgoing refund transfer.
- Phase 05 exposes no pre-cutoff escrow release operation while activation and
  vacancy reserve gates remain unresolved. Eligible-count circles may receive
  on-time post-cutoff installments using the existing base/fee/reward allocation,
  with scheduled subsidy from available pool cash. This does not activate a
  circle, create a pool-owned slot, or execute a payout.
- The arithmetic primitives in decision 0018 provide escrow/release mechanics,
  not identity, authorization, transfer, or lifecycle proof. Stored callers must
  validate backing, perform actual authorized USDC transfers, persist unique
  receipts, reject conflicting retries, and avoid duplicate funding atomically.

Reason and tradeoff:
The accepted scope allows ordinary enrollment and authorized on-time collection
without silently deciding late charges, exact-deadline ordering, eligible-vacancy
reserve requirements, or outgoing payment controls. Lower capacity and arrears
limit future exposure without changing agreed obligations. Three-account rotation
preserves the chosen operational model while requiring incoming acceptance for
administrator control.

Sources / versions / environment:
The user's three explicit selections on 2026-11-05, protocol plan sections 2.5,
2.5.1, 4, 5.1, and 6.1, and decisions 0008–0018. Native authorization, token and
persistent-state mechanics follow the pinned SDK 28.0.0 primary sources:
[authorization](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/address.rs),
[token interface](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/token.rs),
and [storage](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/storage.rs).
These sources support platform mechanics; they do not select product rules.
No dependency version change or new OpenZeppelin integration is required.

Implementation decisions and evidence boundary:

The constructor keeps `(operator, assessor, guardian, usdc)`. Runtime operator
authority comes from the current combined role record; constructor bootstrap
storage is consumed rather than left as a second authority source. Role
replacement uses `expected_current` and an authenticated no-op for an already
current replacement. Handover proposals have persistent opaque IDs and explicit
Pending/Cancelled/Superseded/Accepted states. An identical ID retry returns
history and cannot reinstate terminal proposals. Incoming acceptance rechecks
current outgoing authority and three-account separation after intervening role
changes. Native account authorization controls role/member lifecycle changes
and their retries; TTL maintenance remains permissionless.

Joins use `join(id, JoinRequest { circle_id, member, slot, accept_binding })`.
An ID permanently identifies one enrollment, including after exit/cancellation;
conflicting reuse fails. Active slot ownership and member uniqueness are checked
against a bounded roster. Enrollment snapshots assessment version/hash/issuer
and capacity without changing any circle term. Members can retry historical
joins without resurrecting ended membership.

One persistent member aggregate tracks monthly reservations, unpaid-deadline
counts, and objectively completed-circle count. Elapsed month pruning and
deadline counts are independent, preserving arrears even after a nominal month
ends. Full schedules remain counted after payment or completion. Timely exits
and mandatory cancellation subtract that enrollment's original schedule and
unpaid counts. Cancelled rosters and immutable circle records remain historical.

`contribute(enrollment_id, period)` derives the exact amount from stored terms
and embeds one receipt per period in the enrollment record. Exact authenticated
retries return history, including after expiry or exit, with no repeated transfer
or event. A new payment checks current roster ownership, cohort start, the target
enrollment's unpaid deadlines, and derived cutoff vacancy outcome. It then checks
controlled-cash backing and exact USDC receipt before atomically storing ledger,
member/circle balances, payment identity, and deadline counts. Early refundable
fees never enter available pool cash; scheduled discounts create no refundable
member payment. No token address or caller-provided accounting is accepted.

`exit_enrollment` and `cancel_underfilled` preserve the protected cash and record
refund liabilities, with no outgoing transfer. Cancellation authority is current
operator or a member of the actual enrolled roster. Three or more actual vacancies
at cutoff cannot be overridden. Finalization may be delayed, but contribution
checks independently enforce the failed outcome from cutoff onward.

Completion follows the plan's fully-paid-obligations criterion. At or after
cutoff, when member count permits continuation, all scheduled full receipts count
the circle once, including early prepayment finalized with `complete_enrollment`.
It does not require a payout or nominal circle end and never releases scheduled
capacity. Cancelled/exited enrollments cannot create completion credit. Future
late/default accounting must extend the obligation-completion check when charges
or coverage are introduced. No completion count can be granted by an operator.

Permissionless maintenance preserves one enrollment with its member aggregate,
circle roster/catalogue, or one handover proposal, plus instance/code TTL. Reads
do not extend TTL. Persistent archive restoration remains necessary; archival
does not reset IDs, history, or member commitments. Catalogue dates/economics and
the Testnet-only asset binding are unchanged. Only fresh deployment is supported;
no migration, upgrade route, live role selection, or network transaction is
performed. Actual files and compilation checks are listed in
[evidence 0017](../evidence/0017-phase-05-roles-enrollment.md). No tests were added
or run, and no runtime correctness or audit is claimed.

Unresolved gate / follow-up:
Exact-deadline and late payment ordering, partial-payment allocation, penalties,
cure/default/loan lifecycle, activation and vacancy reserve/liquidity gates,
actual refund settlement, payouts, withdrawals, fee sponsorship, and outgoing
emergency controls remain separate work. Tests require an explicit user request.

Supersedes (if applicable):
The unresolved role-rotation/handover, new-join arrears/lower-capacity, and Phase
05 payment-scope questions in earlier plan/status records and decision 0018.
Earlier economic schedules, claim provenance/validity rules, cancellation
threshold, calendar boundaries, and refund-credit rules remain in force.
