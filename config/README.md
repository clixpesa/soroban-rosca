# Configuration

`toolchain.env` pins the actual Rust compiler, Cargo, and Stellar CLI versions
checked by `bash scripts/build.sh`. This works with the installed Rust toolchain's
`stable` name while requiring its compiler and Cargo to report exactly 1.99.1.
It does not install tools or update dependencies. Rustup channel names alone are
not version pins. Cargo.toml pins direct SDK/OpenZeppelin versions; Cargo.lock
records resolved dependencies. Keep Cargo.lock under version control.

[`assets/testnet.rs`](assets/testnet.rs) is the compiled public asset allowlist
used by the Phase 04 contract. It contains the Testnet network passphrase, asset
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

The initial role configuration fixes three distinct accounts at construction:
one combined administrator/operator, a separate assessor, and a separate guardian.
`roles()` exposes the mapping. The guardian may pause/resume the enrollment flag;
there is no join API yet, and existing circle creation, reserve deposits, and
assessment calls are not blocked by that flag. Role rotation/removal and
administrator handover remain pending; this constructor does not add a mutable
governance or upgrade mechanism.

The fixed assessor submits versioned minimal capacity claims using native
authorization. Versions start at 1 and advance by one; new claims replace the
previous current claim, with no fallback when a newer claim expires or is
revoked. Validity is bounded to 90 days from issuance. Claims contain no raw
assessment documents or independently assigned duration-specific payout caps.
The administrator or a still-authorized issuing assessor may revoke an individual
claim. `assessment(member)` returns the current record even if unusable;
`eligible_assessment(member)` checks its status/time/revocation only and does not
establish circle affordability. Persistent records retain their version identity
through archival and can be maintained with `extend_assessment(member)`.

The operator may create circles and authorize `top_up(id, amount)` deposits from
its own USDC balance. This grants no withdrawal or outgoing transfer ability.
Enrollment, objective completion history, and member financial operations remain
pending. Unallocated token balances are not reserve credit or protocol revenue,
and reserve top-ups cannot repair an existing recorded backing deficit.

Never add signing keys, RPC credentials, personal assessment data, or private
identity configurations here. No deployment or signing scripts are provided.
