# 0039: Standard-amount local lifecycle audit

Date: 2026-11-10 (Africa/Nairobi)
Status: completed locally; full standard-WASM matrix and independent reconciliation passed

The user requested the existing local full-lifecycle test with designed amounts
and mock USDC, with complete addresses, values and activity available for audit.
The primary report uses all three pinned standard release WASMs. It covers
180/240/300-USDC payouts for 6/10/12 months and both cohorts, giving 18 independent
fully enrolled, on-time scenarios. See
[decision 0041](../decisions/0041-local-lifecycle-audit-logs.md).

This records the original immutable 18-case run. The subsequent vacancy/default
extension and its separate report are documented in
[evidence 0040](0040-vacancy-default-lifecycle-audits.md).

## Execution and audit model

Each scenario creates an isolated SDK environment, retains the reviewed Testnet
network/token identity checks and uses a native seven-decimal mock token at that
identity. Addresses are synthetic SDK identities with no signing keys. Mock
funding supplies 1,000,000 USDC to each member/operator and the operator tops up
10,000 USDC into reserve. Slot 1 has two expressly seeded prior completions;
other members start without completion history. These are disclosed fixture
choices, not new financial rules or assertions about real users.

The trace starts with a bootstrap snapshot containing contract registrations,
circle creation and operator funding, then records each fixture member/history
seed/mint, assessment, join, top-up, clock boundary, installment, group/refund
discovery and funding call, payout/retry and final member state. Protocol events
and mock auth trees are captured before later reads replace SDK evidence. Every
row includes all registered actor balances and all custody/accounting buckets.
Atomic monetary values remain integer strings; human exports retain seven
decimal places. Mock token transfers are reconstructed from balance changes.

The independent Python checker validates fee/reward schedules, cash conservation,
original dates, payment components, recipients, replay equality/no second debit,
retained monthly capacity, completion counts and zero terminal payout/refund/
advance balances. The ending pool is retained; no close-circle API is invented.
Timestamp jumps do not advance ledger sequence, so this report does not establish
TTL aging, archival recovery, real signatures or a chain-state fork. Default,
loan, vacancy and late-payment paths remain separate regression cases.

## Artifacts and reproducibility

The runner generates a Markdown index and complete per-scenario detail, member
and activity CSVs, raw JSONL, hash-chained JSONL, copied sources/schemas/artifacts,
the Cargo console log and a portable verifier. A ZIP and SHA-256 manifest anchor
the result; generated artifacts remain under ignored `target/`. Hash chains
detect edits relative to the manifest and do not constitute signatures or an
independent security audit.

```sh
python3 scripts/local/lifecycle_audit.py run --mode wasm
python3 scripts/local/lifecycle_audit.py verify target/local-lifecycle-audit/RUN_DIRECTORY
```

From an extracted ZIP, run:

```sh
python3 tools/scripts/local/lifecycle_audit.py verify .
```

The standard prebuilt WASM hashes are checked against the existing release
manifest; no WASM build is claimed. Captured current worktree sources identify
the host harness/native reference, separately from the supplied binaries'
original release provenance. The only dependency change is a direct test-only
link to already-locked `serde_json` 1.0.154; no crate version was upgraded.

## Actual validation

A native $180/six-month probe passed all 36 installments, six payouts and six
payout retries. Its 138 activity rows independently reconciled to a final pool
of 10,045 USDC from the 10,000-USDC test top-up. A release-WASM probe passed the
same lifecycle and complete file/hash-chain verifier. Deliberately adding one
atomic unit to a payment receipt without changing balances was rejected by the
independent checker. Initial harness compile errors involving SDK `Void`,
`ToString` imports and a moved calendar value were corrected before these runs;
none are represented as successful test executions.

The full native regression command completed with **47 passed, zero failed and
one ignored** in 230.46 seconds:

```sh
env -u ROSCA_LOCAL_AUDIT_DIR -u ROSCA_LOCAL_AUDIT_SCENARIO -u ROSCA_TEST_RELEASE_WASM \
  cargo test -p rosca --offline --locked -- --test-threads=2
```

The ignored exact-release-WASM matrix was then executed separately through
`python3 scripts/local/lifecycle_audit.py run --mode wasm`. Its Cargo test passed
in 398.73 seconds: one matrix test passed, zero failed and 47 filtered out.

