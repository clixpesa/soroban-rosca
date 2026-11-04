# 0005: Phase 04 Testnet asset binding and reserve custody

Date: 2026-11-04 (Africa/Nairobi)

## Request and scope

The user requested: "Phase 04: Proceed with the next implementation".
Read the workspace instructions, full protocol plan, current status, decision
and evidence indexes, and existing circle/accounting implementation before
changing behavior. Git status was clean at the beginning of the work.

The implemented slice is the confirmed operator reserve-top-up path, with
immutable authentic Testnet USDC binding and stored, receipt-backed accounting.
Attestation, enrollment, wider roles, and outgoing financial operations remain
pending decisions and implementation. No new product economics were selected.
See [decision 0007](../decisions/0007-phase-04-reserve-custody.md).

## Files changed

| File | Change |
| --- | --- |
| `contracts/rosca/src/asset.rs` | Immutable asset config, network/SAC/precision validation, reviewed account-XDR serialization, and typed configuration event. |
| `config/assets/testnet.rs` | Compiled public Testnet network/USDC allowlist and primary-source references. |
| `contracts/rosca/src/reserve.rs` | Stored accounting, authorized inbound USDC deposits, persistent retry receipts, custody comparison, events, and bounded TTL maintenance. |
| `contracts/rosca/src/accounting.rs` | Serializable snapshot and crate-private checked restoration of stored bookkeeping; arithmetic rules retained. |
| `contracts/rosca/src/error.rs` | Stable additional errors for asset, network, reserve identity, and backing checks. |
| `contracts/rosca/src/lib.rs` | Fresh-deployment constructor asset argument and asset/accounting/custody/top-up/receipt maintenance APIs. |
| `README.md` | Current APIs, constructor ABI, custody behavior, and pending lifecycle. |
| `config/README.md` | Compiled allowlist versus draft inventories and deployment boundaries. |
| `docs/status.md` | Phase 04 scope, limitations, and remaining decisions. |
| `docs/decisions/0007-phase-04-reserve-custody.md` | Implementation boundary and custody rationale. |
| `docs/decisions/README.md` | Decision index. |
| `docs/evidence/0005-phase-04-reserve-custody.md` | This evidence record. |
| `docs/evidence/README.md` | Evidence index. |

No dependency manifest, lockfile, product schedule, calendar, protocol plan,
network TOML inventory, or starter-contract source was changed. Generated WASM
remains outside version control.

## Research actually performed

- Used the Context7 MCP skill to resolve `/stellar/rs-soroban-sdk` and retrieve
  documentation on deterministic Stellar Asset Contract address derivation and
  authorized token transfers. Checked the relevant API behavior against the
  installed pinned SDK 28.0.0 source rather than assuming current examples
  exactly matched this version.
- Read local SDK deployer, token, address, XDR, and ledger definitions, and
  generated XDR 28.0.0 definitions for the account/asset layout. The encoder
  validates the fixed issuer's serialization before slicing its AccountID.
- Retrieved [Circle's current USDC address list](https://developers.circle.com/stablecoins/usdc-contract-addresses)
  and used its Stellar Testnet issuer. Retrieved official Stellar documentation
  through Raven for the Testnet network passphrase and asset/SAC context.
  Primary references and exact pins are linked in decision 0007 and asset config.
- These were public documentation/source reads, not RPC balance, issuer-state,
  deployed-SAC, or live contract inspection. No MCP was installed or configured.

## Validation actually performed

1. Read-only source inspection examined asset identity, XDR encoding, constructor
   behavior, storage keys, accounting restoration, backing checks, operator
   authorization, exact retry handling, and archival/TTL boundaries. No actionable
   issue remained in that inspection; it is not a security audit or runtime proof.
2. Ran `cargo fmt --all`, then `cargo fmt --all -- --check`; final formatting
   check exited 0.
3. Ran `bash scripts/build.sh`, which enforces Rust/Cargo 1.99.1 and Stellar CLI
   28.1.0, then invokes `stellar contract build --locked` for the workspace.
   The first attempt rejected an ambiguous recipient conversion at the SDK's
   generic token client. Passing the supported `&Address` argument resolved it.
   The final build exited 0 for both contracts:

   | Artifact | Optimized size | CLI-reported WASM hash |
   | --- | ---: | --- |
   | `target/wasm32v1-none/release/rosca.wasm` | 36,252 bytes | `e6ca8fdfa8791086644520a546189343f0be64d25c5af62b775b40f4d99f4c08` |
   | `target/wasm32v1-none/release/hello_world.wasm` | 633 bytes | `d7ca95042e364820bbfc260b1ece7eab37ee0d18f15eee84d7eeadef1e76afe2` |

   The RoSCA build reported 20 exported functions, including the constructor
   and six new custody/receipt APIs. This establishes compilation and artifact
   creation only; the contract was not invoked.
4. Ran `git diff --check`; it exited 0. Read final status/diff to identify the
   changed files and confirm the scope.

## Evidence limits and next gate

No tests were added or run, as required without an explicit request. No runtime
accounting, authorization, rollback, XDR derivation, replay, archival, or lifecycle
scenario was executed. No deployment, simulation, invocation, signature,
transfer, live network-state inspection, or other transaction broadcast was
performed. No security audit, release readiness, or live reserve backing is
claimed. No commit, staging, or repository initialization was performed.

The source has an inbound-only operator-funded path. No member has enrolled,
no deposit has occurred, and the nine opening circles remain unseeded. The
new constructor ABI requires a fresh deployment; migration is not implemented.
Mainnet is unsupported. Network inventories and actual role identities remain
unset; deployment and every other broadcast require specific authorization.

Future work must resolve the recorded attestation/capacity and role/pause
decisions before implementing those behaviors. Slot-1 access needs objective
fully-paid completion history. Ordinary top-ups reject a preexisting backing
deficit rather than hiding it; a separately reviewed restoration response would
be required. Withdrawals and use of unallocated balances have no implemented
policy or entry point.
