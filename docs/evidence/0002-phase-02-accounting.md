# 0002: Phase 02 schedules, accounting core, and build evidence

Date: 2026-10-31 (Africa/Nairobi)

Scope: exact regular installments, funding/refund calculation views, and a pure
Rust accounting kernel. This record reports source inspection and compilation;
it is not runtime, financial acceptance, simulation, security audit, or deployment
evidence.

## Inputs and confirmed decisions

Read AGENTS.md, the protocol plan, status, prior decisions/evidence, their record
READMEs, existing contract sources, build wrapper, and toolchain configuration.
Git status was readable and the working tree was initially clean.

The user requested Phase 02 and interactive resolution of unclear areas, then:

1. Confirmed earliest-period allocation of indivisible atomic-unit remainders,
   independently for base, fee, and reward totals.
2. Confirmed the full covered installment remains owed, including its separate
   unpaid service fee, with fee cash recognized only on collection.
3. Clarified that rewards are installment discounts: the member pays the reduced
   amount and receives no separate reward payment.
4. Explicitly changed pre-payout default credit to actual payments only:
   $28.80 after the example payment, excluding the $1.20 pool subsidy.

Decisions [0003](../decisions/0003-phase-02-accounting.md) and
[0004](../decisions/0004-actual-payment-refund-credit.md) record these choices and
their scope. The plan and AGENTS.md were aligned with the refund change.

## Sources and dependency handling

Applied the Context7 skill and resolved `/stellar/rs-soroban-sdk`; retrieved
official SDK documentation for contracttype data and environment-backed vectors:

- [SDK contract macro documentation](https://github.com/stellar/rs-soroban-sdk/blob/main/_autodocs/api-reference/macros.md)
- [SDK collection documentation](https://github.com/stellar/rs-soroban-sdk/blob/main/_autodocs/api-reference/collections.md)
- [Pinned SDK vector source](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/vec.rs)
- [Pinned SDK contract struct macro source](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk-macros/src/derive_struct.rs)

Checked the locally installed 28.0.0 source for `Vec::new`, `push_back`, and
contracttype support. The actual build accepted the new ABI data types. The
build wrapper enforced the retained rustc/Cargo 1.99.1 and Stellar CLI 28.1.0
versions. SDK/OpenZeppelin pins, dependencies, Cargo.lock, network inventories,
and the starter contract were unchanged. No OpenZeppelin utility was needed for
these pure calculations; role integration remains pending.

## Implemented behavior and boundaries

- `installment` and `schedule` validate the existing duration/payout/slot rules
  and one-based contribution periods. Quotient/remainder allocation preserves
  each component total; member payment is base + fee - reward. Current supported
  schedules already divide exactly in atomic units.
- `funding` returns alternative regular-payment and complete-coverage postings.
  Full coverage moves base cash to payout funding, records base minus discount
  as an advance receivable, and records the separate unpaid fee. The discount
  subsidy is neither extra debt nor actual-member-payment refund credit.
- The pure `Ledger` has private balances and immutable replacement transitions.
  It checks nonnegative values and checked arithmetic. Accounted controlled cash
  equals payout + pool + reserved-reward + reserved-refund cash. Receivables and
  cumulative collected-fee/funded-discount counters are outside that equality.
  Reserved reward/refund fields remain zero in this phase; reservation/settlement
  policies are not implemented.
- Kernel operations cover reserve top-up, full member contribution, atomic full
  pool coverage, individual advance/subsidy/fee postings, advance recovery, and
  fee collection. Recovery replenishes pool cash without funding the payout
  again. These are arithmetic methods, not exposed contract mutators.
- `refund_quote` accepts actual member installment cash and deductible service
  fees, penalties, and daily fees. It rejects negative inputs and overflowing
  charge totals, floors refund due at zero, and reports excess charges separately
  without creating debt. It does not derive penalties, validate payment history,
  decide eligibility, check reserve liquidity, or settle a refund. Charges
  already settled separately must be excluded from deductions.

Source review included an independent agent's accounting and refund inspection.
No runtime cases were executed. A stored lifecycle must still enforce actual
token balances/transfers, a verified asset, roles, state, dates, installment
identity, idempotency, and atomic persistence. The kernel is type-checked by the
build but has no public mutating entry point and was not exercised at runtime.

## Commands and observed results

| Command | Observed result |
| --- | --- |
| `git status --short` | Succeeded; initially clean, final change manifest below. |
| `cargo fmt --package rosca` | Succeeded; formatted the RoSCA sources. |
| `cargo fmt --package rosca -- --check` | Passed after final code edits. |
| `git diff --check` | Passed after final code edits. |
| `bash scripts/build.sh` | Passed for both workspace contracts; rerun after refund and atomic-coverage changes. |
| `sha256sum` and `wc -c` on both final WASM files | Matched the CLI hashes and optimized byte sizes below. |
| `git diff --exit-code -- Cargo.toml Cargo.lock contracts/hello-world config scripts/build.sh` | Passed: no changes in these paths. |

No tests were added or run, as required by AGENTS.md absent an explicit request.
No simulation, invocation, signing, deployment, transfer, live network inspection,
staging, or commit was performed. No secrets or member assessment data were used.

## Final WASM artifacts

| Artifact | Optimized size | SHA-256 |
| --- | ---: | --- |
| target/wasm32v1-none/release/rosca.wasm | 12,588 bytes | af6111d2ed108cd35a00fb6b120c084852f33079a2c5d8ab2f1dcdf7bdd4e08f |
| target/wasm32v1-none/release/hello_world.wasm | 633 bytes | d7ca95042e364820bbfc260b1ece7eab37ee0d18f15eee84d7eeadef1e76afe2 |

RoSCA exports: `terms`, `launch_templates`, `installment`, `schedule`, `funding`,
and `refund_quote`. All are read-only. Build output remains outside version
control. Successful compilation does not establish economic/runtime correctness.

## Exact file manifest

New files:

- [contracts/rosca/src/schedule.rs](../../contracts/rosca/src/schedule.rs)
- [contracts/rosca/src/funding.rs](../../contracts/rosca/src/funding.rs)
- [contracts/rosca/src/accounting.rs](../../contracts/rosca/src/accounting.rs)
- [contracts/rosca/src/refund.rs](../../contracts/rosca/src/refund.rs)
- [docs/decisions/0003-phase-02-accounting.md](../decisions/0003-phase-02-accounting.md)
- [docs/decisions/0004-actual-payment-refund-credit.md](../decisions/0004-actual-payment-refund-credit.md)
- [docs/evidence/0002-phase-02-accounting.md](0002-phase-02-accounting.md)

Updated files:

- [AGENTS.md](../../AGENTS.md): actual-payment-only refund invariant.
- [README.md](../../README.md): current API, accounting boundary, and refund rule.
- [contracts/rosca/src/lib.rs](../../contracts/rosca/src/lib.rs): module/API integration.
- [contracts/rosca/src/error.rs](../../contracts/rosca/src/error.rs): appended errors 4–9; retained existing codes.
- [docs/ROSCA_PROTOCOL_PLAN.md](../ROSCA_PROTOCOL_PLAN.md): confirmed allocation, fee coverage, and refund rules.
- [docs/status.md](../status.md): progress, unresolved gates, validation, and next scope.
- [docs/decisions/README.md](../decisions/README.md): decision index.
- [docs/evidence/README.md](README.md): evidence index.
