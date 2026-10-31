# RoSCA on Stellar

A Rust/Soroban workspace for rotating savings and credit circles using Circle's
native USDC on Stellar. The [protocol plan](docs/ROSCA_PROTOCOL_PLAN.md) defines
product behavior; [AGENTS.md](AGENTS.md) defines the development rules.

Phase 01 adds a read-only contract foundation. The full financial lifecycle is
pending. See [current status](docs/status.md), [decisions](docs/decisions/README.md),
and [implementation evidence](docs/evidence/README.md).

```text
contracts/rosca/         Confirmed circle/slot terms and opening templates
contracts/hello-world/   Preserved starter example
config/                 Exact build versions and separate network inventories
scripts/build.sh        Version-checked, locked Stellar WASM build
docs/                   Product plan, progress, decisions, and evidence
```

The RoSCA contract exposes `terms(duration_months, payout_amount, slot)` and
`launch_templates()`. Amounts use integer USDC atomic units (10,000,000 per USDC);
rates use signed basis points, with positive fees and negative discounts. Terms
describe full-circle totals. Templates supply the nine initial amount/duration
combinations; they do not create scheduled or enrolled circles.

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
