# 0038: Three-contract Testnet release inventory

Date: 2026-11-08 (Africa/Nairobi)
Status: unsigned preparation finalized; live Phase 16 pending

Finalize the inventory after the user-requested loan extraction in decision 0037.
Replace the unexecuted two-contract candidate with manifest schema 3, using
artifact source commit `42a5467501a262a17a925268ef49cf797c107f22`. That commit was
rebuilt from a clean Git archive with the pinned official build wrapper, offline;
all three hashes matched the release WASMs exercised by the recorded tests.
The subsequent user cleanup commit `1ce5420` removes only the starter/lockfile
entry and changes none of the three contract sources.

Use fresh deterministic salts in namespace `rosca-testnet-20261108-rc2`. Retain
the existing three public role accounts; generate no new identities or secrets.
Bind reserve and loans to the expected future core, then construct the core with
both dependencies. The reviewed package contains six separate unsigned
upload/create steps. Each uses public sources, `--build-only` and
`--optimize=false`; each transaction still needs live preflight, a current
sequence, external assembly/signing and result confirmation.

Refresh the nine December 1, 2026 launch requests against the new core ID while
preserving their confirmed amounts, durations and calendars. Check them against
the exact exported core interface. Pin all three code hashes and five ABI
sidecar hashes together. The former pair preparation remains historical evidence,
not an alternative current deployment route.

No financial rule, role permission, funding amount, live transaction or deployment
is authorized or performed by preparing this package. Historical protocol-30 RPC
observations remain dated November 7; live compatibility, asset metadata and
simulation must be rechecked immediately before any submission. Formal-default
restoration remains unavailable, and archival recovery/large-history evidence
gaps remain open. Phase 16 is not marked complete.

See [concrete preparation evidence](../evidence/0036-three-contract-release-preparation.md),
[manifest](../../config/testnet-release.json) and
[unsigned steps](../../config/testnet-deployment-draft.json).
