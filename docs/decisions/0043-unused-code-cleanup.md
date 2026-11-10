# 0043: Remove unused internal helpers without changing protocol behavior

Date / status: 2026-11-10 / implemented in source.

Context and user requirement: Review the code and remove unused functions and
variables to tidy the workspace.

Sources / environment: Repository source and cross-file reference inspection;
the current protocol plan and AGENTS.md govern scope. Dependency pins are
unchanged. No external SDK or CLI behavior is needed for these removals.

Decision: Remove the unused full-installment accounting helpers left behind by
component-based payment processing, their private validator/import, two unused
refund helpers and the ledger release method used only by the removed refund
cancellation helper. Preserve exported contract entry points, client methods,
compact ABI selectors, serialized fields/storage keys and error identities.

Reason and tradeoff: These functions have no callers in the workspace's live
contract paths or tests. Deleting them reduces obsolete implementations without
altering contribution allocation, custody, funding, default or refund behavior.
Formal-default entitlement restoration remains unavailable; removing its unused
cancellation helper neither implements nor changes that policy gate.

Effect on acceptance, privacy, custody or evidence: No new role powers, token
transfers, dependency changes, artifact replacement or deployment. Earlier
runtime evidence remains tied to its original source/artifacts.

Validation: The user subsequently requested tests. The Rust workspace suite
passed 47 tests with zero failures and one intentionally ignored release-WASM
matrix. Three focused rehearsal-feature tests and 32 operations-script tests
also passed. No release WASM rebuild or deployment was performed; the ignored
matrix and prior release hashes are not represented as refreshed evidence.

Supersedes: None.
