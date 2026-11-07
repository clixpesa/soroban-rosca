# 0037: Immutable core-bound loan management

Date: 2026-11-07 (Africa/Nairobi)
Status: implemented locally; fresh deployment only

The user requested a separate loan-management contract to reduce core size further.
This refines decision 0035's core/reserve split into a three-contract release.
It changes storage and contract boundaries, not any financial rule.

`contracts/loans` owns loan records, interest entries, repayment receipts, immutable
loan-to-member identities and the member debt index. It calculates 4% simple
interest in fixed started 30-day periods with fractional atomic carry, and
allocates repayments principal first and then by economic charge due time. Ties
retain category, episode and ordinal ordering. Only its constructor-bound core
may originate, process or repay a loan. It has no administrator, upgrade, token
transfer, treasury or direct-member payment path, and never calls back into the
core or reserve.

The core still fixes formal day-90 default and supplies its immutable principal
snapshot plus original due obligations. It authorizes the member, applies the
manager's deterministic allocation to original contributions/fees/charges,
recovers actual advances once, protects still-unfunded original periods and
receives USDC through the reserve. The manager's state/receipt writes occur in
that same atomic transaction: any later token or core failure rolls them back.
Exact core repayment retries read the manager's existing receipt before allocation
or transfer; conflicting identities still fail. No independent loan origination,
re-amortization, new interest clock or discretionary financial override is added.

The manager holds no token configuration because it never moves assets. Core and
reserve retain the compiled Testnet USDC binding. Constructor checks bind the
three distinct contracts to the expected core and require an empty reserve and
zero managed-loan count. Deploy reserve and loans first against the prederived
future core ID, then construct the core with `(operator, assessor, guardian,
usdc, reserve, loans)`. Existing role accounts remain unchanged.

Core public loan mutation/view signatures and result records remain compatible;
loan reads forward canonical manager values. Append read selector 40 for
`loan_manager_address` without renumbering older selectors. Internal allocation
messages are packed versioned records. Loan events now originate at the manager;
operator event ingestion and journal bindings include all three reviewed IDs and
code hashes. Fresh deployment drafts require manifest schema 3, all three hashed
WASMs and six sequential unsigned upload/create steps. Schema 1/2 remains usable
for historical reads/journals but cannot generate a fresh deployment draft.

The final core is 125,985 bytes, down 2,770 bytes (2.15%) from 128,755; headroom
under 131,072 is 5,087 bytes. The manager is 16,112 bytes; reserve remains 13,447.
Savings are modest because original-obligation and cash reconciliation stay in
core. This adds a contract dependency and cross-contract work while isolating
future loan changes; total code storage is larger. Keep all three code hashes
and schema sidecars together. No migration of previous records is implemented.

The explicit auth/failure checks reject direct loan-manager writes and verify
rollback of origination, interest, receipt, debt index, original postings and
cash on token failure. Initial regression feedback caught a missing internal
loan-blocked dispatch selector during view forwarding; it was corrected before
recording passing release results. Public preflight/signature/SAC behavior,
archival recovery and formal-default entitlement restoration retain their
previous pending/unavailable status.

Sources: [SDK cross-contract auth](https://docs.rs/soroban-sdk/28.0.0/soroban_sdk/auth/index.html),
[pinned SDK environment implementation](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/env.rs),
[CLI deploy behavior](https://github.com/stellar/stellar-cli/blob/v28.1.0/cmd/soroban-cli/src/commands/contract/deploy/wasm.rs).
See [actual verification](../evidence/0035-loan-manager-contract.md).
