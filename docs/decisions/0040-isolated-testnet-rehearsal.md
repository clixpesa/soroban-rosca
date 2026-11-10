# 0040: Isolated $18 Testnet faucet rehearsal

Date: 2026-11-08 (Africa/Nairobi)
Status: implemented; immediate public rehearsal passed; calendar lifecycle pending
Finalization reviewed: 2026-11-10 (Africa/Nairobi)

The user selected "Use the separate $18 Testnet circle" after reviewing the
conflict between the 20-USDC member budget and the standard $180 minimum payout.
They also approved public Testnet simulation of the three existing release
artifacts and reported completing Circle's first human verification/claim.
The initial pending-choice record is [decision 0039](0039-testnet-faucet-budget.md).

Add a default-off `testnet-rehearsal` feature to the core. It admits exactly an
18-USDC payout for six-month circles in addition to standard configurations.
Keep standard minimum/maximum/step constants and ordinary builds unchanged.
The existing constructor continues to enforce the Testnet passphrase and native
Circle USDC identity. No feature disables those guards.

Five newly generated members occupy slots 2–6. Slot 1 is a pool-owned vacancy,
since first-time members cannot occupy it. Six on-time installments per member
total 19.80, 19.26, 18.00, 17.64 and 17.28 USDC respectively. The pool's gross
scheduled requirement is 19.08 USDC: 18 of vacancy principal plus 1.08 of member
discounts. An actual operator top-up credits reserve cash; a faucet grant alone
does not. Full prepayment retains enrollment-refund protection before cutoff.

This changes the admitted payout amount for one explicitly selected rehearsal.
It does not change percentage schedules, roles, custody, obligation allocation,
discount funding, cancellation thresholds, default/loan rules, or financial
dates. Unscheduled late/default charges are outside the on-time 20-USDC budget.
Calendar-gated public Testnet work remains deferred to its actual boundaries.

Build to a separate target/output directory; preserve the previously reviewed
standard release WASMs and manifest. A new rehearsal manifest records all three
artifact hashes, ABI sidecars and newly derived instance IDs. Reserve and loans
must bind to the new future core before that core is constructed. No existing
contract is upgraded and Mainnet remains unavailable.

After the deployment approval gate, the user explicitly authorized six
upload/create broadcasts, the 20-USDC top-up, five synthetic claims and
enrollments, thirty installments, payment retries and the separate 0.10-USDC
exit/refund/retry. All 59 signed rehearsal transactions and 92 assertions passed
on November 8. Read-only reconciliation on November 10 confirmed all 120 USDC:
111.98 in reserve and 8.02 in member wallets. See
[execution evidence 0038](../evidence/0038-isolated-testnet-rehearsal.md).
Activation, explicit enrollment completion, mandatory disposable-circle
cancellation and six real-date payout rounds remain later lifecycle steps.
