# RoSCA on Stellar

A Rust/Soroban workspace for rotating savings and credit circles using Circle's
native USDC on Stellar. The [protocol plan](docs/ROSCA_PROTOCOL_PLAN.md) defines
product behavior; [AGENTS.md](AGENTS.md) defines the development rules.

Phase 06 adds eligible-circle activation, member escrow release, immutable
pool-owned vacancy schedules, and actual enrollment exit/cancellation refund
claims. Activation requires no reserve buffer; scheduled discounts remain explicit
unfunded requirements by period. Role handover, assessments, combined capacity,
full on-time installments, exits, and mandatory cancellation remain in place.
Payout funding/execution and partial/late/default processing remain pending.
See [current status](docs/status.md),
[decisions](docs/decisions/README.md), and [implementation evidence](docs/evidence/README.md).

```text
contracts/rosca/         Circles, roles, assessments, enrollment, payments, and custody
contracts/hello-world/   Preserved starter example
config/                 Build pins, compiled asset allowlist, network inventories
scripts/build.sh        Version-checked, locked Stellar WASM build
docs/                   Product plan, progress, decisions, and evidence
```

The RoSCA contract exposes:

- `terms(duration_months, payout_amount, slot)` for full-circle totals.
- `launch_templates()` for the nine initial amount/duration combinations.
- `installment(duration_months, payout_amount, slot, period)` for one period.
- `schedule(duration_months, payout_amount, slot)` for all periods in order.
- `funding(duration_months, payout_amount, slot, period)` for alternative
  full-payment and complete pool-coverage postings.
- `refund_quote(paid_contributions, service_fees, penalties, daily_fees)` for
  pre-payout default credit, from caller-supplied actual paid cash and charges.
- `calendar(duration_months, cohort)` to preview explicit round dates, where
  `cohort` has `year`, `month`, and `day` (1 or 15).
- `operator()` for the current combined administrator/operator, initially supplied
  to `__constructor(operator, assessor, guardian, usdc)`.
- `roles()` for the current three distinct role accounts: administrator/operator,
  assessor, and guardian.
- `replace_assessor(expected_current, replacement)` and
  `replace_guardian(expected_current, replacement)` for administrator-authorized
  immediate replacement. Expected-current guards reject stale changes; an
  already-current replacement is an authenticated no-op.
- `propose_handover(id, incoming)`, `cancel_handover(id)`, and
  `accept_handover(id, expected_outgoing)` for acceptance-based transfer of both
  administrator and operator authority. A new proposal supersedes the old one;
  pending proposals have no automatic expiry. Opaque IDs retain their historical
  state and cannot be reused to revive a cancelled or superseded proposal.
- `handover(id)`, `pending_handover()`, and `extend_handover(id)` for recorded
  proposal state, the current pending proposal, and permissionless maintenance.
- `enrollment_paused()`, `pause_enrollment()`, and `resume_enrollment()` for the
  guardian's new-enrollment flag. Authorization is required on pause/resume
  retries, and unchanged state emits no duplicate event. New joins enforce this
  flag. Existing payments, allowed exits, creation, top-ups, and assessment
  operations remain available.
- `submit_assessment(request)` for the authorized assessor's next member
  assessment version. An exact retry returns its recorded state without
  renewing or restoring an expired/revoked assessment.
- `assessment(member)` for the current raw record, including expired, revoked,
  or ineligible state.
- `eligible_assessment(member)` for current claim validity only. It does not
  check a proposed circle's affordability, capacity reservations, completion
  history, enrollment dates, or slot availability.
- `revoke_assessment(member, version, by)` for the administrator or the issuing
  assessor while that issuer remains authorized. An already-recorded revocation
  retains its first actor/time and emits no repeated event.
- `extend_assessment(member)` for permissionless maintenance of one current
  assessment/version identity and the contract instance/code TTL.
- `join(id, request)` for member-authorized enrollment. The request contains
  `circle_id`, `member`, `slot`, and `accept_binding`. Joining requires an open
  enrollment window, available slot, unique active membership in that circle,
  valid assessment, sufficient combined capacity, and any required slot-1 history.
  Joining strictly after the inclusive exit deadline requires `accept_binding`.
  The opaque ID permanently identifies one request; an authenticated exact retry
  returns its recorded history without recreating membership.
- `enrollment(id)`, `member_profile(member)`, and `circle_enrollment(circle_id)`
  for stored membership/payment/refund records, combined monthly reservations and
  completed-circle history, and actual circle roster/accounting state.
- `exit_enrollment(id)` for member-authorized exit through the exit deadline
  inclusive. It releases that enrollment's reservations, frees the slot, and
  records the protected refund liability without transferring tokens.
