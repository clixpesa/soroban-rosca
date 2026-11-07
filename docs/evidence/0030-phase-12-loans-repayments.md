# 0030: Phase 12 simple-interest loans and repayments

Date: 2026-11-07 (Africa/Nairobi)

Loans retain the original scheduled default time and separate contribution principal, retained service fees, penalties, daily fees and incurred interest. Fixed started 30-day periods charge 4% simple interest on their period-start principal, preserving fractional atomic carry. Repayment credits original principal oldest first, recovers actual advances once and protects cash for original obligations not yet covered. Remaining charges settle in economic due order across categories with stable ties. Principal clearance alone cannot grant completion or new joins while charges remain. Interest entries, catch-up cursors and repayment work are bounded; oversized allocations fail before receiving cash and may be split into exact smaller receipts without changing rounding.

Validation actually performed: `cargo test -p rosca --locked`: 32 passed, 0 failed; formatting and whitespace checks passed. Cases include $150-to-$100 principal repayment, retained $6 interest, next-period $4 interest, original-period backing, atomic carry across 25 periods, exact retries, charge order and charge-only debt.

No live signing, deployment or transaction was performed. Native transfer cases use a fixture token double, not live Circle SAC evidence.
