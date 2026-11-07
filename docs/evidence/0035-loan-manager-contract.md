# 0035: Loan-manager extraction verification

Date: 2026-11-07 (Africa/Nairobi)

The user requested separate loan management. The fresh release now has an
immutable core, reserve and loan manager. Financial rules and role accounts are
unchanged. See [decision 0037](../decisions/0037-loan-manager-contract.md).

| Artifact | Bytes | SHA-256 |
|---|---:|---|
| `rosca.wasm` | 125985 | `9fa988f94dbfe592ad9a3a8572fb484af6a0aa67252bb6a6da2013450feda362` |
| `rosca_reserve.wasm` | 13447 | `51fec0b3c59ff33598627ecd75a74cf7732413a3b5ce850cd2593200fe71a78e` |
| `rosca_loans.wasm` | 16112 | `06aa0bcbdda101cc5b13d4c1b4aa2954d2645df284353191df210bb3412bc625` |

Core reduction: 2,770 bytes / 2.15% from the previous 128,755-byte core. Its code-size
headroom is 5,087 bytes under the observed 131,072 limit. Total code storage is
larger because of the additional manager. Original-obligation/cash posting logic
stays in core; this deliberately limits the reduction.

## Validation actually performed

- `cargo check -p rosca -p rosca-loans --lib` succeeded. Lockfile resolution adds
  only the local loan crate/dependency. Compiler, SDK and CLI pins are unchanged.
- `bash scripts/build.sh` succeeded via official `stellar contract build --locked`
  and produced all three release artifacts above.
- `cargo test -p rosca --locked`: 45 passed, 0 failed, 1 ignored, including all
  six full native 6/10/12-month histories across both cohorts.
- `ROSCA_TEST_RELEASE_WASM=1 cargo test -p rosca --locked -- --skip lifecycle_test::native_all_durations_both_cohorts_and_february --nocapture`:
  44 passed, 0 failed, 1 ignored, 1 filtered. Fixtures register all three exact
  release WASMs; pure helper cases remain native.
- `cargo test -p rosca --locked lifecycle_test::wasm_all_durations_both_cohorts_and_february -- --ignored --exact`:
  1 passed, covering all six complete duration/cohort histories starting in leap
  February 2028. Runtime: 132.02 seconds.
- A targeted exact-WASM loan rollback/retry case passed after resource assertions
  were added. It measures first origination and $50 principal repayment after
  post-payout default: 11,223,048 instructions, 3,526,296 memory bytes, 28 accessed
  entries, 16 writes, 11,000 write bytes, 648 event bytes. All asserted known
  execution/footprint/write/event limits pass.
- The 12-member activation after 144 partial escrow receipts measured 67,929,196
  instructions, 13,421,404 memory bytes, 178 accessed entries, 160 writes,
  86,188 write bytes and 4,364 event bytes. See [resource data](0035-loan-manager-resources.json).
- `python3 -m unittest discover -s scripts/ops -p 'test_*.py'`: 32 passed.
  New/revised cases check three deployment bindings/hashes, separate upload/create
  commands, rejection of pair manifests for fresh deployment, inclusion of loan
  events, exclusion of unrelated contracts and journal binding to manager code.
- `python3 scripts/ops/check_abi.py`: 41 records, 61 aliases, 79 stable error codes
  match source. Core loan response schemas remain unchanged. Selector 40 is appended.
- Actual core interface export confirms constructor inputs `operator`, `assessor`,
  `guardian`, `usdc`, `reserve`, `loans`. Formatting/whitespace checks passed.

New contract cases reject direct non-core origination/repayment. A token double
fault after debit rolls back manager loan creation/count, interest, receipt,
original obligations, reserve accounting and token balances. Removing the fault
lets the same request settle exactly once; its retry neither re-originates nor
transfers twice. Existing cases preserve principal-first allocation, retained
started interest, next-period principal base, fee/charge due ordering, exact
identity conflicts, charge-only loans and fractional carry across batches.

The first view-forwarding regression caught a missing internal blocked-loan
selector. It was fixed before these passing results. No runtime failure was
ignored or relabeled as successful.

## Files changed

- New `contracts/loans/Cargo.toml`, `contracts/loans/src/lib.rs` and shared
  `contracts/rosca/src/loan_types.rs`.
- `contracts/rosca/{Cargo.toml,src/loan.rs,src/lib.rs,src/client.rs,src/test.rs,src/loan_test.rs}`
  and the local-package additions in `Cargo.lock`.
- `config/{abi-aliases.json,abi-results.json,record-schemas.json,testnet-manifest.template.json}`.
- `scripts/ops/{rosca_ops.py,test_ops.py}`: schema 3, manager events/hashes and
  three-artifact unsigned deployment preparation.
- `README.md`, `AGENTS.md`, `config/README.md`,
  `docs/{ROSCA_PROTOCOL_PLAN.md,IMPLEMENTATION_ROADMAP.md,OPERATIONS.md,status.md}`,
  decision/evidence indexes and the new numbered records.
- Existing pair release/deployment drafts marked superseded until the separate
  Phase 16 preparation refresh records the new artifact source commit and IDs.

Four starter files were deleted outside this refactor while work was in progress.
Those deletions and their corresponding lockfile pruning are deliberately left
unstaged/uncommitted. The loan commit retains the starter and stages only its own
local-package lockfile additions.

## Limits

Fixtures retain production network/asset binding and use a native token double
at the reviewed Testnet SAC address. No real Circle SAC, account signature or
public protocol-30 simulation is established. Test-only SDK diagnostic shadow
budget handling remains as documented in Phase 15; real execution limits are
not raised. The resource cases are measured examples, not bounds for arbitrary
lifetime histories or transaction envelopes. Archival recovery, larger history
resources and independent review remain pending. Formal-default entitlement
restoration remains unavailable; exact-day-90 cure remains supported.

This is fresh deployment only; no existing loans/receipts are migrated. No key,
account funding, signature, upload, deployment, transfer, Mainnet write or new
role permission occurred in this work. The old pair's unexecuted preparation is
superseded; any future live action needs the reviewed three-contract release.
