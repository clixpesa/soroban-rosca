# 0016: Phase 05 enrollment escrow preparation

Date: 2026-11-05 (Africa/Nairobi)

The user requested Phase 05 role rotation/handover, stored enrollment, and
member-specific authorized token/accounting transitions. This preparatory step
implements the confirmed protected-cash arithmetic while the plan's unresolved
role, capacity, and payment-boundary choices await the user's answer.

Files changed in this step:

- `contracts/rosca/src/accounting.rs`: three checked, immutable escrow, release,
  and reserved-refund arithmetic methods. Existing methods are unchanged.
- `docs/status.md`: preparation status and remaining policy gates.
- `docs/decisions/0018-phase-05-enrollment-escrow.md` and its index: implementation
  decision and explicit pending-policy boundary.
- `docs/evidence/0016-phase-05-enrollment-escrow.md` and its index: this record.

Pre-existing working-tree changes, including the assessment encoding fix and
its records, were preserved.

Research and source inspection:

- Read the protocol plan, workspace instructions, status, and existing contracts.
- Used the Stellar smart-contract and Context7 skills; resolved the official
  SDK repository and queried authorization/token transfers and storage/TTL.
  Checked relevant APIs against locally installed SDK 28.0.0 primary source;
  links appear in decision 0018.
- Reviewed the new arithmetic and caller responsibilities. Escrow increases
  controlled/refund cash equally; release preserves controlled cash because
  `base + fee - reward = member`; refund settlement reduces controlled/refund
  cash equally. This was source inspection, not executed lifecycle verification.

Validation actually performed:

- `cargo check --workspace --all-targets --offline --locked` exited 0; this
  compiled native targets without executing tests.
- `cargo fmt --all -- --check` exited 0.
- `bash scripts/build.sh --package rosca` exited 0 using the unchanged pins:
  optimized WASM 48,607 bytes, 29 exported functions, hash
  `563ba7a6d1519474fd43f274111209c1942f30018fbadd819d6c7bf78e5bb409`.
  The artifact matches the prior build because the new arithmetic has no ABI
  caller and is removed as unused code.
- `git diff --check` exited 0 after implementation and documentation updates.

No tests were added or run. No member lifecycle, escrow release, refund,
authorization, or token-transfer scenario was executed. No signing, simulation,
deployment, upgrade, or other network transaction was performed. No runtime
correctness, security audit, or completed Phase 05 is claimed. New kernel methods
are not reachable through the contract ABI; role/member lifecycle work remains
pending the required product choices.