| Duration | Payout amounts USDC | Cohorts | Scenarios | Installments | Payouts | Payout retries |
|---|---|---|---:|---:|---:|---:|
| 6 months | 180 / 240 / 300 | February 1 / 15, 2028 | 6 | 216 | 36 | 36 |
| 10 months | 180 / 240 / 300 | February 1 / 15, 2028 | 6 | 600 | 60 | 60 |
| 12 months | 180 / 240 / 300 | February 1 / 15, 2028 | 6 | 864 | 72 | 72 |
| Total | | | 18 | 1,680 | 168 | 168 |

All 168 participant instances completed. Across the independent scenarios,
members paid 41,630.4000000 mock USDC and received 40,320.0000000 in payouts.
Collected fees were 1,857.6000000; pool-funded rewards were 547.2000000.
The 18 separate pools retained a combined 181,310.4000000 from their combined
180,000.0000000 initial top-ups plus net fees after rewards. These are aggregate
test statistics across isolated environments, not one shared reserve or distinct
real-world addresses. Every terminal payout/refund/advance liability cleared.

After all contract cases passed, the first report publication attempt failed on
summary comparison order (lexical filenames versus numeric matrix order). The
comparison now uses scenario IDs. The report-only recovery command below
reconciled the original raw records without rerunning contract tests:

```sh
python3 scripts/local/lifecycle_audit.py finalize-report \
  target/local-lifecycle-audit/20261110T084536Z-fd867d88
```

The bundle retains the initial reporter, final reporter and
`report-finalization.json`, which records both source hashes and
`contract_tests_repeated: false`. The runner only publishes a successful result
after full verification passes. The recovered report and an independent invocation of its
bundled portable verifier both passed: **18 scenarios, 4,608 activities**, exact
source-file hashes, all record chains, cash movements, schedules, completions
and terminal liabilities reconcile.

## Completed report and integrity anchors

- [Report index](../../target/local-lifecycle-audit/20261110T084536Z-fd867d88/README.md)
  links every scenario's full-address member table and chronological activity.
- [Portable ZIP](../../target/local-lifecycle-audit/20261110T084536Z-fd867d88.zip)
  is 2,507,356 bytes and includes 156 manifest-listed files plus the manifest.
- [Durable summary](0039-local-lifecycle-audit-summary.json) retains all scenario
  totals, role/contract/member addresses, member amounts, completion results,
  final chain anchors and run/artifact provenance outside ignored build output.
- ZIP SHA-256: `3cadab648d365c35e33fd6e4637fddbc0582c35aa32b11e83dae64046d1bd0e0`.
- Manifest SHA-256: `ab994dc4976bef6881829442a30ce0b1a8f7991399d509c1a7687e4146b30241`.

The portable verifier was actually executed from the copied bundle code:

```sh
python3 target/local-lifecycle-audit/20261110T084536Z-fd867d88/tools/scripts/local/lifecycle_audit.py \
  verify target/local-lifecycle-audit/20261110T084536Z-fd867d88
```

This uses SDK/ledger protocol 28 locally; it does not establish protocol-30
network execution or change the separate public rehearsal's calendar/status.
No public transaction, signing, faucet claim or fresh WASM build was performed.

## Changed files

- `contracts/rosca/src/lifecycle_test.rs`: existing lifecycle matrix expanded to
  standard launch amounts, with optional detailed tracing.
- `contracts/rosca/src/lifecycle_audit.rs`: local-only evidence serialization,
  event/auth capture, balance and custody snapshots.
- `contracts/rosca/src/test.rs`: configurable fixture payout and observation
  hooks; role identities retained for reporting.
- `contracts/rosca/Cargo.toml`, `Cargo.lock`: pinned test-only `serde_json` link;
  no dependency version changes.
- `scripts/local/lifecycle_audit.py`: offline runner, independent reconciliation,
  Markdown/CSV/JSONL reporting, portable verification and archive generation.
- `docs/OPERATIONS.md`, `docs/status.md`: reproduction and completed status.
- `docs/decisions/0041-local-lifecycle-audit-logs.md`, `docs/decisions/README.md`:
  audit scope and fixture decisions.
- `docs/evidence/0039-local-lifecycle-audit.md`,
  `docs/evidence/0039-local-lifecycle-audit-summary.json`,
  `docs/evidence/README.md`: actual results and integrity anchors.
