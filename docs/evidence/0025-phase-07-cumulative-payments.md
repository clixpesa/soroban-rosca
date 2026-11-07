# 0025: Phase 07 cumulative payment implementation

Date: 2026-11-07 (Africa/Nairobi)

Implemented original-period obligation state, partial/full payment request
receipts and exact retries, cumulative proportional component allocation,
inclusive on-time deadlines, actual-balance completion and partial escrow
activation. Existing enrollment/cancellation refunds and capacity bookkeeping
retain their separate backing and schedule semantics.

Native tests use a controlled-time Testnet-identity fixture and a test token
registered at the compiled SAC address. This exercises protocol transfers and
bookkeeping against a token double; it is not live Circle SAC evidence.

Validation: `cargo check -p rosca --lib --locked` succeeded. The initial native
run exposed repeated same-frame member authorization in the inherited payment
helper; SDK 28 rejected those calls with Auth/ExistingValue. Removed duplicate
helper authorization while retaining entry-point member auth and nested token
transfer auth. After correction, `cargo test -p rosca --locked` passed all seven
cases: partial/retry/component reconciliation; atomic split invariance;
paused-enrollment exit/refund; partial escrow activation/original period;
inclusive deadline; once-only fully prepaid completion/capacity; and delayed
underfilled cancellation/refund. `cargo fmt --all` completed. No signatures,
deployments or live transactions were performed.

Current SDK APIs were checked through Context7 against the official SDK
[environment reference](https://github.com/stellar/rs-soroban-sdk/blob/main/_autodocs/api-reference/env.md)
and [ledger reference](https://github.com/stellar/rs-soroban-sdk/blob/main/_autodocs/api-reference/ledger.md),
and the locally resolved pinned SDK 28.0.0 source. Production network/asset
binding was preserved; test clock and token utilities compile only under tests.
