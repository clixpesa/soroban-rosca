# 0029: Phase 11 scheduled formal-default snapshots

Date: 2026-11-07 (Africa/Nairobi)

Added immutable day-90 records, deterministic claim discovery indexes, strict
conversion timing, separate pre-payout principal replacement/post-payout debt,
future unpaid service-fee waiver, actual-cash refund credit, once-only offsets,
remaining charge balances and bounded TTL maintenance. All schedule and payment
history remains attached to original periods.

The native snapshot tests cover the exact day-90 nondefault boundary, fixed
positive pre-payout credit including paid fees, due/future fee separation,
noncash replacement rather than invented principal, retained excess charge debt,
registry/retry identities and delayed processing. The slot-3 fixture pays $32.10
($30 contribution plus $2.10 fee), then first misses December 28, 2026. At its
March 28, 2027 cutoff the fixed refund is $1.551 after $8.40 unpaid due fees,
$2.889 penalties and $19.26 daily fees; only the unpaid April $2.10 fee is waived.

Observed verification commands, integrated transfer/debt evidence and any
remaining limitations are recorded in the phase completion update. No public
Testnet transaction, deployment or independent audit is claimed by native tests.

Integrated validation: `cargo test -p rosca --locked` passed 27 tests, including
late payout redirection before recipient selection, no new replacement borrower
debt, actual post-payout $150 principal and prevention of fictitious completion.
The delayed multi-member case initially exceeded the 16 KiB event resource
limit. Daily catch-up now emits one range summary, retaining all individual due
charges in storage; the default event is compact and its full snapshot remains
queryable. The same case now passes with default transaction limits enabled.

Formal-default restoration is not exposed in this phase. The integrated release
still needs a reconciled pre-benefit restoration path; no benefit can be duplicated
through a settled payout/refund. No public release readiness is claimed here.
