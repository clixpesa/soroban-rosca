# 0040: Full-circle vacancy and default audit scenarios

Date: 2026-11-10 (Africa/Nairobi)
Status: complete; native regression, full standard-WASM matrix and portable verifier passed

The user requested whole-circle audit coverage for a missing first member and
defaults before/after payout. The existing lifecycle harness now supports the
three cases in [decision 0042](../decisions/0042-vacancy-default-lifecycle-audits.md).
The original [18-case evidence](0039-local-lifecycle-audit.md) and its bundle
remain unchanged. All new tests are local, at the ordinary 180-USDC payout, using
the three pinned standard release WASMs when `--mode wasm` is selected.

## Cases and independently derived expected outcomes

All three additions use six months and the February 1, 2028 cohort. Actual
members each receive 1,000,000 mock USDC initially; the operator seeds the pool
with 10,000 mock USDC. The 10,000 is a fixture top-up, not an activation buffer
requirement. Existing slot fees/discounts and original calendar dates remain.

| Case suffix | Member behavior | External payouts / pool recoveries | Refund | Loan repayment | Expected final pool USDC |
|---|---|---:|---:|---:|---:|
| `vacant-slot-1` | Slots 2–6 pay all installments; no slot-1 member | 5 / 1 | 0 | 0 | 10019.8000000 |
| `pre-payout-default` | Slot 5 pays period 1, misses periods 2–6 | 5 / 1 | 9.1140000 | 0 | 10068.8860000 |
| `post-payout-default` | Slot 2 pays periods 1–2, receives payout, misses periods 3–6, then repays loan | 6 / 0 | 0 | 156.5700000 | 10069.5700000 |

The vacancy's six original 30-USDC base installments are funded from the pool;
its 180-USDC payout is an internal bucket recovery. No token leaves custody for
that recovery, no member exists in slot 1 and no borrower debt is created.

The pre-payout member's 29.4000000 actual cash credit is reduced by 2.6460000
penalty offsets and 17.6400000 daily-fee offsets, leaving 9.1140000. Its remaining
147.0000000 contribution principal is replaced, including reclassification of
88.2000000 of prior actual coverage. Its 180-USDC entitlement returns to the pool.
All other members finish; slot 5 remains incomplete and receives no completion
credit despite replacement extinguishing its remaining original obligations.

The post-payout member has already paid 60 principal plus 6 service fees. Its
remaining contribution principal is 120.0000000, not the unpaid fees or a second
copy of reserve coverage. The loan's retained service fees are 9.0000000, with
3.0000000 future unpaid fees waived. Penalties are 2.9700000; capped daily fees
are 19.8000000; first started 30-day-period interest is 4.8000000. After the final
round the member pays 120.0000000 principal, then 36.5700000 charges. All original
coverage is recovered once and principal/interest/required charges clear before
member completion. Repayment retry produces no further cash movement.

## Audit checks and initial execution

The added traces contain all original events, observed mocked auth trees,
addresses, balance/custody buckets, each funded period's advances/subsidies/
vacancies, full group readiness, immutable day-90 records, settlement retries
and final original obligations/debt states. The checker independently validates
the original schedule and calculates default credit, fees, penalties, daily
charges and loan allocation. It distinguishes every external transfer from
internal pool recovery and refuses outstanding terminal receivables/liabilities.

Native probes passed all three cases. Deliberate in-memory changes of one atomic
unit were rejected for a refund receipt (`transfer delta does not match receipt`),
default principal (`default monetary snapshot mismatch`) and vacancy funding
(`coverage components mismatch`). These altered probe records were not published.

The complete native report command also passed:

```sh
python3 scripts/local/lifecycle_audit.py run --mode native --suite adverse
```

It verified three scenarios, 93 installment payments, 18 round settlements
(16 external member payouts and two internal pool recoveries), 18 payout retries
and 559 activities. Cargo execution took 24.66 seconds. It retains all 17 member
instances; 16 complete and the pre-payout replaced member remains incomplete.

Native report: `target/local-lifecycle-audit/20261110T093131Z-710d4bf2`.
Native ZIP SHA-256:
`41d310319f84131adfc3883963f83195e80a30e5a5db35b4ac99833a046dfb5d`.
Native manifest SHA-256:
`20b0a6bd7f17628d42c0796a05b6382af62a8cff13b620ae03651d87c2c3187f`.

## Final verification

The complete native regression suite passed: **47 passed, zero failed, one
ignored**, in 363.43 seconds. Its lifecycle test includes all 21 scenarios; the
ignored release-WASM matrix is run separately.

```sh
env -u ROSCA_LOCAL_AUDIT_DIR -u ROSCA_LOCAL_AUDIT_SCENARIO \
  -u ROSCA_TEST_RELEASE_WASM -u ROSCA_LOCAL_AUDIT_SUITE \
  cargo test -p rosca --offline --locked -- --test-threads=2
```

