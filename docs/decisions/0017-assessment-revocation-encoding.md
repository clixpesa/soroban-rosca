# 0017: Explicit assessment revocation encoding

Date / status: 2026-11-05 / implemented bug fix

The user requested a fix for `attestation.rs:54` and confirmed the diagnostic
`ScVal: TryFrom<&Option<AssessmentRevocation>>` is not satisfied.

SDK 28's `contracttype` macro generates a host-side XDR serializer when
`testutils` is enabled. The XDR conversion for `Option<T>` requires an
infallible `Into<ScVal>`, while the nested contract struct provides fallible
`TryFrom` conversions. The starter crate enables `testutils`, exposing this
error in workspace checks.

Use a public `RevocationStatus` contract enum with `NotRevoked` and
`Revoked(AssessmentRevocation)` variants. Preserve authorization, versioning,
eligibility, and idempotent retries. Retain all dependency pins. This avoids
manual serialization or a patched dependency for one optional field.

The stored/public record encoding changes from an optional map to a tagged
enum. This source is for fresh deployment; no migration is supplied for the
earlier format. No financial rule, claim-hash payload, or member balance changes.
Decision 0016's lifecycle policy remains in force.

Sources: Context7's official SDK library and the installed 28.0.0 sources,
including the SDK's
[struct macro](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk-macros/src/derive_struct.rs)
and Stellar XDR's
[option conversion](https://github.com/stellar/rs-stellar-xdr/blob/v28.0.0/src/scval_conversions.rs).

Actual checks and limitations are recorded in
[evidence 0015](../evidence/0015-attestation-contracttype-fix.md).
