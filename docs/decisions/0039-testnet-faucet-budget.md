# 0039: Preserve circle rules while the faucet-budget choice is pending

Date: 2026-11-08 (Africa/Nairobi)
Status: operational preparation recorded; financial choice pending

Historical stage: the user subsequently approved the isolated configuration and
its specific broadcasts. [Decision 0040](0040-isolated-testnet-rehearsal.md) records
that approval; [evidence 0038](../evidence/0038-isolated-testnet-rehearsal.md)
records subsequent execution. The pending statements below describe this
initial preparation stage.

The user requested an actual Testnet rehearsal, generated member addresses,
funding through Stellar Friendbot and Circle's faucet, and a circle whose entire
scheduled member contributions fit a 20-USDC grant per address. That request
authorizes the account/funding preparation recorded in
[evidence 0037](../evidence/0037-testnet-faucet-rehearsal.md). It does not resolve
the conflict between that budget and the current minimum payout rule.

The [protocol plan](../ROSCA_PROTOCOL_PLAN.md) and
[`rules.rs`](../../contracts/rosca/src/rules.rs) require payouts in $60 steps
from $180 through $24,000. Even the cheapest complete schedule, the $180
12-month slot 12 with its 8% discount, requires $165.60. A 20-USDC grant can
cover a first installment for some supported circles, but cannot cover every
installment for any current slot. Longer duration does not reduce the full
scheduled member total to $20.

Continue reversible and expressly requested account preparation while retaining
the current financial rules and release artifacts. Reuse the three existing
role accounts and generate five member accounts for proposed slots 2–6 of a
six-month rehearsal. Leave slot 1 available for a pool-owned position: first-time
members cannot occupy it, and five actual members leave only one vacancy.
Account generation and funding do not enroll members or activate a circle.

A proposed **separate Testnet-only** $18 six-month circle would have the
following unmodified rate schedule for those five members:

| Slot | Each of six installments (USDC) | Full scheduled member total (USDC) |
|---|---:|---:|
| 2 | 3.30 | 19.80 |
| 3 | 3.21 | 19.26 |
| 4 | 3.00 | 18.00 |
| 5 | 2.94 | 17.64 |
| 6 | 2.88 | 17.28 |

These are a budget proposal, not valid terms accepted by the current release.
The user has not yet approved a Testnet-only payout-grid exception. No financial
code, protocol plan, existing release manifest, or AGENTS.md rule is changed by
this record. If approved, a separate test artifact and release inventory must
identify the exception explicitly; existing release hashes cannot describe that
changed artifact. Pool obligations and discounted portions still need actual
reserve backing under the ordinary accounting guards. The
[conditional scenario plan](../../config/testnet-smoke-plan.json) records $18
of gross vacancy principal plus $1.08 of promised discounts, totaling $19.08
before any recovery or fee receipts. The member totals assume on-time payment
and exclude unscheduled late/default charges and XLM network fees.

The immediate alternative offered is to retain the current $180 minimum and
test one installment and its permitted enrollment refund. It would be a limited
smoke test, not payment of every installment or completion of a circle. Obtain
additional USDC if a full supported member schedule is still required. The
[Circle faucet](https://faucet.circle.com/) currently states 20 USDC per address
per blockchain every two hours; that is a cooldown limit, not a lifetime grant
cap. Do not create extra addresses to evade faucet limits. The five member
addresses represent the proposed five members, not auxiliary funding collectors.
Real Testnet calendar dates remain
in force under either choice; the requested rehearsal does not authorize an
accelerated ledger clock.

Live account funding and native-USDC trustline transactions are now recorded.
An initial ordinary Circle form submission for member slot 2 encountered human
verification; its observed USDC balance remains zero. No challenge was solved
automatically or retried. Remaining claims, contract deployment and the complete
RoSCA integration test remain pending. A separate automatic approval review
rejected sending the three internal WASM artifacts to the public RPC for upload
simulation because specific approval
for that exposure was missing. The requested approval remains pending; this
record grants neither artifact-exposure approval nor financial-rule approval.

This operational decision supplements [decision 0038](0038-three-contract-release-preparation.md)
without superseding any product rule or claiming an invented user approval.
