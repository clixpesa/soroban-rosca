# 0035: Phase 15 compact core and immutable reserve

Date: 2026-11-07 (Africa/Nairobi)

The integrated lifecycle WASM was 191,802 bytes, above the observed Testnet
131,072-byte code limit. The user selected a smaller public ABI first, then
explicitly allowed the reserve/contingency pool to be a separate contract if
needed. This decision supersedes earlier single-contract custody descriptions
for fresh deployments only. Financial amounts, ordering, liability ownership,
dates, eligibility and role powers remain unchanged.

Keep one core for all financial policy. Bind it permanently to a separate reserve
which holds all controlled USDC, with separate reconciled accounting buckets.
The reserve binds the future core and reviewed Testnet SAC at construction.
Only the bound core can mutate its ledger or request token transfers. It checks
cash conservation/backing and exact token balance changes. There is no new
administrator/treasury withdrawal, upgrade or discretionary recipient authority.
Core and reserve transitions execute atomically within the same invocation.

Derive the two IDs from the public deployer and distinct reviewed salts. Deploy
the reserve first against the future core ID, then construct the core against
that reserve and its empty ledger. Both WASMs and public schema sidecars are a
single release unit. No live upgrade or old-storage migration is implemented.

Reduce the exported specification with numeric read/maintenance selectors,
fixed three-value requests, positional records, stable numeric contract errors
and compact generic events. Keep named financial mutation inputs. Provide a
typed Rust client and versioned operator aliases/response schemas. Remove RPC
quote helpers and redundant full-installment summaries; pure Rust quotes and
the cumulative obligations remain authoritative. The typed full-installment
convenience method uses the actual partial-payment entry point and exact receipt
identity. The build retains reviewed compiler/SDK/CLI/dependency pins.

The core is 128,755 bytes and reserve 13,447 bytes. Exact release-WASM fixtures
exercise both, preserving production network/asset checks. Native test-only
client hooks reset actual CPU/memory limits to observed Testnet bounds and
isolate auth like SDK clients. A larger **diagnostic shadow** budget permits SDK
auth-tree serialization; it does not raise execution limits. Resource estimates
remain model evidence rather than a live RPC result.

No formal-default payout restoration is exposed. Exact-day-90 cure is supported;
post-conversion restoration and archived-state recovery remain explicitly
unverified/unavailable gates, rather than administrator overrides. Public
Testnet protocol 30 is newer than pinned CLI support 28; read-only known limits
were inspected, but live compatibility must be simulated before submission.

Sources: pinned [SDK storage/client and test utilities](https://github.com/stellar/rs-soroban-sdk/tree/v28.0.0/soroban-sdk/src),
[CLI Val parser](https://github.com/stellar/stellar-cli/blob/v28.1.0/cmd/crates/soroban-spec-tools/src/lib.rs),
and [official simulation guidance](https://developers.stellar.org/docs/build/guides/transactions/simulateTransaction-Deep-Dive).
See [actual evidence](../evidence/0033-phase-15-compact-release.md).
