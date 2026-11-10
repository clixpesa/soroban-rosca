# Configuration

`toolchain.env` pins the actual Rust compiler, Cargo, and Stellar CLI versions
checked by `bash scripts/build.sh`. This works with the installed Rust toolchain's
`stable` name while requiring its compiler and Cargo to report exactly 1.99.1.
It does not install tools or update dependencies. Rustup channel names alone are
not version pins. Cargo.toml pins direct SDK/OpenZeppelin versions; Cargo.lock
records resolved dependencies. Keep Cargo.lock under version control.

[`assets/testnet.rs`](assets/testnet.rs) is the compiled public asset allowlist
used by the contract. It contains the Testnet network passphrase, asset
code, and Circle issuer checked on 2026-11-04 against
[Circle's official USDC address list](https://developers.circle.com/stablecoins/usdc-contract-addresses).
The constructor `__constructor(operator, assessor, guardian, usdc, reserve, loans)` checks the actual network ID,
derives the expected Stellar Asset Contract from that asset on the current network,
compares the supplied SAC address, and then checks seven-decimal precision. The
SDK's [asset deployer address derivation](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/deploy.rs)
does not deploy a SAC. The SAC must already be available for metadata calls.
The binding cannot be changed after construction. Mainnet and other networks are
not enabled by this allowlist; Mainnet needs separately reviewed release work.

`networks/testnet.toml` and `networks/mainnet.toml` are separate, incomplete
deployment inventories. They are not loaded by the contract or build script and
provide no transaction authorization controls. Before deployment, verify Circle's
USDC issuer for that network, derive and verify its Stellar Asset Contract,
review the RPC and passphrase, and supply role addresses through a reviewed
deployment process. Empty values are intentional; neither file is deployable.
The compiled Testnet allowlist does not fill these inventories or authorize a
deployment. The constructor role and asset arguments require a fresh deployment;
no upgrade or storage migration is provided.

The initial role configuration establishes three distinct accounts at construction:
one combined administrator/operator, a separate assessor, and a separate guardian.
`roles()` exposes the current mapping. Phase 05 permits administrator-authorized
immediate replacement of the single assessor/guardian while preserving three
distinct accounts, excluding this contract. Administrator handover transfers both
administrator and operator roles only after incoming acceptance. The current
administrator can cancel or replace a pending handover; proposals have no
automatic expiry. Native account authorization applies without an additional
contract-level multisignature requirement. No upgrade, withdrawal, or financial
rule-change authority is introduced. The reserve and loans arguments are required for the fresh deployment trio; migration from
earlier storage is not provided.

The guardian may pause/resume new enrollment. Existing payments, allowed exits,
circle creation, reserve deposits, and assessment calls are not blocked by that
flag. Guardian replacement retains the pause state. Assessor replacement stops
new issuance by the outgoing assessor without invalidating previously authorized
claims solely because that role changed.

The current assessor submits versioned minimal capacity claims using native
authorization. Versions start at 1 and advance by one; new claims replace the
previous current claim, with no fallback when a newer claim expires or is
revoked. Validity is bounded to 90 days from issuance. Claims contain no raw
assessment documents or independently assigned duration-specific payout caps.
The administrator or a still-authorized issuing assessor may revoke an individual
claim. `assessment(member)` returns the current record even if unusable;
`eligible_assessment(member)` checks its status/time/revocation only and does not
establish circle affordability. Persistent records retain their version identity
through archival and can be maintained with `extend_assessment(member)`.

The current operator may create circles and authorize `top_up(id, amount)`
deposits from its own USDC balance. Members authorize their own stored joins and
payments. Joins reserve combined monthly capacity; payments and fully paid
completion retain their original scheduled-month reservations. Arrears or any
remaining nominal month above reassessed capacity block new joins without changing
existing obligations. Pre-cutoff payments, including fees, remain protected until
eligible activation releases them or an ended enrollment's refund is settled.
Unallocated token balances are not reserve credit or protocol revenue. Consult
[`status`](../docs/status.md) for the implemented lifecycle and its verification
limits; configuration files do not enable deferred behavior or new role powers.

The release is an immutable core, reserve and loan-manager trio. The reserve constructor takes
`(core, usdc)` and holds **all controlled cash**, with pool, payout, reward and
refund buckets separately reconciled. Only its bound core may mutate the ledger
or transfer funds. Deploy it and the loan manager against the prederived core ID; the core then
checks both bindings, the reserve's empty ledger and the manager's zero loan count. None of the three contracts is
upgradeable, and there is no direct role withdrawal path.

The compact public ABI uses `read` and `maintain` requests. Named aliases in
[`abi-aliases.json`](abi-aliases.json) provide the exact numeric selector, argument
types and positional order. Each request has exactly three ScVals: selector and
two argument positions, with unused positions `void`. The operator tool translates
friendly names and uses the pinned CLI's tagged ScVal JSON. Financial mutation
inputs retain their named arguments; responses use the schemas below.

[`record-schemas.json`](record-schemas.json) defines positional record fields;
[`abi-results.json`](abi-results.json) maps named operations to response types.
`rosca_ops.py decode` returns named records without rounding atomic-unit strings.
[`error-codes.json`](error-codes.json) and
[`event-schemas.json`](event-schemas.json) preserve numeric errors and event field
order. Events use `rosca`, kind, and identity-vector topics plus positional data.
The Rust `RoscaContractClient` facade exposes typed methods over the same ABI.
Pure terms/calendar quotes remain Rust helpers, rather than exported RPC methods.
These schemas and all three hashed WASMs must be reviewed and distributed together.
They describe a fresh storage layout; historical clients cannot decode it.

The [manifest template](testnet-manifest.template.json) describes all three artifact
hashes, IDs, public salts and three role accounts. The
[operations runbook](../docs/OPERATIONS.md) covers unsigned deployment preparation,
ABI-checked requests, scheduling and external signing. The tool emits
`--build-only` or `--send=no` commands and never executes them. Public keys in
`testnet-roles.json` are generated development identities, not authorization to
deploy. Their current funding observations are recorded separately below.

Never add signing keys, RPC credentials, personal assessment data, or private
identity configurations here. The unsigned deployment planner grants no approval
and contains no signing or transaction submission implementation.

The current public [release manifest](testnet-release.json) pins the Phase 15
source commit and all three exact WASM hashes. The [deployment draft](testnet-deployment-draft.json),
[funding targets](testnet-funding-draft.json) and [nine launch requests](testnet-launch-draft.json)
are review-only preparations. Expected IDs are not deployed contracts. See
[current Phase 16 preparation evidence](../docs/evidence/0036-three-contract-release-preparation.md) for
observations and pending authorization. The separate TOML files remain unused
historical draft inventories.

`contracts/loans` keeps loan records, interest entries, repayment receipts and
member debt indexes. Core reads/maintenance aliases continue to work, including
`loan_manager_address` (appended selector 40). Loan lifecycle events now originate
from the manager. The journal queries only the three manifest-bound contract IDs
and binds itself to all three code hashes. Fresh deployments require schema 3
and a `--loans-wasm` artifact; schema 1/2 manifests remain read-only historical
inputs and cannot create a fresh deployment draft.

The November 8 faucet rehearsal has its own public
[account inventory](testnet-smoke-accounts.json),
[Friendbot receipts](testnet-smoke-funding.json),
[confirmed USDC trustlines](testnet-smoke-trustlines.json), and
[live preflight observations](testnet-smoke-preflight.json).
The three role accounts and five new member accounts received Testnet XLM.
The [Circle faucet record](testnet-smoke-circle-faucet.json) now confirms six
20-USDC grants, following the user's human verification of each claim. Earlier
funding and deployment drafts retain their historical preparation status.

The user approved the [18-USDC six-month scenario](testnet-smoke-plan.json).
The default-off `rosca/testnet-rehearsal` feature admits that exact additional
configuration. The [isolated manifest](testnet-rehearsal-release.json) records
the separate artifact hashes, source provenance and three new instance IDs;
the [execution journal](testnet-rehearsal-execution.json) records confirmed live
transactions and checks. Standard release artifacts remain separately pinned.
See [current rehearsal evidence](../docs/evidence/0038-isolated-testnet-rehearsal.md).

[`scripts/testnet/rehearsal.py`](../scripts/testnet/rehearsal.py) is the dedicated
Testnet runner. `simulate` and `inspect` perform read-only work; `deploy --execute`
and `smoke --execute` broadcast only the specifically authorized rehearsal
through named local Stellar CLI identities. It reads no private key material,
uses stable financial request IDs, checks the manifest and ABI, verifies
transaction success, and retains public retry evidence. The unsigned
`scripts/ops/rosca_ops.py` planner remains unchanged. The runner does not
accelerate dates or execute activation/payouts before their actual boundaries.

The immediate run finished with all 30 installments paid, 59 confirmed signed
transactions and 92 passing assertions. Its
[final balance check](testnet-rehearsal-final-balances.json), refreshed read-only
on November 10, reconciles all 120 USDC: reserve 111.98 and member wallets 8.02.
Run `python3 scripts/testnet/rehearsal.py reconcile` for a read-only check of the
completed preactivation state. This phase does not repeat payments or modify the
original execution journal. Once the real lifecycle advances, that expected
preactivation state will change; use the ordinary authoritative views then.
