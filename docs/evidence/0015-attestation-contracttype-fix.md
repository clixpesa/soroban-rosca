# 0015: Attestation contracttype compilation fix

Date: 2026-11-05 (Africa/Nairobi)

The user reported the SDK-generated `ScVal`/`Option<AssessmentRevocation>` trait
error at `attestation.rs:54`. Existing native compiler diagnostics in
`target/debug/.fingerprint/` contain the same E0277. Inspection of the pinned
SDK/XDR source confirmed the incompatible optional conversion bounds.

Changes:

- `contracts/rosca/src/attestation.rs`: explicit revocation enum and equivalent
  submission, eligibility, and revocation state handling.
- `contracts/rosca/src/lib.rs`: public re-export of `RevocationStatus`.
- `README.md` and `docs/status.md`: format boundary and implementation status.
- `docs/decisions/0017-assessment-revocation-encoding.md` and
  `docs/decisions/README.md`: encoding decision and index entry.
- `docs/evidence/0015-attestation-contracttype-fix.md` and
  `docs/evidence/README.md`: diagnosis, actual validation, and index entry.

Validation actually performed:

- `cargo check --workspace --all-targets --offline --locked` exited 0. This
  compiles the native targets with the relevant SDK utilities; it executes no
  tests.
- `cargo fmt --all -- --check` exited 0.
- `bash scripts/build.sh --package rosca` exited 0, using pinned Rust/Cargo
  1.99.1 and Stellar CLI 28.1.0. The optimized RoSCA WASM is 48,607 bytes,
  exports 29 functions, and has CLI-reported hash
  `563ba7a6d1519474fd43f274111209c1942f30018fbadd819d6c7bf78e5bb409`.
- `git diff --check` exited 0.
- Read-only diff inspection confirmed that exact submission/revocation retries
  preserve the existing record and that revoked claims still fail eligibility.

No tests were added or run. No deployment, invocation, simulation, signing,
transfer, or other network transaction was performed. The record encoding now
requires fresh deployment; no migration or runtime correctness is established.
See [decision 0017](../decisions/0017-assessment-revocation-encoding.md).
