# 0041: Standard-amount local lifecycle audit logs

Date: 2026-11-10 (Africa/Nairobi)
Status: implemented and verified locally

The user selected the existing local full-lifecycle tests with mock USDC at the
designed amounts, and requested complete auditable logs of identities, amounts
and activity. Extend the existing matrix to the nine launch configurations:
180/240/300 USDC across 6/10/12 months, each with both start cohorts. This gives
18 independent scenarios per execution mode. Existing percentage schedules,
calendar rules and financial contract implementations remain unchanged.

The primary report executes the three exact standard release WASMs in the SDK
test host. A separate native regression run checks the current host fixtures.
The prior 18-USDC public rehearsal remains a separate experiment and is not
used for these local scenarios. No public transaction or external faucet is
needed. Each fixture supplies mock funding, 10,000 USDC of initial pool cash,
mock authorization, and two explicitly seeded prior completions for slot 1.
These are test inputs, not new product requirements or authenticated history.

Record each join/assessment, fixture mint/history seed, top-up, clock boundary,
contribution, group/refund discovery and funding, payout/retry and final member
state. Capture SDK events and observed mock authorization before balance/state
reads overwrite invocation evidence. Monetary atomic values retain seven-decimal
integer precision. Every action records all registered actors' balances and
reserve accounting. The initial bootstrap snapshot discloses the contract
registrations, circle creation and operator mock funding that preceded it.

Produce a Markdown index and per-scenario detail, CSV activity/member tables,
raw and hash-chained JSONL, exact artifacts, captured sources/schemas, console
output and a portable verifier. Independently reconcile movements against
receipts, the published fee/reward schedule, original dates, completed members
and terminal liabilities. File hashes and chains detect edits relative to the
manifest; they are not signatures or an independent security audit.

Timestamp jumps exercise lifecycle timing while the ledger sequence stays fixed.
TTL aging, archival recovery, real signatures, a live chain fork, vacancies and
default/loan histories remain separate coverage. Circle completion is derived
from all settled payouts/completed members and zero payout/refund/advance
balances; there is no new close-circle entrypoint.

Use the already locked `serde_json` 1.0.154 as a pinned test-only dependency.
No SDK, financial dependency or release WASM is upgraded/rebuilt for this work.
Keep generated logs, archives and copied WASMs under ignored `target/`; retain
the run summary and integrity anchors in `docs/evidence/`.

The completed standard-WASM run passed all 18 scenarios, 1,680 installments,
168 payouts and 168 payout retries. Its portable verifier reconciles all 4,608
activity records. The separate native suite passed 47 tests with the WASM matrix
ignored there and executed separately. See [evidence 0039](../evidence/0039-local-lifecycle-audit.md)
for the exact commands, coverage, artifact hashes and report finalization record.
