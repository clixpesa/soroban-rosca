# 0037: Testnet faucet rehearsal and account preparation

Date: 2026-11-08 (Africa/Nairobi)
Status: account funding and trustlines confirmed; RoSCA integration incomplete

Historical preapproval snapshot. The later approvals, completed Circle grants,
isolated deployment and live checks are recorded in
[evidence 0038](0038-isolated-testnet-rehearsal.md).

The user requested preparation and execution of a Testnet test, opening the
[Stellar faucet guidance](https://developers.stellar.org/docs/tools/quickstart/faucet)
and [Circle faucet](https://faucet.circle.com/) in Brave, generating all member
addresses, and keeping every member's complete scheduled contributions within
20 USDC. The two requested tabs were opened in Windows Brave through an approved
PowerShell invocation. Opening a faucet page is not evidence of a USDC claim.

## Actual public account actions

The [public account inventory](../../config/testnet-smoke-accounts.json) contains
the three previously generated role accounts and five newly generated member
accounts for proposed six-month slots 2–6. Private material remains in the
Stellar CLI identity store; preparation scripts did not read signing material.
No private keys or assessment documents are included in the public inventories.

All eight accounts received a Friendbot grant of **10,000 Testnet XLM each**.
The [funding observations](../../config/testnet-smoke-funding.json) retain every
public account, Friendbot transaction hash and initial balance. Those balances
describe the funding observation before subsequent trustline transaction fees.

Native Circle-issued Testnet USDC trustlines were then signed and submitted for
the combined administrator/operator and all five proposed members. Horizon
confirmed all six trustlines as authorized. The
[trustline observations](../../config/testnet-smoke-trustlines.json) retain their
transaction hashes and observed ledger information. The configured issuer is
`GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5`, corresponding to
[Circle's official Stellar Testnet asset listing](https://developers.circle.com/stablecoins/usdc-contract-addresses).
The assessor and guardian do not need member/pool USDC for this preparation and
have no trustline claim recorded here.

All six observed USDC balances remain **0.0000000**. No successful Circle faucet
claim, USDC transfer into the reserve, or `top_up` receipt has been recorded.
Trustline creation is an actual signed Testnet account transaction; it does not
establish successful RoSCA contract authorization or deployment.

One ordinary Circle faucet form submission requested 20 USDC on Stellar Testnet
for proposed member slot 2. The site reported:

> We detect unusual traffic from your request. Please verify that you are not a bot and submit again.

It presented human verification. The process stopped without interacting with
the reCAPTCHA, automatically retrying, or submitting other member/operator claims. Horizon
subsequently still showed zero USDC for that address. The
[Circle trial receipt](../../config/testnet-smoke-circle-faucet.json) records
the form result and the outstanding human action. The normal
[faucet UI](https://faucet.circle.com/) states a limit of **20 USDC per address
per blockchain every two hours**, not a lifetime 20-USDC cap.

## Live reads and release checks

The [public preflight observation](../../config/testnet-smoke-preflight.json)
records the Testnet passphrase, a healthy RPC and protocol **30**. Its latest
ledger observation is sequence **5,619,205**. A read-only invocation of the
native USDC SAC at
`CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA`, using
`stellar contract invoke ... --send=no -- decimals`, exited successfully and
returned **7**. This simulated metadata read was not submitted as a transaction.

The existing release artifacts were read and hashed without rebuilding them:

| Artifact | Bytes | SHA-256 |
|---|---:|---|
| `rosca.wasm` | 125985 | `9fa988f94dbfe592ad9a3a8572fb484af6a0aa67252bb6a6da2013450feda362` |
| `rosca_reserve.wasm` | 13447 | `51fec0b3c59ff33598627ecd75a74cf7732413a3b5ce850cd2593200fe71a78e` |
| `rosca_loans.wasm` | 16112 | `06aa0bcbdda101cc5b13d4c1b4aa2954d2645df284353191df210bb3412bc625` |

All three match [the current release manifest](../../config/testnet-release.json),
as do the five ABI sidecars. No WASM build or dependency upgrade was performed
for these checks.

Automatic approval review rejected the proposed three-artifact upload simulation
before it executed: sending internal WASM bytes to the public Testnet RPC
required specific artifact-exposure approval. That approval was requested and
remains pending. No successful upload simulation, code upload, deployment or
protocol-30 compatibility of the RoSCA artifacts is claimed. The metadata read
above does not establish compatibility of those artifacts.

## Existing local checks actually performed

| Command | Observed result |
|---|---|
| `python3 scripts/ops/check_abi.py` | Passed: 41 records, 61 aliases, 79 errors match |
| `python3 -m unittest discover -s scripts/ops -p 'test_*.py'` | Passed: 32 cases |
| `cargo test --workspace --locked` | Passed: 45 RoSCA cases, 0 failed; 1 exact-WASM full-duration case intentionally ignored by default; reserve/loans have 0 standalone cases |

The Rust suite took 75.79 seconds and completed the native full-duration/cohort
histories. Existing dead-code warnings were emitted. No new tests were added;
the ignored exact-WASM case and prior release-WASM regression suite were not
rerun. These checks are local evidence, separate from the funded accounts and
confirmed trustlines.

The public JSON files parsed successfully. Their reconciliation found eight
unique Friendbot hashes, six Horizon-confirmed successful trustline transactions,
and five proposed member totals equal to six times each listed installment.
`git diff --check` passed. These consistency checks do not establish USDC receipt
or live RoSCA execution.

## Budget and calendar limits

The current $180 minimum payout prevents a full member schedule fitting the
requested 20-USDC budget. The cheapest supported full schedule is $165.60
($180, 12 months, slot 12). A separate $18 six-month Testnet-only proposal would
place five fresh members in slots 2–6 with totals $19.80, $19.26, $18.00, $17.64
and $17.28, leaving slot 1 pool-owned. That proposal changes the allowed payout
grid and has **not** been approved or implemented. See
[decision 0039](../decisions/0039-testnet-faucet-budget.md). No financial code,
protocol plan or AGENTS.md rule was changed.

The [conditional scenario plan](../../config/testnet-smoke-plan.json) records
the proposed calendar, atomic-unit installments, members and pool totals. Its
gross scheduled pool requirement is $19.08: $18 of vacancy principal plus $1.08
of member discounts, before considering recovery or fee receipts. No pool funds
have been received or credited. The proposed member totals exclude unscheduled
late/default charges and XLM fees and assume on-time contributions. Existing
guards can permit full installment prepayment after the cohort starts; this does
not move activation, deadline or payout timestamps.

For a November 1, 2026 six-month cohort, the existing real calendar has the exit
deadline on **November 13 at 00:00 UTC**, joining cutoff on **November 15 at
00:00 UTC**, first contribution deadline on **November 28 at 00:00 UTC**, first
payout on **November 30 at 00:00 UTC**, and last payout on **April 30, 2027 at
00:00 UTC**. These times are 03:00 in Africa/Nairobi. Joining remains strictly
before cutoff; the allowed exit boundary is inclusive. Public ledger time cannot
be accelerated to finish that lifecycle today.

No circle, assessment, enrollment, contribution, activation, pool commitment,
payout, refund or loan transaction has been recorded by this rehearsal. Further
work depends on the unresolved budget choice, human completion of Circle's
verification and actual USDC receipt, artifact-exposure approval and sequential
deployment preflight. Full-duration live testing, archival recovery and
formal-default entitlement restoration retain
their earlier evidence gaps. Phase 16 remains incomplete.

## Files recording this work

- `config/testnet-smoke-accounts.json`
- `config/testnet-smoke-funding.json`
- `config/testnet-smoke-trustlines.json`
- `config/testnet-smoke-preflight.json`
- `config/testnet-smoke-plan.json`
- `config/testnet-smoke-circle-faucet.json`
- `config/README.md`
- `config/testnet-roles.json` (funding status)
- `docs/decisions/0039-testnet-faucet-budget.md` and its index
- `docs/evidence/0037-testnet-faucet-rehearsal.md` and its index
- `docs/status.md`

The public inventories and observations are operational evidence. The previously
prepared release manifest and deployment/launch drafts remain unchanged and do
not represent a deployed circle.