- `cancel_underfilled(circle_id, by)` for an enrolled member or current operator
  to finalize mandatory cancellation at or after cutoff when three or more slots
  are vacant. It releases members' reservations and records refund liabilities,
  retaining the original circle and roster history.
- `activate_circle(circle_id)` for the current operator to finalize eligible
  enrollment at or after cutoff. It snapshots actual members, assigns at most
  two pool-owned vacancy schedules, and releases only active members' escrow.
  It needs no reserve buffer or future prefunding. An authenticated retry returns
  the original snapshot without releasing cash or emitting events again.
- `circle_activation(circle_id)` and `extend_activation(circle_id)` for the
  immutable activation snapshot and permissionless bounded TTL maintenance.
  Current cash and per-period pending discounts remain in `circle_enrollment`.
- `claim_enrollment_refund(id)` for the recorded member to receive their whole
  protected exit/cancellation refund, including collected installment fees.
  Recipient, amount, and USDC token come from stored state. The enrollment ID
  permanently identifies settlement, including zero-value claims; authenticated
  retries return the original receipt. A reused slot cannot redirect a refund.
- `enrollment_refund(id)` and `extend_enrollment_refund(id)` for a settlement
  receipt and permissionless maintenance of its receipt/enrollment records.
- `contribute(enrollment_id, period)` for the enrolled member to pay the full
  stored installment. Amounts come from immutable slot terms. Enrollment ID plus
  period is the payment's natural identity; authenticated retries return the
  original receipt without another transfer or event. Receipts are retained in
  `enrollment(id).payments`.
- `complete_enrollment(id)` for the member to finalize fully paid participation
  once, at or after cutoff and only when the circle has fewer than three vacant slots.
  It also handles full prepayment before cutoff. A final post-cutoff installment
  automatically records eligible completion. Completion leaves the scheduled
  capacity reservations intact.
- `extend_enrollment(id)` for permissionless maintenance of an enrollment, its
  member profile, circle roster/catalogue record, and instance/code TTL.
- `asset()` for the immutable verified Testnet USDC asset configuration.
- `accounting()` for the stored cash buckets, receivables, and audit counters.
- `custody()` for recorded accounting, actual USDC balance, unallocated cash,
  and any backing shortfall.
- `top_up(id, amount)` for an authorized deposit of the current operator's own
  USDC. The opaque 32-byte ID identifies one receipt: a matching retry by its
  recorded payer while still operator returns it without another transfer or
  event. Conflicting amount or payer reuse fails; a new operator must use a new
  deposit ID. Authorization is required on retries too. Amounts are positive
  atomic units.
- `top_up_receipt(id)` for a historical reserve deposit receipt, and
  `extend_top_up(id)` for permissionless maintenance of one existing receipt
  and the contract instance/code TTL.
- `create_circle(id, request)` for operator-authorized immutable creation, where
  `id` is an opaque 32-byte retry key and `request` contains `duration_months`,
  `payout_amount`, and `cohort`. Use a non-personal ID. The same ID and request
  return the original record; different terms under an existing ID fail.
- `circle(id)`, `circle_terms(id, slot)`, and
  `circle_installment(id, slot, period)` for the stored snapshots and dated
  installments. Circle-specific views use stored terms rather than generic rules.
- `extend_circle(id)` for permissionless maintenance of one existing record and
  the contract instance/code TTL, without changing terms or dates.

