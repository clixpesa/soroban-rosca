# 0028: Phase 10 payouts and pool recovery

Date: 2026-11-07 (Africa/Nairobi)

Payout recipients and amounts derive from immutable activation and slot state. Fully discovered and fully funded groups gate every outgoing payout. Persistent circle/period receipts retain scheduled and actual timestamps and prevent duplicate settlement. Pool-owned vacancies settle as internal payout-to-pool recovery without a token transfer, borrower or fictitious fee. A delayed unresolved day-90 episode fails closed until the following default phase is integrated. This intermediate phase is not a public release candidate.

Validation actually performed: `cargo test -p rosca --locked`: 20 passed, 0 failed; formatting and whitespace checks passed. Added underfunded/date guards, member transfer/retry and internal vacancy recovery tests.

No live signatures, deployment, invocation or token transfers were performed.
Native protocol cases use the fixture token double; this is not live Circle SAC evidence.
