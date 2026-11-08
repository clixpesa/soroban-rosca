# 0036: Final three-contract Testnet preparation

Date: 2026-11-08 (Africa/Nairobi)
Status: preparation finalized; no live deployment

The user requested continuation/finalization after loan management moved into a
separate immutable core-bound contract. Implementation is committed as `42a5467`.
The former unexecuted pair inventory is superseded by the schema-3 package below.

| Artifact | Bytes | SHA-256 |
|---|---:|---|
| `rosca.wasm` | 125985 | `9fa988f94dbfe592ad9a3a8572fb484af6a0aa67252bb6a6da2013450feda362` |
| `rosca_reserve.wasm` | 13447 | `51fec0b3c59ff33598627ecd75a74cf7732413a3b5ce850cd2593200fe71a78e` |
| `rosca_loans.wasm` | 16112 | `06aa0bcbdda101cc5b13d4c1b4aa2954d2645df284353191df210bb3412bc625` |

All fit the observed 131,072-byte per-contract limit. The core is 2,770 bytes
(2.15%) smaller than the previous core and has 5,087 bytes of headroom. Total
code storage is larger; the loan manager adds a cross-contract dependency.

| Component | Expected contract ID; not deployed |
|---|---|
| Core | `CARH3ZV4QX4EORUEOGJ3KX4GSKFCODOG4UY3GLTK5CFWQKHH6YG6IZHY` |
| Reserve | `CDOGUT4BV6L44MZRO4O4P65ZGNIWV3236UTQYKWZJQIJV3QCNPZHGCRO` |
| Loans | `CCGOPDNU5KJGKM5FM6ZRGHWD24RTT55C7J4Y2ZQ73DE3PLO6NMIJHIV6` |

The public role inventory is unchanged. No signing material was accessed or
new keypair generated. Public G addresses and local identity aliases remain in
[testnet-roles.json](../../config/testnet-roles.json).

## Preparation and validation actually performed

- Generated the [schema-3 manifest](../../config/testnet-release.json) from all
  three artifacts and the existing public role inventory. It pins artifact
  source commit `42a5467501a262a17a925268ef49cf797c107f22`, all three code hashes,
  five current sidecar hashes and fresh public salts.
- Independently derived all three expected IDs with the pinned CLI's offline
  `stellar contract id wasm`, using the explicit reviewed Testnet passphrase,
  public deployer and exact salts. All match the manifest.
- Generated the [deployment draft](../../config/testnet-deployment-draft.json)
  in dependency order: reserve upload/create, loan-manager upload/create, core
  upload/create. All six commands include `--build-only` and `--optimize=false`.
  Compared the entire file with a newly computed validated draft. The draft
  commands were not executed.
- Exported the actual core interface locally. Constructor arguments are exactly
  `operator`, `assessor`, `guardian`, `usdc`, `reserve`, `loans`. Validated all
  [nine December 1 launch requests](../../config/testnet-launch-draft.json)
  against that interface and checked their distinct stable request IDs.
- Rechecked the five sidecar hashes and actual artifact sizes/hashes.
  `python3 scripts/ops/check_abi.py` confirms 41 records, 61 aliases and 79
  stable error codes agree with source. Git whitespace checks passed.
- Before this inventory refresh, built a clean Git archive of implementation
  commit `42a5467`, using `CARGO_NET_OFFLINE=true`, the shared build target and
  `bash scripts/build.sh` from that archive. The pinned official build succeeded
  and reproduced all three exact hashes above. No private identity files or
  ignored workspace material were copied into the archive.

The earlier [extraction evidence](0035-loan-manager-contract.md) records 45 passing
native cases, 44 passing release-fixture regressions, all six full-duration WASM
histories, 32 passing operations cases, and explicit manager auth/rollback checks.
Those suites were not rerun for this inventory/documentation-only finalization.
No new test, public simulation, transaction or security-review result is claimed.

The user separately committed starter removal as `1ce5420`; the loan extraction
commit did not include those deletions. This refresh preserves that cleanup and
removes the obsolete starter listing from the root README.

## Files changed by this preparation refresh

- `config/testnet-release.json`
- `config/testnet-deployment-draft.json`
- `config/testnet-launch-draft.json`
- `config/README.md`
- `README.md`
- `docs/OPERATIONS.md`
- `docs/status.md`
- `docs/decisions/0038-three-contract-release-preparation.md`
- `docs/decisions/README.md`
- `docs/evidence/0034-phase-16-scenarios.md`
- `docs/evidence/0036-three-contract-release-preparation.md`
- `docs/evidence/README.md`

## Remaining public gate

The [funding targets](../../config/testnet-funding-draft.json) are unchanged and
unexecuted. No faucet request, trustline, signature, upload, deployment, live
circle creation or USDC transfer has occurred. Historical network observations
in the manifest are explicitly dated November 7, not represented as fresh live
preflight. Actual Circle SAC/signatures, protocol-30 compatibility, archival
recovery and larger lifetime histories remain unverified. Formal-default payout
restoration remains unavailable. The December calendar cannot be accelerated.

The [live scenario matrix](0034-phase-16-scenarios.md) separates local evidence
from pending public results. Any future broadcast still requires specific
transaction authorization under [AGENTS.md](../../AGENTS.md), successful live
preflight and external signing. The current task's refactor/preparation is
finalized; public Phase 16 testing is not marked complete.
