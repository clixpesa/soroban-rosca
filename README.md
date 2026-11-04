# RoSCA on Stellar

A Rust/Soroban workspace for rotating savings and credit circles using Circle's
native USDC on Stellar. The [protocol plan](docs/ROSCA_PROTOCOL_PLAN.md) defines
product behavior; [AGENTS.md](AGENTS.md) defines the development rules.

Phase 04 adds immutable Testnet USDC configuration, stored reserve accounting,
operator-authorized reserve deposits, initial role controls, and versioned
assessments. Circle records retain their snapshotted financial terms and UTC
calendars. Enrollment and the member payment/payout lifecycle remain pending.
See [current status](docs/status.md),
[decisions](docs/decisions/README.md), and [implementation evidence](docs/evidence/README.md).

```text
contracts/rosca/         Circles, calendars, roles, assessments, and reserve custody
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
- `operator()` for the fixed combined administrator/operator supplied to
  `__constructor(operator, assessor, guardian, usdc)`.
- `roles()` for the three distinct fixed role accounts: administrator/operator,
  assessor, and guardian.
- `enrollment_paused()`, `pause_enrollment()`, and `resume_enrollment()` for the
  guardian's new-enrollment flag. Authorization is required on pause/resume
  retries, and unchanged state emits no duplicate event. No join API exists yet;
  future joins must enforce the flag. Existing creation, top-up, and assessment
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
- `asset()` for the immutable verified Testnet USDC asset configuration.
- `accounting()` for the stored cash buckets, receivables, and audit counters.
- `custody()` for recorded accounting, actual USDC balance, unallocated cash,
  and any backing shortfall.
- `top_up(id, amount)` for an authorized deposit of the fixed operator's own
  USDC. The opaque 32-byte ID identifies one receipt: an exact retry returns it
  without another transfer or event; reusing the ID for a different amount fails.
  Authorization is required on retries too. Amounts are positive atomic units.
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

The constructor now requires `operator`, `assessor`, `guardian`, and the USDC SAC
address for a fresh deployment. The operator also holds administrator authority;
the three role accounts must be distinct. Role replacement, removal, and
administrator handover are not exposed in this initial layer. It checks the
actual network against the compiled Testnet allowlist,
derives the expected SAC from Circle's issuer and asset code, and checks precision
only after the address matches. The public constants in
[`config/assets/testnet.rs`](config/assets/testnet.rs) were checked against
[Circle's official USDC list](https://developers.circle.com/stablecoins/usdc-contract-addresses).
Mainnet and other networks are rejected. This ABI change provides no migration
path for an older deployment. The draft network inventories remain separate and
are not loaded by the contract.

The fixed assessor submits minimal claims through native account authorization:
monthly contribution capacity, eligibility status, evidence category, policy
version, timestamps, and an optional opaque audit reference. Raw bank/mobile-money
statements, identity documents, transaction history, and sensitive reasons stay
offchain. Capacity is not a separate assessor-set payout cap for each duration;
future enrollment must derive affordability from capacity and the selected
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

The guardian can set or clear the enrollment flag using its own authorization.
This initial layer supplies the future enrollment guard while leaving member
enrollment, objective completion history, and financial settlement unimplemented.
The administrator/operator account can revoke assessments and perform the
existing operator functions, but cannot replace role accounts or exercise an
unimplemented withdrawal, upgrade, or member-payment operation.

A reserve deposit verifies the actual increase in the contract's USDC balance
before storing the accounting change and its persistent receipt. Only controlled
cash and pool cash increase; the deposit creates no member contribution, fee,
refund credit, or debt. Accounting stays in instance storage, while individual
receipts use persistent storage and require restoration if archived.

Prefunding and direct token transfers are reported as unallocated cash without
automatic pool credit or revenue recognition. `custody()` also reports a deficit
when actual USDC is below recorded controlled cash. New top-ups fail in that state:
an ordinary recorded top-up does not repair a historical backing deficit. An exact
retry still returns its original receipt. No outgoing transfer or withdrawal
entry point exists in this phase.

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
not call a token or persist state. The reserve module uses the kernel's top-up
calculation and stores the resulting snapshot after validating the authorized
deposit and actual token receipt. Member lifecycle code must still authorize actions,
validate transfers, and persist unique installment records atomically to prevent
duplicate funding. Templates remain a catalogue; this phase does not
seed the nine launch circles or create any enrolled members. A stored circle is
not a token-backed balance or an executed payout.

The confirmed enrollment policy is slot 1 after two fully paid circles
([decision 0002](docs/decisions/0002-slot-1-experience.md)). Enrollment is pending.

Build with the installed [Rust and Stellar tools](https://developers.stellar.org/docs/build/smart-contracts/getting-started/setup):

```sh
bash scripts/build.sh
```

The wrapper enforces rustc/Cargo 1.99.1 and Stellar CLI 28.1.0 from
`config/toolchain.env`, then runs `stellar contract build --locked`. Install
`wasm32v1-none` for the selected Rust toolchain. [SDK 28.0.0](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/Cargo.toml)
requires Rust 1.91.0 or newer; the pinned workspace baseline is 1.99.1. Existing SDK and OpenZeppelin
versions are retained; OpenZeppelin utilities are not yet integrated.
The initial fixed roles use the pinned SDK's
[native account authorization](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/address.rs)
without adding dependencies.

The canonical build command remains `stellar contract build`; a focused build
is `stellar contract build --package rosca --locked`. WASM artifacts belong in
`target/wasm32v1-none/release/`, outside version control. Cargo.lock is retained.

Tests are added or run only when explicitly requested, per AGENTS.md. No build
command submits transactions. Network inventories are intentionally incomplete;
Testnet deployment and every other broadcast require specific authorization.
