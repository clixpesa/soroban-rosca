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
The constructor `__constructor(operator, assessor, guardian, usdc)` checks the actual network ID,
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
rule-change authority is introduced. The constructor arguments are unchanged;
use a fresh deployment, because migration from earlier storage is not provided.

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

[`testnet-manifest.template.json`](testnet-manifest.template.json) contains public
Testnet preparation fields and the locally derived SAC address. It has no selected
role accounts, artifact hash, contract ID or deployment authorization. The
[`operations runbook`](../docs/OPERATIONS.md) explains manifest preparation,
ABI-checked unsigned requests, durable scheduling, event ingestion, alerts and
external signing. The Python tool accepts only public account addresses and emits
`--build-only` or `--send=no` commands; it never executes those commands.

Never add signing keys, RPC credentials, personal assessment data, or private
identity configurations here. The unsigned deployment planner grants no approval
and contains no signing or transaction submission implementation.
