# 0001: Start with a single read-only contract and explicit build pins

Date / status: 2026-10-31 / accepted implementation decision

Context and user requirement:
The user requested Phase 01 and asked development to start after reading the
workspace instructions and specification. No prior phase definitions exist. The
workspace contains a Hello World starter and exact SDK/OpenZeppelin declarations.

Verified sources / versions / environment:

- Local rustc and Cargo: 1.99.1; installed Rust toolchain name: stable.
- Local Stellar CLI: 28.1.0; wasm32v1-none is installed.
- [SDK v28.0.0 manifest](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/Cargo.toml)
  requires Rust 1.91.0. The target's generic 1.84 minimum is insufficient for this SDK.
- [OpenZeppelin v0.8.0 manifest](https://github.com/OpenZeppelin/stellar-contracts/blob/v0.8.0/Cargo.toml)
  declares SDK 28.0.0 and the existing 0.8.0 packages.
- [Stellar setup](https://developers.stellar.org/docs/build/smart-contracts/getting-started/setup)
  describes the toolchain-specific wasm32v1-none target.

Decision:
Start `contracts/rosca` as one contract, preserving module boundaries for confirmed
product rules. Phase 01 exposes read-only full-circle slot terms and the nine
opening amount/duration templates. Preserve the starter contract. Defer stored
circles, enrollment, transfers, accounting transitions, attestations, deadlines,
default handling, withdrawal, relaying, and upgrades to later phases.

Retain existing SDK/OpenZeppelin version pins without upgrades. OpenZeppelin is
not linked into the new contract until a concrete utility is needed and reviewed.
Pin compiler, Cargo, and CLI versions in `config/toolchain.env`; the build wrapper
rejects different versions and calls `stellar contract build --locked`.
Keep incomplete network inventories separate and free of keys.

Reason and tradeoff:
This provides useful contract code for the confirmed schedules without choosing
unresolved payment, calendar, debt, or reserve policies. One contract avoids
premature cross-contract authorization and accounting. A version guard supports
the existing stable-named installation without installing tools during setup;
it does not establish byte-for-byte reproducible builds or dependency security.

Effect on acceptance, privacy, custody or bounty evidence:
The read-only scaffold does not accept or transfer funds. Full-circle adjustments
are exact for the confirmed whole-dollar payout grid. Installment remainder
allocation remains undecided. Build evidence establishes compilation only.

Unresolved gate / follow-up:
Resolve the specification gates listed in `docs/status.md` before affected
financial behavior. Review role/pause utilities before integrating OpenZeppelin.
Tests require an explicit user request under AGENTS.md. Deployment requires
specific transaction authorization.

Supersedes (if applicable): none.
