# RoSCA on Stellar

A Rust/Soroban workspace for rotating savings and credit circles using Circle's
native USDC on Stellar. The [protocol plan](docs/ROSCA_PROTOCOL_PLAN.md) defines
product behavior; [AGENTS.md](AGENTS.md) defines the development rules.

Phase 02 adds exact installment schedules, funding/refund quotes, and a pure accounting
core to the read-only contract foundation. Stored circles, enrollment, and the
token-transfer lifecycle remain pending. See [current status](docs/status.md),
[decisions](docs/decisions/README.md), and [implementation evidence](docs/evidence/README.md).

```text
contracts/rosca/         Terms, schedules, funding quotes, and accounting core
contracts/hello-world/   Preserved starter example
config/                 Exact build versions and separate network inventories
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
not call a token or persist state. Future lifecycle code must authorize actions,
validate actual transfers, and persist unique installment records atomically to
prevent duplicate funding. Templates do not create scheduled or enrolled circles.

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

The canonical build command remains `stellar contract build`; a focused build
is `stellar contract build --package rosca --locked`. WASM artifacts belong in
`target/wasm32v1-none/release/`, outside version control. Cargo.lock is retained.

Tests are added or run only when explicitly requested, per AGENTS.md. No build
command submits transactions. Network inventories are intentionally incomplete;
Testnet deployment and every other broadcast require specific authorization.
