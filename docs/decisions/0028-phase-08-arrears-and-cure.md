# 0028: Economic-time arrears episodes and cure

Date / status: 2026-11-07 (Africa/Nairobi) / implementation

The confirmed policies in decisions 0020–0023 are implemented using separately
stored enrollment-local episodes and chronological charge records. Processing a
missed deadline requires `now > deadline`. Each uncured episode receives at most
two 3% assessments, based on then-unpaid overdue scheduled components. Each
category retains its fractional atomic carry. Two consecutive missed deadlines
freeze simple daily fees at the second miss; daily accrual begins only after a
completed day from that round's original payout and ends at thirty days or cure.

Every charge stores its economic due timestamp. Pre-conversion settlement uses
oldest overdue installments first, then oldest charges; deterministic same-time
ties use penalty before daily fee and episode/ordinal. Cure requires both overdue
installments and required charges and remains available exactly at day 90.
Processing stops at the original conversion boundary pending formal default.

A per-member unresolved-episode count preserves the new-join block for charge-only
arrears after scheduled installments clear. It does not change existing payment,
capacity or assessment paths. Episode-local cure cannot resolve another enrollment.

No new financial policy, operator economic discretion, caller role or live
transaction authority is introduced. Stored episode/charge encodings require a
fresh deployment; no existing-contract migration is supplied.