Console: `target/local-lifecycle-audit/native-regression-with-adverse.log`.
SHA-256: `bba7c18fca6501d5f3a7939194d02e0d30d932fbe02d0a9c6d59eeb01bf2663d`.

The default **21-case exact-release-WASM matrix passed** in 595.93 seconds.
Cargo reported one matrix test passed, zero failed and 47 filtered out:

```sh
python3 scripts/local/lifecycle_audit.py run --mode wasm
```

The published report independently verified **1,773 installment payments, 186
round settlements, 186 payout retries and 5,167 activities**. The settlements
comprise 184 external member payouts and two internal pool recoveries. One
default refund was settled and retried. Both default snapshots were retried;
the post-payout charge repayment was retried. All retries preserved receipts
without an additional cash transfer. Of 185 member instances across independent
scenarios, 184 complete; the pre-payout replaced member correctly stays
incomplete. Final payout/refund/advance/fee-receivable balances are zero in every
scenario, and the post-payout loan ends with zero principal and interest owed.

The runner published successfully without report recovery or contract replays.
The portable verifier was then executed independently from the copied bundle
code and passed all 21 scenarios:

```sh
python3 target/local-lifecycle-audit/20261110T093231Z-6f718d53/tools/scripts/local/lifecycle_audit.py \
  verify target/local-lifecycle-audit/20261110T093231Z-6f718d53
```

## Published artifacts

- [Complete 21-case report](../../target/local-lifecycle-audit/20261110T093231Z-6f718d53/README.md).
- [Slot 1 vacant: full address/activity log](../../target/local-lifecycle-audit/20261110T093231Z-6f718d53/scenarios/wasm-6m-180usdc-2028-02-01-vacant-slot-1.md).
- [Pre-payout default: full address/activity log](../../target/local-lifecycle-audit/20261110T093231Z-6f718d53/scenarios/wasm-6m-180usdc-2028-02-01-pre-payout-default.md).
- [Post-payout default: full address/activity log](../../target/local-lifecycle-audit/20261110T093231Z-6f718d53/scenarios/wasm-6m-180usdc-2028-02-01-post-payout-default.md).
- [Portable ZIP](../../target/local-lifecycle-audit/20261110T093231Z-6f718d53.zip):
  2,757,044 bytes, containing 169 manifest-listed files plus the manifest.
- [Durable summary](0040-vacancy-default-lifecycle-audits-summary.json): complete
  scenario/member identities and amounts, default/loan outcomes, run/source
  provenance and integrity anchors outside ignored build output.

ZIP SHA-256:
`d4a962eb875e0b0f92fb30dd4e2432fe5737d3ac6715bff098857eaba550b004`.
Manifest SHA-256:
`f830de9f159819de73a6b40e9f163ff8914d53b42610a5a9a81d7b512fd3164c`.

Standard release hashes were rechecked against `config/testnet-release.json`:
all three still match. The original 18-case ZIP also retains its original
`3cadab648d365c35e33fd6e4637fddbc0582c35aa32b11e83dae64046d1bd0e0`
SHA-256. Rust formatting, Python compilation and Git whitespace checks passed.

Timestamp jumps leave ledger sequence fixed. This is a fresh SDK environment
with a native mock token and mocked authorization, not public network execution,
real signatures or TTL aging/archival coverage. There is no new close-circle API;
completion means settled rounds and cleared liabilities, with the appropriate
member completion outcome. Formal-default entitlement restoration remains
unimplemented. No production logic, asset identity, release bytes or public
rehearsal state was changed, and no fresh WASM build is claimed.

## Files changed for this extension

- `contracts/rosca/src/lifecycle_test.rs`: shared lifecycle scenario selection,
  vacancy/default behavior, final assertions and additional audit snapshots.
- `scripts/local/lifecycle_audit.py`: suite selection, independent reconciliation
  of ownership/default/refund/loan flows and expanded member/activity reports.
- `docs/OPERATIONS.md`, `docs/status.md`: updated commands, scope and status.
- `docs/decisions/0042-vacancy-default-lifecycle-audits.md`,
  `docs/decisions/README.md`: fixture choices and coverage decision.
- `docs/evidence/0040-vacancy-default-lifecycle-audits.md`,
  `docs/evidence/0040-vacancy-default-lifecycle-audits-summary.json`,
  `docs/evidence/README.md`, `docs/evidence/0039-local-lifecycle-audit.md`:
  execution evidence, index and historical-scope cross-reference.

The existing test fixture observer, serializer and pinned test-only dependency
from the prior audit are reused. Contract financial implementations and release
configuration are unchanged.
