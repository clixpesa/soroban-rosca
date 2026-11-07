# 0031: Scheduled formal-default snapshots

Date / status: 2026-11-07 (Africa/Nairobi) / implementation

Materialize formal default only strictly after the earliest uncured missed
deadline plus 7,776,000 seconds. All incoming/outgoing financial paths and
complete funding discovery catch up first. Exact-boundary full cure retains
priority. Snapshot dates, balances, fee waivers and claims use the economic
cutoff rather than the delayed processing date.

Keep member-paid principal, paid fees, original-period discounts, coverage,
replacement and actual member cash separate. Pre-payout default replaces
remaining member principal without inventing a whole-circle borrower loan.
Reclassify actual outstanding advances as pool replacement; their original
funding remains recorded. Post-payout default recognizes the entire remaining
scheduled member contribution principal, net of promised discounts, once.

Forgo only unpaid service fees due strictly after the scheduled cutoff. Preserve
paid fees as actual-cash refund credit and due fees as charges. Apply pre-payout
credit offsets once in economic due order, using fee before penalty before daily
fee for same-time ties. Offsets and waived fees never become collected cash,
interest principal or new payout deficits. Remaining positive credit is a fixed
refund liability; remaining charges stay separate from contribution principal.

The immutable default registry supports complete subsequent claim discovery.
Noncash obligation clearance has its own deadline marker and cannot fabricate a
payment receipt or objective completed-circle history. An executed slot/refund
cannot be restored into a duplicate member benefit. This implements confirmed
policy in decisions 0020–0023 without additional operator financial discretion.
