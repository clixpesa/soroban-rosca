# Phase 16 scenario matrix

Prepared: 2026-11-07; refreshed for the three-contract release on 2026-11-08. Network: Stellar Testnet only. Release hashes and expected
IDs: [manifest](../../config/testnet-release.json). Local results: [loan extraction](0035-loan-manager-contract.md).

No public scenario below was executed. Transaction hashes, observed ledger times,
actual token deltas and settlement timestamps remain absent. Fill those columns
only from confirmed transactions. Source/fixture coverage is not a live result.

| Scenario | Expected behavior | Local coverage | Public result / transaction |
|---|---|---|---|
| Fund three public role accounts | Three distinct accounts; no Mainnet/key disclosure | Public checks only | Pending / none |
| Upload/create immutable trio | Exact hashes; reserve and loans bind future core; core checks empty reserve and zero loan count | Native + exact WASMs | Pending / none |
| Read roles, asset, reserve/loan bindings and custody | Reviewed Testnet USDC; zero initial controlled cash | Native + exact WASMs | Pending / none |
| Seed all nine circles | $180/$240/$300 × 6/10/12 months; December 1 cohort; fixed original calendars | ABI-validated drafts | Pending / none |
| Assessment, replacement, revocation, role rotation and enrollment pause | Minimal claims; current-version validity; distinct roles; existing payment paths retained | Source implementation; not a full release-WASM rotation campaign | Pending / none |
| Join and scheduled combined capacity | Original month reservations, slot-1 history, explicit binding consent | Fixture setup/source; exhaustive overlapping-history resources pending | Pending / none |
| Partial/exact-deadline payment and retry | Inclusive deadline; cumulative atomic allocation; same receipt transfers once | Native + exact WASMs | Pending / none; starts December 1 |
| Exit or mandatory underfill cancellation and protected refund | Allowed dates; actual member cash including collected fees; fixed recipient; no pool credit | Native + exact WASM financial cases; actual SAC pending | Pending / none |
| Eligible activation with no buffer | Preserve capacity/rounds, immutable vacancies and escrow release | Native + exact WASMs; 12-member resource case | Pending / none; December 15 cutoff |
| Aggregate group discovery/shortfall and partial funding | Complete original-date membership; future cash protected; no settlement until full group backing | Native + exact WASMs including shared circles | Pending / none; December 28 first deadline |
| Member payout and pool-owned recovery | Original recipient/amount; settle once; vacancy recovery internal | Six complete native + WASM circles | Pending / none; December 30 first payout |
| Explicit authorization and token fault rollback | Incomplete operator tree/direct reserve mutation fail; token failure rolls back all three contracts, including loan origination, interest and receipts | Native + exact WASMs, token double | Pending / none; no live token fault injection planned |
| Two misses, two penalties, capped daily fee and cure | Original clocks; no split-rounding benefit; per-enrollment episode reset | Native + exact WASMs | Pending / none; real deadlines required |
| Exact day-90 cure/default snapshots and fee waiver | Exact-boundary cure wins; otherwise fixed refund/loan bases; future undued fees foregone | Native + exact WASMs | Pending / none; cannot accelerate ledger clock |
| Principal-first simple-interest loan repayment | Started 30-day interest retained; next base changes; original obligations credited; no duplicate advance | Native + exact WASMs | Pending / none |
| Normal and standalone refund groups | Fixed claims; complete snapshots; all-group funding; existing assignments cannot bypass blocked groups | Native + exact WASMs | Pending / none |
| Archived-state restoration and durable retry | Restore original financial identities; never recreate liabilities/receipts | Maintenance implemented; restoration evidence pending | Pending / none |
| Formal-default entitlement restoration | No public restoration route; cannot grant duplicate benefits | Unavailable; exact-day-90 cure supported | Unavailable |
| Long live 6/10/12-month observations | Track original dates, actual times and resets honestly | Six controlled-time histories pass | Pending / none; Testnet resets may interrupt |

After each actual scenario reconcile reserve token movement with controlled cash,
protected refunds, payout/reward backing, free pool cash and noncash receivables.
Retain original economic timestamps separately from processing/settlement time.
The pool has no direct operator withdrawal or free-form financial transfer path.
