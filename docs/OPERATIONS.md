# Testnet operator and member workflow

The public-data tool [`rosca_ops.py`](../scripts/ops/rosca_ops.py) requires Python
3.11 or newer and no third-party packages. It drafts unsigned commands and
maintains a SQLite operator journal. It never executes a CLI command, signs,
submits a transaction, stores keys, or changes financial dates. The `events`
command alone performs read-only RPC requests. Use the reviewed pinned Stellar
CLI from [`config/toolchain.env`](../config/toolchain.env) in a separate operator
terminal for simulation and external signing after the applicable authorization.

An operator journal records work and observations; it is not proof of contract
state. The contract's complete indexes, snapshots, funding guards and retry
receipts remain authoritative. Refresh public views after each bounded batch.
Keep databases and public exports in an operator working directory outside the
source tree. Never include statements, identity documents, personal assessment
details or private signing material in these files.

## Prepare the release inventory

The Testnet binding is Circle's `USDC` asset issued by
`GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5`. The compiled
binding derives SAC `CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA`.
The issuer was checked on 2026-11-07 against
[Circle's address list](https://developers.circle.com/stablecoins/usdc-contract-addresses).
The SAC was independently derived using the pinned CLI's `contract id asset`
command and the tool's XDR/hash implementation. Derivation is not a live balance,
metadata or protocol-compatibility check. Recheck the issuer, RPC, passphrase,
protocol version and asset metadata immediately before deployment.

Use exactly three distinct public role accounts: combined administrator/operator,
assessor and guardian. A separate deployer and test members may be used; neither
a treasury account nor a relayer acquires contract powers. Keep all signing in
the external wallet/operator environment. The guardian controls enrollment only;
existing payments and permitted refunds remain available.

After the integrated release gates pass, prepare a manifest from the exact
artifact and export its actual interface locally:

```sh
python3 scripts/ops/rosca_ops.py manifest \
  --wasm target/wasm32v1-none/release/rosca.wasm \
  --reserve-wasm target/wasm32v1-none/release/rosca_reserve.wasm \
  --loans-wasm target/wasm32v1-none/release/rosca_loans.wasm \
  --roles config/testnet-roles.json --namespace rehearsal-1 \
  --commit REVIEWED_COMMIT_SHA > /tmp/rosca-testnet-manifest.json

stellar contract info interface \
  --wasm target/wasm32v1-none/release/rosca.wasm \
  --output json > /tmp/rosca-interface.json
```

The public role inventory supplies three distinct accounts and the deployer.
The manifest derives all three contract IDs from that deployer and separate public
salts. Review all three SHA-256 hashes, constructor arguments and salts. IDs can be
cross-checked offline with `stellar contract id wasm`. They are expected addresses,
not evidence of deployed contracts. Fresh deployment drafts require schema 3 and all three artifacts; schema 1/2
manifests remain usable for historical reads/journals, with their original bindings.

```sh
python3 scripts/ops/rosca_ops.py deploy-draft \
  --manifest /tmp/rosca-testnet-manifest.json \
  --wasm target/wasm32v1-none/release/rosca.wasm \
  --reserve-wasm target/wasm32v1-none/release/rosca_reserve.wasm \
  --loans-wasm target/wasm32v1-none/release/rosca_loans.wasm
```

This validates all three hashes and emits an unsigned upload and an unsigned create
command for each of the three contracts, all `--build-only` with `--optimize=false`. An unsigned
create does not upload code. In order: upload reserve code, create the reserve
bound to the future core and USDC, upload/create the loan manager bound only to
that future core, then upload/create the core bound to reserve, loans, USDC and
role accounts. These are six sequential upload/create transactions. Build/preflight each next transaction
after the previous one settles so its sequence is current. The core constructor verifies both bindings, an empty reserve ledger and a
zero managed-loan count. Use the external operator environment only after the
specific deployment is approved. Public account sources keep signing material
out of drafts. External simulation must check live protocol compatibility and
obtain actual account/Soroban authorization signatures before submission.

After deployment, record all six upload/create transaction IDs, all three
observed contract IDs and code hashes. Verify reserve/loan-manager `binding`,
core `asset`, `roles`, `reserve_address`, `loan_manager_address` and `custody`
using the reviewed ABI. All controlled USDC resides at the reserve
address. Direct tokens do not become credited reserve without `top_up` receipts.

CLI flag behavior was inspected in installed Stellar CLI 28.1.0 help. The
official [transaction simulation guide](https://github.com/stellar/stellar-docs/blob/main/docs/build/guides/transactions/simulateTransaction-Deep-Dive.mdx)
explains simulation and assembly. A successful unsigned build or simulation is
not successful submission and is not proof of member authorization.

## Fund accounts and seed circles

Create/fund Testnet accounts outside the AI/editor process. Use
[Stellar's Testnet guidance](https://developers.stellar.org/docs/networks/testnet)
for test XLM and the [Circle faucet](https://faucet.circle.com/) with **Stellar
Testnet** selected for test USDC. Confirm the account's USDC trustline and
authorization before deposits or member transactions. Faucet limits can require
advance preparation; a faucet request is not a pool top-up. Only an actual
authorized `top_up` receipt credits reserve cash. Do not substitute Mainnet assets.

Choose a cohort whose join cutoff has not elapsed and compare every proposed
calendar against the pure Rust calendar helper and stored `circle` rounds from
the exact release. Draft nine requests:

```sh
python3 scripts/ops/rosca_ops.py seed \
  --manifest /tmp/rosca-testnet-manifest.json \
  --cohort 2026-12-01 --namespace rehearsal-1 > /tmp/rosca-seed.json
```

This produces $180/$240/$300 for 6/10/12 months. IDs are deterministic for the
network, contract, cohort and namespace. Reuse the same file for uncertain
retries; a deliberate duplicate circle uses a different namespace. Drafts do
not create any live circle. The stored circle calendar is authoritative.

For a filled circle's successor, select the next cohort strictly after its cohort
whose joining cutoff remains open at the **observed ledger time**:

```sh
python3 scripts/ops/rosca_ops.py successor \
  --after 2026-12-01 --now 2026-11-07T00:00:00Z --duration 6
```

This is a calendar preview, not an automatic circle creation request. The 1st and
15th cohorts retain one-calendar-month openings. Nominal February retains its
month despite a March 1 payout; the deadline stays exactly 172,800 seconds earlier.

## Assessments, joins, payments and refunds

All member/operator requests pass through the generic ABI-validated `request`
command. Supply a JSON object containing the exact arguments from the release
interface. Source must be a public `G...` account. Nested request objects and
integer USDC atomic amounts are serialized exactly; no floating point or
cents-only conversion is performed. For a fresh economic request, derive an ID:

```sh
python3 scripts/ops/rosca_ops.py request-id \
  --manifest /tmp/rosca-testnet-manifest.json \
  --scope top_up --key reserve-deposit-1

python3 scripts/ops/rosca_ops.py request \
  --manifest /tmp/rosca-testnet-manifest.json \
  --abi /tmp/rosca-interface.json --source PUBLIC_G_ACCOUNT \
  --function top_up --arguments /tmp/rosca-top-up.json
```

The top-up file has shape `{"id":"64-lowercase-hex-request-id","amount":"10000000"}`
for 1 USDC. Retry the same identity and arguments after an uncertain submission;
first read its durable receipt. A new ID denotes a new payment. Add `--simulate`
to emit an invocation with `--send=no` instead of `--build-only`. No emitted command
is executed by this tool.

Use the following views before externally authorizing each workflow:

| Workflow | Required review |
| --- | --- |
| Assessment | Current issuing assessor, minimal capacity/status/version, validity at most 90 days; no raw assessment evidence. |
| Join | `eligible_assessment`, `member_profile`, circle/slot calendar and capacity; set `accept_binding=true` only with informed member consent strictly after exit deadline. |
| Contribution | Stored original-period obligation, remaining principal/fee, arrears/loan state and exact atomic amount; payment and monthly capacity are separate. |
| Enrollment refund | Ended enrollment, remaining protected refund and durable receipt; claim derives the stored member and whole amount. |
| Loan repayment | Stored loan/interest and original obligations; principal first, then charges by economic due time; no caller-selected allocation. |
| Lifecycle retry | Current operator, original scheduled boundary, current group completeness/funding and durable execution receipt. |

Member requests remain member-authorized. An operator transaction source alone
does not supply a member's native authorization. Transfer recipient, amount,
default classification and allocation remain contract-derived.

## Durable lifecycle scheduler

Export public contract views into a JSON snapshot with `network`, `contract_id`,
`ledger`, `ledger_timestamp`, current `roles`, `circles`, `groups`, and optional
`extra_actions`. A circle entry is `{circle, roster, activation, enrollments}`;
`circle` is `circle(id)`, `roster` is `circle_enrollment(id)`, and `activation` is
its existing activation record or null. An enrollment entry is `{record, arrears,
loan}` using the corresponding contract views. Group entries are raw funding
group views. The role object uses `administrator_operator`, `assessor`, `guardian`.

Read `circle_count` and every bounded `circle_at` record; independently discover
each deadline's `due_count`/`due_circle` entries. Store the observed count and
completed cursor range in your export. Event indexes alone cannot prove a
complete circle/group/refund set. `registry_complete` in a snapshot is only the
exporter's claim: the tool never promotes it to an onchain settlement permission.

```sh
python3 scripts/ops/rosca_ops.py plan \
  --manifest /tmp/rosca-testnet-manifest.json --abi /tmp/rosca-interface.json \
  --snapshot /tmp/rosca-public-views.json > /tmp/rosca-actions.json

python3 scripts/ops/rosca_ops.py queue \
  --manifest /tmp/rosca-testnet-manifest.json --abi /tmp/rosca-interface.json \
  --actions /tmp/rosca-actions.json --db /tmp/rosca-operator.sqlite3

python3 scripts/ops/rosca_ops.py due \
  --manifest /tmp/rosca-testnet-manifest.json --db /tmp/rosca-operator.sqlite3 \
  --now 2026-12-15T00:00:01Z --limit 100
```

Queue records are immutable by logical `kind/key`. An exact repeat retains its
job and attempt history; conflicting arguments or dates fail. `due` uses the
supplied observed ledger time, economic ordering and persisted bounded retry
backoff. Downtime never changes deadlines, payout dates, penalty clocks or day 90.
Before cutoff, `plan` reports the next refresh time without persisting a premature
membership decision. At/after cutoff it chooses mandatory cancellation when actual
vacancies are three or more; eligible activation is planned without a buffer.
Financial jobs are planned from activated snapshots. It schedules group discovery
strictly after deadlines, bounded discovery
continuations keyed by onchain cursor, funding calls only after complete discovery,
and payouts at their original timestamps. Underfunding causes retries through the
same contract guards; the scheduler cannot supply top-up funds or bypass a group.

After each externally processed batch, refresh views, regenerate actions and
queue the result. Discovery of one cursor cannot confirm later cursors. An
incomplete group's payout attempts remain blocked by the contract. `attempt`
records a draft/failed attempt and exponential retry backoff. `observe` records
a transaction hash plus an external operator's reported outcome as
`operator_observed_success` or pending; it does **not** verify that transaction
against a chain or prove it executed the intended job. Cross-check the actual
transaction, contract receipt and post-state before recording success.

Loan/refund/TTL work can also be supplied in `extra_actions` with this shape:

```json
{
  "kind": "maintenance",
  "key": "opaque-record-and-maintenance-window",
  "source": "PUBLIC_G_ACCOUNT",
  "function": "extend_circle",
  "arguments": {"id": "64-lowercase-hex-circle-id"},
  "due_at": 1794009600,
  "economic_at": 1794009600
}
```

Each extra action is checked against the actual release ABI. Refresh loan-period
and refund-group views for subsequent actions; do not invent repayment debts or
choose refund recipients offchain. The tool does not grant a keeper role: initial
lifecycle execution uses the current combined administrator/operator account.

## Events, reports and alerts

The event poller ingests one bounded RPC page per invocation, atomically saving
successful contract events and the provider's opaque cursor in SQLite. Begin with
the deployment ledger, then resume without `--start-ledger`:

```sh
python3 scripts/ops/rosca_ops.py events \
  --manifest /tmp/rosca-testnet-manifest.json --db /tmp/rosca-operator.sqlite3 \
  --start-ledger DEPLOYMENT_LEDGER --limit 100

python3 scripts/ops/rosca_ops.py report \
  --snapshot /tmp/rosca-public-views.json > /tmp/rosca-alerts.json
```

The poller rejects ledger regression, conflicting event IDs and detectable
retention gaps. A long interval with no events can produce a conservative gap
stop because the provider cursor's coverage is opaque; preserve the journal,
recover provider/archive history and reconcile persistent views before resuming.
It never silently discards old history or claims event completeness. RPC event
history has a bounded retention window; continuously archive events for longer
history ([official ingestion guide](https://github.com/stellar/stellar-docs/blob/main/docs/build/guides/events/ingest.mdx),
[getEvents reference](https://github.com/stellar/stellar-docs/blob/main/docs/data/apis/rpc/api-reference/methods/getEvents.mdx)).

Reports require `custody` and include exported `groups`, `arrears`, `refunds` and
`loans`. They check the four funded cash buckets against controlled cash and
actual token backing. Receivables and unallocated transfers remain separate.
Each group's shortfall uses its explicit view value or remaining pool requirement
minus available pool cash; these per-group amounts are **not** independently
spendable promises of the same reserve. Refresh after every reservation/top-up.
Missing fields or incomplete exports cannot justify settlement.

An external monitoring service can consume the JSON `alerts` array to notify the
operator. This repository supplies the report stream, not messaging credentials,
automatic top-ups or an already-running hosted alert service.

## TTL, archival and reset recovery

Maintain code/instance and every outstanding persistent obligation, circle,
assessment, enrollment, episode, group, claim, loan, top-up and retry receipt.
Use the bounded `extend_*` entrypoints exposed by the release ABI. A receipt is
still needed after payment to prevent replay; archival does not make its ID free.
Record due ledger sequences separately from economic Unix timestamps: TTL is
measured in ledgers, and financial boundaries remain measured in seconds.

Before TTL expires, schedule maintenance using the network's actual TTL limits
and observed ledger sequence. For code/instance, prepare `stellar contract extend`
with the contract ID, reviewed `--ledgers-to-extend`, public source and
`--build-only`. For complex persistent keys, use exact base64 XDR from the
reviewed storage schema with `--key-xdr`; do not guess symbolic keys. If archived,
simulate restoration and prepare `stellar contract restore ... --build-only`
through the external operator workflow before accessing the record. Keep the
restoration transaction and subsequent financial call as distinct observations
([official state archival guidance](https://developers.stellar.org/docs/learn/fundamentals/ledger/state-archival)).

After a Testnet reset, preserve old evidence/journals, prepare a fresh deployment
and new manifest/journal, then replay reviewed seed/setup requests as separately
authorized actions. Do not treat missing post-reset receipts as permission to
reuse old liabilities. Public Testnet runs real ledger time and may reset; a
short rehearsal does not establish day-90 or 6/10/12-month completion.

## Local tool verification

```sh
python3 -m unittest discover -s scripts/ops -p 'test_*.py'
```

These tests exercise the operational planner/journal, not a live deployment,
real authorization signatures or the RoSCA contract's financial lifecycle.

## Final lifecycle API and retries

`plan` consumes current `loan` and `default` views inside each exported enrollment,
plus `refund_batches`, `refund_assignments`, `default_records` and
`default_refund_receipts` at snapshot level. Loan catch-up retains its scheduled
30-day period cursor; refund discovery retains the full fixed snapshot cursors.
Export `RefundBatchKey` exactly as returned by the release interface. Normal
refund discovery must finish before payout readiness can be asserted. Use
`funding_status(deadline)` for combined payout/refund requirements: an incomplete
snapshot is not a complete aggregate report.

A successful `fund_group_circle` or `fund_refunds` transaction can still leave the
group underfunded. These funding jobs remain pending after a successful external
observation. Retire them from refreshed fully funded views, and retry after real
top-up funds arrive. Transaction success and financial completion are separate.

Bounded maintenance entry points cover circle/deadline indexes, groups, payouts,
default records/indexes, loan records, individual interest entries and repayment
receipts, in addition to the earlier assessment, enrollment and payment paths.
Maintain all historical retry identities and outstanding liabilities. Restoring an
archived entry through simulation/restoration precedes using it; archival is not
permission to recreate a financial identity. Retain an offchain inventory of
maintenance keys from creation events and complete onchain index pages.

## Compact ABI reads and responses

Use the friendly aliases in `config/abi-aliases.json` with `request`, including
`roles`, `obligation`, `funding_status` and the `extend_*` maintenance operations.
The tool validates their names/arguments against the exact exported release
interface, then emits the tagged ScVal request automatically. Do not call removed
quote entry points. Decode raw CLI response JSON with:

```sh
python3 scripts/ops/rosca_ops.py decode --function circle --input /tmp/rosca-circle-raw.json
```

Keep USDC amounts as integer atomic-unit strings. The pinned CLI's Val encoding
is documented by its [primary parser source](https://github.com/stellar/stellar-cli/blob/v28.1.0/cmd/crates/soroban-spec-tools/src/lib.rs).
Distribute the schema sidecars with all three WASMs. A missing schema or malformed
positional record is an error, never a reason to guess an account or amount.

The pinned CLI's [deployment implementation](https://github.com/stellar/stellar-cli/blob/v28.1.0/cmd/soroban-cli/src/commands/contract/deploy/wasm.rs)
skips upload when `--build-only` is present; the separate upload drafts are
therefore required. Both commands use public account sources and preserve the
reviewed file hashes. A build-only result is unsimulated transaction XDR, not an
approval or signature; preflight, assembly and actual signing remain external.

The checked-in [Phase 16 release inventory](../config/testnet-release.json) and
[deployment draft](../config/testnet-deployment-draft.json) are concrete review
artifacts. Public identities were generated, but account funding and all
upload/create commands remain unexecuted. Use the associated
[scenario matrix](evidence/0034-phase-16-scenarios.md) to record actual hashes,
ledger times and observed behavior after specific authorization.

Loan interest and repayment lifecycle events now originate at the loan manager.
Schema-3 event ingestion filters the exact core, reserve and loan-manager IDs.
The SQLite binding includes all three code hashes/IDs; a changed manager cannot
silently reuse an existing release journal. Public core loan reads and payment
entry points retain their signatures; only the constructor adds `loans`. No
manager endpoint authorizes a member to bypass core obligations or reserve cash.

The current schema-3 inventory was finalized on 2026-11-08 and pins artifact
source commit `42a5467`. All three hashes matched a clean offline build of that
commit. See the [current preparation evidence](evidence/0036-three-contract-release-preparation.md)
for exact expected IDs, six unsigned steps, validation and pending public gates.
The former pair's expected IDs/drafts were never deployed and are superseded.

## Approved isolated faucet rehearsal

The user approved a separate 18-USDC six-month Testnet circle and the specific
deployment/payment/refund broadcasts on 2026-11-08. Its default-off
`testnet-rehearsal` build feature and separate
[release manifest](../config/testnet-rehearsal-release.json) preserve the standard
release inventory. Five members take slots 2–6; slot 1 is reserved for pool
ownership at activation. See [decision 0040](decisions/0040-isolated-testnet-rehearsal.md).

Build the core in its separate target directory, retain the reviewed reserve and
loan-manager bytes, and export the isolated core ABI. The dedicated
[runner](../scripts/testnet/rehearsal.py) requires the reviewed public account
inventory and local CLI aliases. It never reads private identity files. Its
`simulate` and `inspect` phases are read-only. The user-authorized execution is:

```sh
python3 scripts/testnet/rehearsal.py deploy --execute
python3 scripts/testnet/rehearsal.py inspect
python3 scripts/testnet/rehearsal.py smoke --execute
```

The approved immediate run is complete. To verify its current balances without
repeating any financial request, use:

```sh
python3 scripts/testnet/rehearsal.py reconcile
```

This read-only phase writes
[`testnet-rehearsal-final-balances.json`](../config/testnet-rehearsal-final-balances.json)
and checks the completed preactivation custody/wallet state against all six
20-USDC grants. The original signed execution journal remains unchanged.
Later activation or payout changes that expected state, so switch to the normal
authoritative lifecycle views once those real-date operations occur.

The smoke phase explicitly covers a 20-USDC pool top-up, minimal synthetic
capacity claims, five joins, all 30 installments, payment retries, conflicting-ID
and early-lifecycle rejections, and a disposable 0.10-USDC exit/refund/retry.
It journals public commands, results and actual transaction confirmations,
validates local aliases against public signer addresses, and reuses stable
financial IDs. Uncertain transaction hashes require confirmation before retry;
a CLI timeout without a recoverable hash requires onchain reconciliation.
The separately authorized runner does not add signing to the unsigned planner.

The November 1 cohort's next boundary is November 15, 2026 at 00:00 UTC
(03:00 Nairobi). At/after cutoff, finalize the main circle, explicitly complete
its fully prepaid enrollments, and finalize mandatory cancellation of the empty
disposable circle. Its exit refund must already be settled or remain protected.
Activation does not fund a payout by itself. The first deadline is November 28,
with lateness strictly afterward; the first payout date is November 30 at
00:00 UTC. Use the existing unsigned scheduler and authoritative onchain views
for later full-group funding and payouts. No scheduler is installed by this
rehearsal; public dates and later transaction authorization still apply.

The [future action inventory](../config/testnet-rehearsal-follow-up.json) contains
19 ABI-checked unsigned commands and six later funding-index resolution steps.
It uses the actual stored calendar. Funding calls take a group `index`, which
must be resolved for the main circle from authoritative views at that deadline;
the inventory deliberately leaves those calls without an executable command.

## Local full-lifecycle audit at standard amounts

Run the existing full-lifecycle matrix using mock USDC and all three pinned
standard release WASMs:

```sh
python3 scripts/local/lifecycle_audit.py run --mode wasm
```

This covers 180/240/300-USDC payouts, 6/10/12-month durations and both cohorts:
18 fully enrolled on-time scenarios, including leap-February scheduling, plus
three 180-USDC/six-month cases: slot 1 vacant, default before payout, and default
after payout followed by loan repayment. This gives 21 scenarios by default.
The default-off
18-USDC rehearsal feature is not selected. No real network call, signing key,
faucet claim or transaction broadcast is involved. The SDK uses synthetic
addresses, a token double at the Testnet USDC identity and mock authorization.
Any enrolled slot 1 is explicitly seeded with two prior completions; the vacant
slot-1 case creates no member for that position. The initial pool top-up
of 10,000 mock USDC is a fixture choice, not an activation requirement.

Output is created in a new directory under `target/local-lifecycle-audit/`;
`latest.json` identifies the newest successful run and its ZIP/manifest hashes.
Open the run's `README.md` for all scenarios, then its `scenarios/*.md` details.
Each scenario also has full-address member/activity CSVs, original JSONL and a
hash-chained JSONL stream containing receipts, actual protocol events, observed
mock auth trees, all actor balances and all reserve buckets after every action.
Mock token movements are reconstructed independently from observed balances.

The report verifies supply conservation, exact fee/reward allocation, deadline
equality, payout recipients/dates, retry equality/no second transfer, retained
capacity, member completion and final cleared liabilities. The normal fixture
clock changes timestamps only; fixed ledger sequence does not model archival
or TTL aging. Vacancy/default cases additionally record immutable default
snapshots, per-period pool coverage, full group readiness, refund and loan
settlements/retries and original obligations at the end. Pool-owned payouts are
internal recoveries and are counted separately from external member transfers.
The pre-payout replaced member does not receive completion credit. The
post-payout member repays principal and charges before completion. Other
arrears/default/loan/auth fault tests remain in the native suite.

Verify a completed bundle without running contracts again:

```sh
python3 scripts/local/lifecycle_audit.py verify target/local-lifecycle-audit/RUN_DIRECTORY
```

For an extracted ZIP, run `python3 tools/scripts/local/lifecycle_audit.py verify .`
from its directory. Verification uses the bundled schema and helper snapshots.
The manifest anchors every captured file, including source, standard WASM bytes
and console output. Captured worktree sources identify the current harness and
native reference; the supplied prebuilt WASMs retain their original release
manifest provenance. Hash chains are integrity aids, not signatures or proof of
an independent audit.

`--mode native` selects the same matrix in native Rust. Use `--suite adverse`
for just the three new cases or `--suite on-time` for the original 18. The
three adverse cases use 180 USDC, six months and the February 1, 2028 cohort;
they do not claim all default combinations across amounts/durations/cohorts.
For example:

```sh
python3 scripts/local/lifecycle_audit.py run --mode wasm --suite adverse
```

`--scenario NAME` is an
explicit single-case probe; its report declares the reduced coverage. Neither
mode changes protocol product rules or advances the actual Testnet calendar.
