# 0027: Cumulative member obligations and independent payment identities

Date: 2026-11-07 (Africa/Nairobi)

Status: implementation of confirmed policy; fresh-deployment storage schema

Phase 07 stores principal net of promised discounts, fees, actual cash, coverage
and waiver components against each enrollment's original period. Payment request
identities are separate persistent records; exact authorized retries return the
original receipt and conflicting parameters fail. The whole-installment
`contribute` convenience entry point now collects only the remaining balance.

Allocate cumulative cash proportionally: cumulative principal is rounded down,
and the embedded fee receives the residual atomic unit. Compute each request's
component delta from cumulative totals, so splitting a request cannot change the
final principal/fee allocation. A one-atom increment may contain zero principal;
component accounting explicitly permits it without changing scheduled terms.

Contributions through the deadline inclusive are on time. A strictly elapsed
unpaid deadline still requires the next phase's catch-up before further payment.
Remove unpaid-deadline reservations only after the scheduled obligation is paid;
monthly capacity remains reserved independently. Completion reads actual
obligation balances and retains once-only completion history.

Track partial refundable principal and fees by original period. Allowed exits
and mandatory cancellations refund actual cash including paid embedded fees.
Activation releases only those identified escrow components, leaves ended
members' refunds protected and records promised discounts as unfunded. Future
prepayments remain identifiable by their original period for group reservation.

This changes source/storage, not confirmed amounts, fees, dates or roles. No
migration of a live deployment is supplied. Network writes remain unavailable
without the user's specific transaction authorization. Evidence and validation
results are recorded in evidence 0025.
