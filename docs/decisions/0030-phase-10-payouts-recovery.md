# 0030: Phase 10 payouts and pool recovery

Date: 2026-11-07 (Africa/Nairobi)

Status: source implementation of confirmed protocol rules; fresh deployment.

Payout recipients and amounts derive from immutable activation and slot state. Fully discovered and fully funded groups gate every outgoing payout. Persistent circle/period receipts retain scheduled and actual timestamps and prevent duplicate settlement. Pool-owned vacancies settle as internal payout-to-pool recovery without a token transfer, borrower or fictitious fee. A delayed unresolved day-90 episode fails closed until the following default phase is integrated. This intermediate phase is not a public release candidate.

Financial policy and role powers are unchanged. Storage additions require a fresh
deployment; no upgrade or live migration is provided.
