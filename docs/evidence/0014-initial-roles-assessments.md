# 0014: Initial roles and assessment lifecycle implementation

Date: 2026-11-04 (Africa/Nairobi)

## Request and scope

The user accepted A for administrator/still-authorized-issuer revocation and
one current assessment per member with permanent replacement/no fallback.
The original implementation request and accumulated confirmed policies support
the initial role and assessment layer recorded in
[decision 0016](../decisions/0016-assessment-revocation-replacement.md).

This step implements the fixed three-account setup, guardian enrollment flag,
native-assessor submission, current-record validity, individual revocation,
version/retry controls, audit events/hashes, and bounded TTL maintenance.
Role rotation/removal/handover and actual member enrollment remain pending.

## Files changed in this implementation step

| File | Change |
| --- | --- |
| `contracts/rosca/src/access.rs` | Fixed role configuration, distinct-account validation, guardian flag, future join guard, events, and instance TTL. |
| `contracts/rosca/src/attestation.rs` | Minimal current claims, sequential versions, native authorization, validity/revocation, permanent replacement, retry handling, audit hashes/events, and per-record maintenance. |
| `contracts/rosca/src/error.rs` | Additional stable role/assessment errors and checked-counter error description. |
| `contracts/rosca/src/lib.rs` | Four-argument constructor, public role/assessment types, and nine new control/claim entry points. |
| `README.md` | Updated APIs, fixed-role scope, claim lifecycle, and pending member operations. |
| `config/README.md` | Constructor role arguments and unchanged deployment/inventory boundaries. |
| `AGENTS.md` | Confirmed claim revocation/replacement and current fixed-role boundary. |
| `docs/ROSCA_PROTOCOL_PLAN.md` | Confirmed choices and initial implementation boundary. |
| `docs/status.md` | Implementation continuation, actual validation, and remaining scope. |
| `docs/decisions/0016-assessment-revocation-replacement.md` | User choices, implementation decisions, sources, and limits. |
| `docs/decisions/README.md` | Decision index. |
| `docs/evidence/0014-initial-roles-assessments.md` | This record. |
| `docs/evidence/README.md` | Evidence index. |

Earlier changes in the working tree were preserved. This step did not change
the circle/calendar/economic rules, accounting kernel, reserve-transfer logic,
asset allowlist, manifests, lockfile, network TOML inventories, or starter source.

## Research and inspection actually performed

- Read current instructions, plan, status, record indexes, and existing contract
  source before implementation.
- Used Context7 to resolve the official `/stellar/rs-soroban-sdk` repository and
  query native argument-bound authorization, persistent storage/TTL, canonical
  XDR hashing, and typed events. Checked the needed API behavior against local
  SDK 28.0.0 sources; pinned primary-source links are in decision 0016.
- Read-only source review inspected constructor identity checks, storage-key
  separation, authorization, same-version retry handling, expiry/revocation,
  sequential versions, archival identity, stale-version revocation, and absence
  of fallback. No actionable issue remained in that inspection. This is source
  inspection, not runtime/security validation or an independent audit.
- Confirmed the source does not add role rotation/handover, member enrollment,
  member funds, completion history, or edits to circle economics.

## Validation actually performed

- Ran `cargo fmt --all` and `cargo fmt --all -- --check`; the formatting check
  exited 0.
- Ran `bash scripts/build.sh`, enforcing Rust/Cargo 1.99.1 and Stellar CLI
  28.1.0, then `stellar contract build --locked`. The workspace build exited 0:

  | Artifact | Optimized size | CLI-reported WASM hash |
  | --- | ---: | --- |
  | `target/wasm32v1-none/release/rosca.wasm` | 48,009 bytes | `78798e9594918fdddd7821f683f979fa64dc538a18ff256c3f029dc0a4230305` |
  | `target/wasm32v1-none/release/hello_world.wasm` | 633 bytes | `d7ca95042e364820bbfc260b1ece7eab37ee0d18f15eee84d7eeadef1e76afe2` |

  RoSCA reported 29 exported functions. This establishes compilation and artifact
  creation only. Generated artifacts remain outside version control.
- Ran `git diff --check`; it exited 0. Inspected final status and changed-file
  scope. No staging, commit, or repository initialization was performed.

## Evidence limits and next work

No tests were added or run without an explicit request. No constructor,
authorization, pause, claim, retry, revocation, hashing, archival, or lifecycle
scenario was executed. No invocation, simulation, signing, deployment, upgrade,
transfer, or other transaction was broadcast; no live network state was inspected.
No runtime correctness, security audit, or release readiness is claimed.

The constructor change requires fresh deployment; no migration is supplied.
Initial role accounts remain fixed. No live role addresses or signing material
were selected, requested, or configured. The Testnet-only allowlist and blank
deployment inventories remain in force; Mainnet remains unsupported.

An eligible assessment is a validity readout, not an approved circle join.
Capacity reservations, slot uniqueness, slot-1 completion history, enrollment
dates/consent, vacancy funding, refunds, and financial settlement still need their
own implementation. Future role transitions must preserve issuer-at-issuance
history and enforce the agreed revocation policy without invalidating claims
solely because their assessor was removed.