Calendar dates use 00:00 UTC (03:00 Nairobi); joining closes at the start of the
named cutoff date. Circles open one calendar month before their cohort date:
November 1 opens October 1, and November 15 opens October 15. Their cutoffs are
November 15 and December 1, respectively, giving 45 and 47 days from scheduled
opening. The 1st cohort pays on the 30th, including in 31-day months; nominal
February pays March 1. The 15th cohort first pays on the following month's 15th.
Contribution deadlines are exactly 48 hours before payout, so February's deadline
is February 27 ordinarily and February 28 in leap years. All rounds retain their
nominal month: February's March 1 payout is followed by March 30. Every derived
date must fit the implementation's Gregorian range 1970–9999. See the complete
[calendar rules](docs/ROSCA_PROTOCOL_PLAN.md#24-start-cohorts-join-cutoffs-and-payouts).
The [2027 example calendar](docs/calendar/2027.md) lists all 24 cohorts and links
CSV exports of their milestones and complete 6-, 10-, and 12-month schedules.

Creation stores every slot's full-circle financial terms, every round's explicit
timestamps, creation time, and schema/calendar versions. New records are allowed
before cutoff, including after scheduled opening; late creation leaves a shorter
enrollment window. Records cannot be edited or deleted, even before enrollment.
Different IDs may share the same amount, duration, and cohort. Creation events
support offchain discovery; the contract has no unbounded circle listing.
Persistent entries retain their identities through archival and must be restored
when necessary. The maintenance path extends TTL below half the current network
maximum; TTL is measured in ledgers separately from financial timestamps.

The constructor requires `operator`, `assessor`, `guardian`, and the USDC SAC
address for a fresh deployment. The operator also holds administrator authority;
the three role accounts must be distinct and cannot be this contract. Immediate
assessor/guardian replacement and incoming acceptance of a combined
administrator/operator handover preserve that separation. Replacing the guardian
preserves the enrollment pause flag; replacing the assessor preserves previously
authorized assessment issuance. No role adds withdrawal, upgrade, or economic
change power. The constructor checks the actual network against the compiled
Testnet allowlist,
derives the expected SAC from Circle's issuer and asset code, and checks precision
only after the address matches. The public constants in
[`config/assets/testnet.rs`](config/assets/testnet.rs) were checked against
[Circle's official USDC list](https://developers.circle.com/stablecoins/usdc-contract-addresses).
Mainnet and other networks are rejected. This source provides no migration
path for an older deployment. The draft network inventories remain separate and
are not loaded by the contract.

The current assessor submits minimal claims through native account authorization:
monthly contribution capacity, eligibility status, evidence category, policy
version, timestamps, and an optional opaque audit reference. Raw bank/mobile-money
statements, identity documents, transaction history, and sensitive reasons stay
offchain. Capacity is not a separate assessor-set payout cap for each duration;
enrollment derives affordability from capacity and the selected
circle's actual slot-adjusted installments and overlapping commitments.

Assessment versions begin at 1 and advance by one for each new submission.
The request cannot be issued in the future or expire more than 90 days after
issuance, and a new submission must arrive before expiry. Only the current
assessment can permit a future join; replacement, expiry, and revocation never
restore an older version. Exact retries preserve the original record, including
revocation, and still require assessor authorization. The current record uses
persistent storage, retaining its version identity through archival/restoration;
hashes and events preserve audit references for replaced assessments. Reads do
not extend TTL. Assessment changes do not edit circle terms or move funds.

`AssessmentRecord.revocation` uses `RevocationStatus::NotRevoked` or
`RevocationStatus::Revoked(AssessmentRevocation)`. This replaces the original
optional-record encoding to support SDK 28 host-side compilation. Use a fresh
deployment; no migration from the earlier record format is provided. See
[decision 0017](docs/decisions/0017-assessment-revocation-encoding.md).

The guardian can set or clear the enrollment flag using its own authorization.
Joins reserve the full slot-adjusted contribution schedule across overlapping
circles by stored nominal month. Payments, including full prepayment, do not
release capacity in their scheduled months. New joins are blocked by any arrears
or any current/future nominal month whose existing reservations exceed the current
assessment's capacity, including months outside the proposed circle's overlap.
Elapsed month totals may be pruned on joins; unpaid obligations remain separately
tracked. Assessment expiry, replacement, or lower capacity never rewrites an
existing enrollment's obligations or prevents its otherwise permitted payments.

Contributions may begin at the cohort timestamp inclusive, including full future
installments paid before cutoff. The on-time path requires the current time to be
strictly before every unpaid deadline in the target enrollment. A future-period
payment cannot bypass an earlier missed deadline there. Arrears in another circle
block new joins without blocking otherwise on-time payment toward this existing
enrollment. Exact-deadline and late payments await later deadline processing.

Every pre-cutoff member payment, including its collected fee component, stays in
refund-reserved escrow. Allowed exit or mandatory cancellation records actual
member-paid refund credit only; pool subsidies create no such credit. With three
or more vacancies at cutoff, further contributions are blocked even if no one has
yet finalized cancellation. Eligible post-cutoff on-time payments remain available
before explicit activation. They record member-funded principal as payout cash
and collected fees as pool cash without requiring immediate discount liquidity.
`pending_rewards` records unfunded discounts by period; it is neither cash nor
member debt. Activation releases the same components from live members' escrow
while leaving exited enrollments' outstanding refunds fully protected. Receipts
retain their historical `refundable` flag; the enrollment's `refundable_paid`
field reports current escrow rather than rewriting old receipts.

Pool-owned vacancies preserve each original round's full base funding and their
original slot payout entitlement, without fictional service fees or borrower
debt. These immutable schedules do not establish actual pool funding or recovery.
Future deadline groups must attribute paid principal and discounts to their
original periods, protect future prepaid cash, and enforce aggregate full funding
before any payout. Payouts, vacancy funding/recovery, partial/late contributions,
default refunds, penalties, and loans have no mutating entry points yet.

A reserve deposit verifies the actual increase in the contract's USDC balance
before storing the accounting change and its persistent receipt. Only controlled
cash and pool cash increase; the deposit creates no member contribution, fee,
refund credit, or debt. Accounting stays in instance storage, while individual
receipts use persistent storage and require restoration if archived.

Prefunding and direct token transfers are reported as unallocated cash without
automatic pool credit or revenue recognition. `custody()` also reports a deficit
when actual USDC is below recorded controlled cash. New top-ups fail in that state:
an ordinary recorded top-up does not repair a historical backing deficit. A
matching authorized top-up retry still returns its original receipt. The only
outgoing transfer is a stored member's protected enrollment refund. It verifies
full recorded backing and exact sender/recipient balance changes. No withdrawal
or discretionary transfer entry point exists.

Amounts use integer USDC atomic units (10,000,000 per USDC); rates use signed
basis points, with positive fees and negative discounts. Base, fees, and rewards
are allocated separately; indivisible atomic units go to the earliest periods.
Current regular schedules already divide exactly. A reward reduces member pay-in
and is funded by the pool; it is not a second cash payment.

Funding quotes do not execute payments or create debt. For example, slot 1 in a
$180 six-month circle owes $34.20 per period: $30 funds payouts and $4.20 is a pool
fee. Pool coverage needs $30 cash and records a $30 advance receivable plus a
$4.20 unpaid fee. The fee becomes collected cash only on actual receipt. For
slot 6, the member owes $28.80 and the pool funds the $1.20 reward subsidy; complete
coverage still needs $30 but creates only $28.80 installment debt before charges.

For pre-payout default, refund credit uses actual member payments only. After a
$28.80 paid installment, credit starts at $28.80 before applicable charges; the
$1.20 discount subsidy is excluded ([decision 0004](docs/decisions/0004-actual-payment-refund-credit.md)).
The refund quote does not determine eligibility or transfer funds, and separately
settled charges must not be deducted again. Post-payout default has no such refund.

The reusable Rust accounting kernel separates cash buckets, advance/fee
receivables, and cumulative fee/reward counters. Its immutable calculations do
not call a token or persist state. Stored reserve/member payment operations check
authorization, actual token receipt and backing, and unique receipt identities
before storing their accounting and member/circle records atomically. Templates
remain a catalogue; implementation does not seed the nine launch circles or
perform any live enrollment. A circle catalogue record alone establishes no
token-backed balance or executed payout.

Slot 1 requires two objectively fully paid circles
([decision 0002](docs/decisions/0002-slot-1-experience.md)). Completion is recorded
once from stored full installment receipts at or after cutoff with an eligible actual
member count; no caller or operator can import or grant completion history. Paying
all future installments early does not free any original scheduled month's
capacity. The [Phase 05 decision](docs/decisions/0019-phase-05-roles-enrollment.md)
records the confirmed role, capacity, and bounded payment rules. The
[Phase 06 decision](docs/decisions/0025-phase-06-activation-enrollment-refunds.md)
records activation, deferred discount funding, and enrollment refund settlement.
Phase 06 changes stored enrollment/roster encodings and adds persistent records;
use a fresh deployment. No migration or live upgrade is implemented.

Build with the installed [Rust and Stellar tools](https://developers.stellar.org/docs/build/smart-contracts/getting-started/setup):

```sh
bash scripts/build.sh
```

The wrapper enforces rustc/Cargo 1.99.1 and Stellar CLI 28.1.0 from
`config/toolchain.env`, then runs `stellar contract build --locked`. Install
`wasm32v1-none` for the selected Rust toolchain. [SDK 28.0.0](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/Cargo.toml)
requires Rust 1.91.0 or newer; the pinned workspace baseline is 1.99.1. Existing SDK and OpenZeppelin
versions are retained; OpenZeppelin utilities are not yet integrated.
Roles and member operations use the pinned SDK's
[native account authorization](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/address.rs)
without adding dependencies.

The canonical build command remains `stellar contract build`; a focused build
is `stellar contract build --package rosca --locked`. WASM artifacts belong in
`target/wasm32v1-none/release/`, outside version control. Cargo.lock is retained.

Tests are added or run only when explicitly requested, per AGENTS.md. No build
command submits transactions. Network inventories are intentionally incomplete;
Testnet deployment and every other broadcast require specific authorization.
