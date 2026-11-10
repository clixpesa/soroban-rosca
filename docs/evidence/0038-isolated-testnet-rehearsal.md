# 0038: Isolated $18 Testnet rehearsal

Executed: 2026-11-08 (Africa/Nairobi)
Documentation reviewed for finalization: 2026-11-10 (Africa/Nairobi)
Status: immediate live checks complete; real-date lifecycle pending

The saved execution completed on **2026-11-08 at 07:20:31 UTC** (10:20:31
Nairobi). The November 10 review finalizes that run's evidence; it does not
represent a new financial run or later activation/payout execution.

The user explicitly selected a separate $18 six-month Testnet circle after
reviewing the conflict between a 20-USDC grant and the standard $180 minimum.
They approved public upload simulations, then specifically authorized the six
deployment transactions, a 20-USDC pool top-up, five synthetic eligibility
claims and member enrollments, all thirty scheduled installments, payment
retries, and a disposable 0.1-USDC exit/refund/retry check. See
[decision 0040](../decisions/0040-isolated-testnet-rehearsal.md).

This record supersedes the pending-choice, pending-simulation and zero-USDC
position in [the earlier account-preparation snapshot](0037-testnet-faucet-rehearsal.md).
It distinguishes successful faucet funding, simulation, confirmed transactions,
and the lifecycle work that still requires future real dates.

## Isolated financial configuration and build

The default-off `rosca/testnet-rehearsal` feature admits exactly an 18-USDC
six-month payout in addition to the existing standard configurations. Ordinary
builds retain the $180 minimum, $60 step, $24,000 maximum and nine initial
templates. Existing Testnet passphrase and native Circle asset checks remain
enforced. The percentage schedules, six slots and rounds, first-slot experience
rule, custody, refund/default/loan rules and calendar are unchanged.

Five fresh members are assigned slots 2–6. Slot 1 stays vacant until eligible
activation can record it as a pool-owned position; no first-time member bypass
or fabricated completion history is used.

| Slot | Each of six installments, USDC | Full scheduled member payment, USDC | Grant remaining after payment, USDC |
|---:|---:|---:|---:|
| 2 | 3.30 | 19.80 | 0.20 |
| 3 | 3.21 | 19.26 | 0.74 |
| 4 | 3.00 | 18.00 | 2.00 |
| 5 | 2.94 | 17.64 | 2.36 |
| 6 | 2.88 | 17.28 | 2.72 |

The five schedules total **91.98 USDC**, including 3.06 of service fees.
Their contribution principal totals 88.92 after 1.08 of promised discounts.
The gross scheduled pool requirement is **19.08 USDC**: 18 of vacant-slot
principal and 1.08 of discounts, before recoveries or collected fees. Unscheduled
late/default charges are outside the on-time 20-USDC member budget. XLM pays
network fees separately. Amounts use integer USDC units at seven decimals.

The isolated build actually completed with:

```sh
CARGO_TARGET_DIR=target/testnet-rehearsal bash scripts/build.sh --package rosca --features testnet-rehearsal --out-dir target/testnet-rehearsal/artifacts
```

| Rehearsal artifact | Bytes | SHA-256 |
|---|---:|---|
| `rosca.wasm` | 126056 | `fe1c0a85bd4e97f84cb41f52aca78cead9a490e7b8edf31b823f3aa393b86e19` |
| `rosca_reserve.wasm` | 13447 | `51fec0b3c59ff33598627ecd75a74cf7732413a3b5ce850cd2593200fe71a78e` |
| `rosca_loans.wasm` | 16112 | `06aa0bcbdda101cc5b13d4c1b4aa2954d2645df284353191df210bb3412bc625` |

The [rehearsal release inventory](../../config/testnet-rehearsal-release.json)
records the exact artifacts, five ABI sidecar hashes, new salts and immutable
constructor bindings. Its `source_commit` identifies base commit
`056c1721cd1640ece2492296b3531743377dcd4d`; the declared modified worktree
source hashes identify the sources that actually produced the feature artifact.
It is not represented as a build of an unmodified committed tree.

All three earlier standard release artifacts and their hashes were preserved.
The standard core remains 125,985 bytes with hash
`9fa988f94dbfe592ad9a3a8572fb484af6a0aa67252bb6a6da2013450feda362`.
The existing reserve and loan artifacts are reused without financial changes.
No existing deployed contract is upgraded.

## Faucet funding actually confirmed

All eight role/member accounts received Friendbot XLM, and the operator and
five members established authorized native Circle USDC trustlines as recorded
in the [XLM receipts](../../config/testnet-smoke-funding.json) and
[trustline receipts](../../config/testnet-smoke-trustlines.json).

