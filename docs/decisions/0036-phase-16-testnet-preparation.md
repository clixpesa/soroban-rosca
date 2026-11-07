# 0036: Phase 16 public identity and unsigned deployment preparation

Date: 2026-11-07 (Africa/Nairobi)
Status: preparation committed; public testing remains pending

The user asked to generate the public role addresses and proceed. Three fresh
Testnet identities were generated through the native Stellar CLI local identity
store: combined administrator/operator (also deployer), separate assessor and
separate guardian. No `--fund`, overwrite, secret-display or signing option was
used. Private material was not read into the editor, printed or put in the
repository. Only public addresses and local alias names are inventoried.

Bind the candidate to Phase 15 commit
`ce308683bd61dc0c1e8c9422d0438c756b80313d`, both recorded WASM hashes and all five
ABI sidecar hashes. Derive the core/reserve IDs using distinct public salts;
independently check each with the pinned CLI. Prepare separate unsigned upload
and create argv for each artifact, with optimization disabled to retain hashes.
All four steps require external preflight/assembly/signing and current sequence
numbers. The reserve must exist before constructing the core. No command draft
is a signature, submitted transaction or successful deployment.

Prepare the nine launch requests for the December 1, 2026 cohort, retaining
$180/$240/$300 and 6/10/12-month terms. This is a reviewable future calendar:
contributions cannot start before December 1. Refresh dates before eventual
submission, and do not seed after cutoff. No live circle was created.

Read-only inspection of the manifest's explicit RPC endpoint succeeded using
the pinned CLI and confirmed Testnet passphrase, RPC/core protocol 30 and the
advertised Friendbot URL. The initial Python urllib request received HTTP 403. Adding the tool's own
descriptive user agent and JSON Accept header resolved the read; `getNetwork`
then succeeded through the actual operator tool. Live event ingestion remains
unverified because no contract has been deployed. The CLI's
known-limit decoding remains older than the live protocol. Live deployment/SAC
authorization and resource preflight remain pending, rather than inferred from
local tests or healthy RPC metadata.

The [workspace rule](../../AGENTS.md) says: "Do not sign, submit, deploy, upgrade,
pause, transfer, or otherwise broadcast a transaction without explicit user
authorization for that specific action." This preparation makes the exact pair
and account-funding targets reviewable before the specific approval. Do not
mark Phase 16 complete: funding, signatures, uploads, deployments, live smoke
cases and real-time lifecycle observations have not occurred.

See [actual evidence](../evidence/0034-phase-16-testnet-preparation.md) and the
[operations runbook](../OPERATIONS.md).
