# 0007: Testnet USDC binding and receipt-backed reserve custody

Date / status: 2026-11-04 / implementation decision within confirmed pool rules

Context and user requirement:
The user requested the next implementation as Phase 04. The next-scope list
includes asset configuration and authorized token/accounting transitions, while
attestation and wider governance rules still require interactive decisions.
This phase implements a bounded reserve-custody step under plan sections 2.6,
4, 6, and 10. It does not settle the outstanding membership or governance rules.

Verified sources / versions / environment:

- [Circle's official USDC address list](https://developers.circle.com/stablecoins/usdc-contract-addresses),
  checked 2026-11-04, lists Stellar Testnet USDC with issuer
  `GBBD47IF6LWK7P7MDEVSCWR7DPUWV3NY3DTQEVFL4NAT4AQH3ZLLFLA5`.
- [Official Stellar network configuration reference](https://developers.stellar.org/docs/platforms/stellar-disbursement-platform/admin-guide/advanced-configuration)
  supplies the Testnet passphrase, retrieved through Stellar Raven.
- Context7 documentation for deterministic asset-contract derivation and token
  receipts, checked against retained SDK 28.0.0
  [deployer](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/deploy.rs),
  [token client](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/token.rs),
  and [XDR conversion](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/xdr.rs)
  sources. The pinned local XDR 28.0.0 generated definitions were also read.
- Rust/Cargo 1.99.1, Stellar CLI 28.1.0, and existing dependency pins are retained.
  No new dependency or OpenZeppelin primitive is needed for this deposit path.

Decision:
For a fresh deployment, `__constructor(operator, usdc)` fixes the existing
operator and one authentic USDC Stellar Asset Contract (SAC). The compiled
public allowlist lives in `config/assets/testnet.rs`, separately from product
rules and draft deployment inventories. Initialization rejects any network
whose actual network ID differs from the hash of the official Testnet
passphrase. Mainnet and other networks are unsupported in this version.

The constructor derives the expected SAC using the fixed Circle issuer,
`USDC`, and the current network. It compares the supplied address before
calling that address, then checks seven-decimal precision. Matching a symbol
or decimals alone cannot establish asset authenticity. Derivation creates no
SAC and sends no transaction. The SAC must already exist for its metadata call.

The serialized asset uses the reviewed XDR 28 layout: credit-alphanum4 asset
type, four USDC code bytes, and the issuer's AccountID. Before extracting that
AccountID from SDK address serialization, require the expected 44-byte account
address layout and all three discriminants. Unexpected layouts fail closed.
The issuer is fixed source configuration, never a caller-selected issuer.

Reserve accounting is initialized once to zero in instance storage. Token
balances present before deployment or sent directly remain unallocated.
Stored snapshots are rehydrated through the existing checked accounting kernel;
no public mutator accepts a caller-supplied ledger. Missing accounting fails
rather than being replaced with a new empty ledger.

`top_up(id, amount)` requires the fixed operator's authorization and transfers
that operator's own USDC into the contract. This implements the plan's
operator top-up capability without adding withdrawal, arbitrary-payer, or
treasury powers. Reject a self-addressed operator. Require a positive amount,
checked arithmetic, and actual backing for the existing recorded cash before
transferring. Require an exact received-balance increase before recording the
replacement ledger and receipt in the same atomic invocation. The increase
credits only controlled cash and pool cash; payout/reward/refund buckets,
receivables, member credit, and cumulative fee/reward counters are unchanged.

An opaque request ID identifies a persistent receipt containing its payer,
token, amount, timestamp, and schema version. An authenticated identical retry
returns that receipt without another transfer or event, even if current backing
has since changed. Reusing the ID for different parameters fails. New IDs mean
new deposits, even for identical amounts. Persistent receipt identity must
survive archival/restoration; never delete or reset receipts to permit replay.

`accounting` returns recorded buckets. `custody` compares controlled cash with
the current token balance and exposes unallocated cash or a backing shortfall.
Unallocated tokens are neither automatically credited to the reserve nor
withdrawable protocol revenue. A new top-up fails if earlier recorded cash has
lost backing: crediting the full new deposit while concealing that deficit
would violate the backing invariant. Such a deficit needs separate restoration;
direct tokens can restore backing but are not given new ledger credit. This
phase supplies no recovery transaction or allocation/withdrawal policy.

Typed asset-configuration and reserve-receipt events support discovery. Receipt
reads do not extend TTL; permissionless `extend_top_up` maintains one existing
receipt and the instance/code with a bounded footprint, using the existing
half-maximum threshold. Recorded financial timestamps remain Unix seconds.

Reason and tradeoff:
This connects a confirmed accounting transition to authenticated actual
receipts while leaving unresolved financial policies open. The existing
operator gains only permission to contribute its own reserve funds. An
immutable, Testnet-only binding prevents an arbitrary token from imitating
USDC and keeps Mainnet activation behind a later release change. This is a
fresh-deployment ABI change; no deployed-state migration is implemented.

Effect on acceptance, privacy, custody or bounty evidence:
The source now contains an inbound token path and stored reserve ledger.
Compilation or source review cannot establish runtime behavior, security,
token availability, live backing, or release readiness. No sensitive assessment
data is collected. No transfer, deployment, signature, invocation, simulation,
live network-state inspection, or other broadcast was performed by this work.

Unresolved gate / follow-up:
Tests require an explicit request. Before member enrollment, resolve signed
attestation format/domain, replay/replacement and revocation policy, validity,
duration-specific and concurrent-circle capacity, and wider role/pause
governance. Objective completion tracking must precede slot-1 unlocking.
Contributions, cover/repayment, payouts, defaults, refunds, reserve withdrawals,
and sponsorship remain unimplemented. Verify current Circle asset identity and
SAC availability again before any authorized Testnet deployment. No launch
circles have been seeded.

Supersedes (if applicable): decision 0006's constructor-only-operator ABI and
its no-token-transfer implementation boundary for fresh deployments. Immutable
circle snapshots and all confirmed circle economics remain in force.