The operator and all five members subsequently received **20.0000000 native
Testnet USDC each: 120 USDC total**. The ordinary Circle form was used in a
separate disposable Brave profile. The first automated form submission reached
visible human verification and stopped. The user then completed every visible
verification and submission; the next public address was filled only after its
predecessor's grant was verified on official Horizon. No challenge was solved
programmatically and no undocumented faucet API was used.

| Recipient | Incoming payment time, UTC, 2026-11-08 | Confirmed transaction |
|---|---|---|
| Member, slot 2 | 06:38:47 | [a151d1f5…10f44d68](https://horizon-testnet.stellar.org/transactions/a151d1f579429238d27341f7538d65453fc1acd2621f119ea1a52ab410f44d68) |
| Member, slot 3 | 06:41:52 | [7706b730…39f04ee](https://horizon-testnet.stellar.org/transactions/7706b730a6118c54407cd291ecb12d975c5d3a55657162fb5f70ca7df39f04ee) |
| Member, slot 4 | 06:43:52 | [700f4d4f…4d36120](https://horizon-testnet.stellar.org/transactions/700f4d4f8920cb92318c9729badce34d7a36c24d7dccbd77d88e484474d36120) |
| Member, slot 5 | 06:44:57 | [acc206d6…ef2bc8b](https://horizon-testnet.stellar.org/transactions/acc206d689a4e53afbd9e61e522edc0d22984a2ce839956f92d83f54bef2bc8b) |
| Member, slot 6 | 06:45:52 | [6562a482…0e874d](https://horizon-testnet.stellar.org/transactions/6562a48255b209508566486e2271838fb8dab0dd600d39c75c9347c5e90e874d) |
| Administrator/operator | 06:47:32 | [03a7b01a…c343f28](https://horizon-testnet.stellar.org/transactions/03a7b01a3314363282ee4a821401aa3e2d8e3d7af31e70443a334c7c1c343f28) |

The [Circle funding receipt](../../config/testnet-smoke-circle-faucet.json)
retains all public addresses, official Horizon balances at grant verification,
incoming transaction hashes and timestamps. Its initial failed `trial` remains
a historical observation; `claims` and `all_six_recipients_funded` record the
subsequent successful funding. Faucet balances precede contract payments and
must not be treated as current balances after those payments.

The native asset issuer is
`GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5`, listed in
[Circle's official contract-address documentation](https://developers.circle.com/stablecoins/usdc-contract-addresses).
The reviewed SAC is
`CBIELTK6YBZJU5UP2WWQEUCYKLPU6AUNZ2BQ4WWFEIE3USCIHMXQDAMA`.
Public preparation scripts did not read signing material or personal assessment
documents. The synthetic eligibility claims are Testnet fixtures, not actual
bank/mobile-money assessments.

## Local validation and public simulations actually performed

Three focused feature-enabled rules cases passed: ordinary payout-grid
boundaries, the exact six-month 18-USDC exception and complete atomic-unit
member-budget reconciliation. Two focused default-build cases passed, including
rejection of the rehearsal payout. These are the checks specifically run for
the feature. The earlier 45 native cases, 32 operations cases and ABI check are
recorded in [evidence 0037](0037-testnet-faucet-rehearsal.md); the full historical
exact-WASM lifecycle suite was not rerun for this feature.

After explicit artifact-exposure approval, all three existing standard artifact
upload simulations succeeded against public protocol-30 Testnet. Their actual
results are in [the refreshed preflight](../../config/testnet-smoke-preflight.json).
The earlier automatic-review rejection did not remain a block after this
approval. All three isolated-rehearsal artifact upload simulations also
succeeded, as recorded in
[the rehearsal simulations](../../config/testnet-rehearsal-simulations.json).
Those simulations did not broadcast transactions and establish only the
simulated upload behavior, not successful constructors or financial calls.

## Public execution completed on November 8

The six [deployment steps](../../config/testnet-rehearsal-deployment.json)
upload and construct reserve, loan manager and core in dependency order. Reserve
and loans bind the prederived future core. The instance identities are:

| Component | Rehearsal contract ID |
|---|---|
| Core | `CBBIVE3ME3OUTYXE2KZPZAGJAXPYEATS6Q4RASZRAR4ZB6JNCUC2RTR3` |
| Reserve | `CBEZYVCBJOO7HAWMH7OQQ7SY5VRUCCIZNUG5EKMQKFIIPYHTX25UNST2` |
| Loans | `CBICVWPQPEWZSYB3LMA23VIH3USFOKX5IT3LGCK5EPJMDXUCQDVCKQMI` |

The [execution journal](../../config/testnet-rehearsal-execution.json) records
actual public commands, successful transaction hashes, network confirmations,
read observations and checks. The completed journal confirms all six deployment
transactions:

| Operation | Confirmed `SUCCESS` transaction |
|---|---|
| Reserve code upload | [75371962…5e1c760](https://horizon-testnet.stellar.org/transactions/753719621db28008c82483246b1a34ca87e8629c8d58b33d49e6db18b5e1c760) |
| Reserve construction | [a1ff4186…c7cfe6e9](https://horizon-testnet.stellar.org/transactions/a1ff418617c86b26d55aa778600d86336ec665efd56f1c1a49b126afc7cfe6e9) |
| Loans code upload | [e8cb2158…6065952](https://horizon-testnet.stellar.org/transactions/e8cb21583a9ae067d151770e065375e8e8c88cbcf046c4d34da0895896065952) |
| Loans construction | [7257e92e…17a4d19](https://horizon-testnet.stellar.org/transactions/7257e92eeaba9d38628da647c0790056d6fa508e8bed0d402b2b6aa8f17a4d19) |
| Core code upload | [e87153ba…cfa55d5d](https://horizon-testnet.stellar.org/transactions/e87153ba63ef18fe13f0970ac5c000f7dd3ee70d89237d975104d262cfa55d5d) |
| Core construction | [68478b38…ca6f414d](https://horizon-testnet.stellar.org/transactions/68478b38a9fdc75fffb516d1c5992726d21e4353ca2e78c585d91135ca6f414d) |

Core construction was confirmed in ledger 5,619,425. Initial public simulated
views returned the reviewed asset identity and seven decimals, all three role
accounts, the expected reserve and loan-manager bindings, zero circles and zero
controlled/actual reserve cash without a backing shortfall. These reads are
recorded without transaction hashes because they were not submitted.
Independent [deployed-code reads](../../config/testnet-rehearsal-chain-code.json)
returned the exact reviewed core, reserve and loan-manager WASM hashes, with all
three matches recorded as true. An unsigned/simulated request is not counted as
a submitted result.

The main circle was created in confirmed transaction
[e5f7e161…704a32af](https://horizon-testnet.stellar.org/transactions/e5f7e16157575506a28d749d39b84412baa6b4828b0a55a8f4ad8fe0704a32af).
Its persistent circle ID is
`bb9bf9d758ec2422fb3566d62d93e8ddb685f474545964693898ca04869ec1cd`.
The operator's **20-USDC pool top-up** was then confirmed in transaction
[d208dc3b…0b93664a](https://horizon-testnet.stellar.org/transactions/d208dc3bd0fa85e0f96f3972e2937ab33264f73b93a24eeb102845850b93664a),
with the stored receipt recording 200,000,000 atomic units. This establishes an
actual contract top-up, beyond the earlier faucet grant. The subsequent member
payments and disposable refund checks also completed successfully.

The first assessment command was rejected by the pinned CLI's local argument
parser because its nested `u64` timestamps and version used JSON strings.
The journal preserves it as `assessment:2:cli-string-input-rejected`, with
nonzero CLI exit status and no transaction hash. No assessment transaction was
signed or broadcast for that attempt; this was not a failed onchain transaction.
The request encoding was corrected to JSON numbers for those fields. The
corrected read-only assessment simulation passed, and the actual first
assessment and slot-2 enrollment were then confirmed before member payments
continued. No contract rule, assessment economics or artifact changed for this
correction.

### Transaction and check totals

The journal contains **80 operation records**: **59 confirmed successful signed
transactions**, 17 successful read-only operations, three expected simulation
rejections and the one local CLI parser rejection described above. Every stored
confirmation for the 59 signed transactions has network status `SUCCESS`.
The 17 read-only successes and four unsubmitted rejected commands are not
counted as chain transactions. These totals exclude the separately recorded
faucet grants and trustline/account-funding transactions.

| Confirmed signed operation | Count |
|---|---:|
| Artifact uploads and contract constructions | 6 |
| Main and disposable circle creation | 2 |
| Pool top-up | 1 |
| Synthetic assessment issuance | 5 |
| Main and disposable member enrollments | 6 |
| Main scheduled installment payments | 30 |
| Exact main payment retries | 5 |
| Disposable partial contribution | 1 |
| Allowed disposable enrollment exit | 1 |
| Whole protected refund and exact retry | 2 |
| Total | 59 |

All **92 recorded operational checks passed**. They cover bindings and deployed
code, all thirty payment amounts and principal/fee components, five exact
payment retries, five complete paid schedules and wallet remainders, protected
custody, proportional partial-payment allocation, exit capacity isolation,
refund settlement/retry and final main/disposable liabilities. These are the
live run's assertions, separate from the Rust and operations suites above.

### Main member payments and rejected early actions

All five synthetic assessments and main enrollments were confirmed. Each member
paid all six installments in period order, totaling 19.80, 19.26, 18.00, 17.64
and 17.28 USDC for slots 2–6. Each first installment was retried with the same
request identity: the receipt remained identical and the wallet balance did not
change again. The thirtieth main payment was confirmed in transaction
[335ad5c5…8e3870f2](https://horizon-testnet.stellar.org/transactions/335ad5c5c8e02c78dfd8c883c57d217121e199cdff37c003311a6fce8e3870f2).

All five main enrollment views retained their exact full member-paid and
refundable totals, `Enrolled` status and `completed: false` before cutoff.
Prepayment did not prematurely grant completed-circle history or release their
scheduled monthly capacity. The main roster retained five real members and
91.98 USDC of escrow.

Three deliberately invalid calls were rejected during simulation, without
signing or broadcasting: reuse of a payment identity with a changed amount,
activation before cutoff and enrollment completion before cutoff. The journal
marks them `EXPECTED_REJECTION`, with no transaction hashes. No early activation
or completion was performed.

### Partial payment, allowed exit and whole refund

The disposable circle ID is
`60c7571aed43720605ceaafb7d47865d3b98e5595e15fd6d6062f3027ee28843`.
Slot-2 member `GBIV762G4SER3G7FYGSLOPWOWQJWH5UJPZUXN5ENWCN7HIUAYURYDO5E`
joined it and paid **0.1000000 USDC** in transaction
[3f7ae85c…9f2587b](https://horizon-testnet.stellar.org/transactions/3f7ae85c284e49ad0e5e987dc53bf7df26e7491af8627187eb9a803ce9f2587b).
The stored proportional allocation was 909,090 atomic units of principal and
90,910 of service fee, summing exactly to the 1,000,000 units received.

The allowed exit succeeded in transaction
[3c40900a…91e87a05](https://horizon-testnet.stellar.org/transactions/3c40900a3f3021cd603f07d3dd68b529c717fed74a8169ff7b6ebcf291e87a05).
The live capacity check confirmed that it released only this disposable
enrollment's reservation, preserving the main enrollment's original monthly
reservations and completed-circle count.

The whole **0.1000000-USDC refund**, including its paid service-fee component,
settled once in transaction
[ec95e63f…662a42c4](https://horizon-testnet.stellar.org/transactions/ec95e63f697c3449c0e104eb762deb9322e2dddfdc1cc75b39456171662a42c4),
ledger 5,619,746. Its exact retry succeeded in transaction
[f25cf0b0…ea8af806](https://horizon-testnet.stellar.org/transactions/f25cf0b09b6789ea57e309a00961ed3b92e46bc7503b7f9c2378f87eea8af806),
ledger 5,619,752, returning the original receipt and settlement timestamp without
a second transfer. The member's wallet returned to its 0.20-USDC main-schedule
remainder. The exited enrollment records 0.10 refunded, zero refundable cash
and zero refund due; its circle roster has no remaining members or cash
liability. History remains stored.

### Reconciled custody at completion

The saved final custody equals the custody after main prepayment; the disposable
refund restored every bucket exactly:

| Custody field | USDC |
|---|---:|
| Actual reserve token balance | 111.98 |
| Controlled cash | 111.98 |
| Pool cash | 20.00 |
| Protected enrollment-refund cash | 91.98 |
| Payout cash | 0 |
| Collected fees | 0 |
| Reserved/funded discounts | 0 |
| Advance/unpaid-fee receivables | 0 |
| Unallocated cash / backing shortfall | 0 |

The 3.06 USDC of paid embedded fees remains inside protected refundable cash;
it is not collected protocol revenue before the applicable release. The 1.08
of promised discounts remains scheduled and unfunded. No payout or pool-owned
vacancy funding is claimed from these balances. The final journal completion
states that immediate funding/enrollment/prepayment/retry/refund checks are
complete while activation and payouts await original real dates.

## November 10 finalization review

The saved November 8 journal, receipts, check outcomes and custody were reviewed
for finalization on November 10. No additional test suite, WASM build or
transaction broadcast was performed for this documentation review. The separate
read-only reconciliation actually completed with:

```sh
python3 scripts/testnet/rehearsal.py reconcile
```

The [fresh final-balance report](../../config/testnet-rehearsal-final-balances.json)
records **2026-11-10 at 07:57:26 UTC** (10:57:26 Nairobi), protocol 30 and ledger
**5,654,774**. It confirms unchanged reserve custody of 111.98 USDC, comprising
20 pool cash and 91.98 protected refund escrow, with zero backing shortfall.
The core and loan manager each hold zero USDC; custody stays in the reserve.

| Public wallet | Fresh USDC balance |
|---|---:|
| Administrator/operator | 0.00 |
| Member, slot 2 | 0.20 |
| Member, slot 3 | 0.74 |
| Member, slot 4 | 2.00 |
| Member, slot 5 | 2.36 |
| Member, slot 6 | 2.72 |
| Wallet total | 8.02 |

**111.98 in the reserve + 8.02 in the wallets = all 120 USDC originally
granted.** Every expected wallet balance matches in atomic units. The report
retains the original 59 signed confirmations, thirty regular installments and
92 passing operational checks. Its `broadcast: false` distinguishes this fresh
observation from the November 8 execution: no new grant, contribution, refund,
activation or payout was submitted during finalization.

## Real-date work and remaining evidence

The November 1, 2026 cohort keeps its original calendar; every named time is
00:00 UTC / 03:00 Africa/Nairobi:

| Boundary | Actual date |
|---|---|
| Last allowed voluntary exit, inclusive | November 13, 2026 |
| Joining cutoff, exclusive; activation may begin | November 15, 2026 |
| First contribution deadline, inclusive | November 28, 2026 |
| First payout, to the pool-owned slot after activation/funding | November 30, 2026 |
| Nominal February round payout | March 1, 2027 |
| Sixth and final payout | April 30, 2027 |

The [future action inventory](../../config/testnet-rehearsal-follow-up.json)
contains unsigned activation, mandatory disposable-circle cancellation,
fully-paid enrollment completion and all six round discovery/funding/payout
requests. Group indexes remain unresolved until authoritative onchain group
views can supply them. These are drafts: no scheduler was installed and no
future transaction was submitted. Refresh state and applicable authorization
before executing later requests.

Full prepayment does not activate the circle, assign a funded vacancy, execute a
payout, release refundable cash, grant completion before lifecycle guards, or
change capacity reservations. Later activation, group discovery/funding and all
six settlements require their actual public ledger dates. Public time was not
accelerated. No live arrears, day-90 default, loan, archival restoration or full
six-month history is established by this immediate rehearsal. Formal-default
entitlement restoration remains unavailable. Public Phase 16 lifecycle evidence
remains incomplete; Mainnet is outside this rehearsal.

The disposable refund-check circle was left empty after the successful exit and
refund. It therefore requires mandatory underfilled-circle cancellation at the
November 15 cutoff. Its history is retained; it must not activate or fund vacant
payouts.

## Files changed for this rehearsal and its preparation

The following inventory covers the source exception, authorized runner,
public-only operational receipts, policy documentation and evidence through
the November 10 finalization. Build artifacts and native identity-store files
are excluded from version control; no signing material is included.

- `AGENTS.md`
- `config/README.md`
- `config/testnet-roles.json`
- `config/testnet-rehearsal-chain-code.json`
- `config/testnet-rehearsal-deployment.json`
- `config/testnet-rehearsal-execution.json`
- `config/testnet-rehearsal-final-balances.json`
- `config/testnet-rehearsal-follow-up.json`
- `config/testnet-rehearsal-release.json`
- `config/testnet-rehearsal-simulations.json`
- `config/testnet-smoke-accounts.json`
- `config/testnet-smoke-circle-faucet.json`
- `config/testnet-smoke-funding.json`
- `config/testnet-smoke-plan.json`
- `config/testnet-smoke-preflight.json`
- `config/testnet-smoke-trustlines.json`
- `contracts/rosca/Cargo.toml`
- `contracts/rosca/src/rehearsal_test.rs`
- `contracts/rosca/src/rules.rs`
- `docs/OPERATIONS.md`
- `docs/ROSCA_PROTOCOL_PLAN.md`
- `docs/decisions/0039-testnet-faucet-budget.md`
- `docs/decisions/0040-isolated-testnet-rehearsal.md`
- `docs/decisions/README.md`
- `docs/evidence/0037-testnet-faucet-rehearsal.md`
- `docs/evidence/0038-isolated-testnet-rehearsal.md`
- `docs/evidence/README.md`
- `docs/status.md`
- `scripts/testnet/rehearsal.py`
