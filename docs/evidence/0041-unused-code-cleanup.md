# 0041: Unused-code cleanup and regression checks

Date: 2026-11-10 (Africa/Nairobi).

User request: Review the code and remove unused functions and variables, then
run tests to check the cleanup.

## Source changes

`contracts/rosca/src/accounting.rs`:

- Removed definition-only ledger methods `escrow_installment`,
  `release_escrowed_installment`, `release_member_escrow`, `fund_installment`,
  `fund_member_installment` and `cover_installment`.
- Removed their private `validate_installment` helper and unused `Installment`
  import. Active component-based payment and escrow methods remain in place.
- Removed `release_default_refund`, whose only caller was the unused
  `cancel_unsettled` helper removed below.

`contracts/rosca/src/refunds.rs`:

- Removed definition-only `normal_pool_need` and `cancel_unsettled`.
- Preserved the serialized batch fields, cancellation storage key/checks, error
  identities and live restoration predicate. No restoration route is enabled.

`docs/status.md`, `docs/decisions/0043-unused-code-cleanup.md` and the decision/
evidence indexes record this cleanup and its validation limits.

## Inspection performed

- Reviewed repository instructions and the protocol plan; working tree was clean
  before this task.
- Traced candidate function references across contract source, Rust test files
  and scripts, including shared modules and compact macro/client usage.
- Reviewed both auxiliary contracts and all seven Python/shell scripts. No safe
  unused-code removals were found there. CLI handlers, test hooks and indirect
  uses were retained.
- No additional removable unused local variables or imports were identified,
  beyond the orphaned `Installment` import.
- Final source searches found no remaining references to the ten removed
  functions in `contracts/` or `scripts/`. `git diff --check` passed.

## Tests requested after cleanup

- `cargo test --workspace --locked`: 47 passed, zero failures and one ignored
  release-WASM matrix; exit 0. The native suite completed in 235.40 seconds,
  including its full lifecycle matrix. The loan-manager and reserve crates
  contain no standalone unit cases; their behavior is exercised through the
  core integration fixtures.
- `python3 -m unittest discover -s scripts/ops -p 'test_*.py'`: 32 passed,
  zero failures, exit 0.
- `cargo test -p rosca --locked --features testnet-rehearsal rules::rehearsal_test`:
  three passed, zero failures, exit 0. The 46 other feature-enabled cases were
  filtered out by this focused command.

No tests were added. These commands use local test environments and do not
authorize network transactions or replace release WASMs. The compiler reports
an existing dead-code warning for shared `asset::get` when compiled into the
reserve crate; the core still calls that function, so it was retained.

The intentionally ignored `wasm_all_durations_both_cohorts_and_february` matrix
was not run. No release WASM build, network operation or transaction was
performed, and no release artifact hash or previous exact-WASM result is
represented as refreshed by these native checks.
