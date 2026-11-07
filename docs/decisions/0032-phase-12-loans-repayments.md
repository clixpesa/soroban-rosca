# 0032: Phase 12 simple-interest loans and repayments

Date: 2026-11-07 (Africa/Nairobi)

Status: source implementation of confirmed rules; fresh-deployment schema.

Loans retain the original scheduled default time and separate contribution principal, retained service fees, penalties, daily fees and incurred interest. Fixed started 30-day periods charge 4% simple interest on their period-start principal, preserving fractional atomic carry. Repayment credits original principal oldest first, recovers actual advances once and protects cash for original obligations not yet covered. Remaining charges settle in economic due order across categories with stable ties. Principal clearance alone cannot grant completion or new joins while charges remain. Interest entries, catch-up cursors and repayment work are bounded; oversized allocations fail before receiving cash and may be split into exact smaller receipts without changing rounding.

Financial policy and role powers are unchanged. No upgrade or live migration is supplied.
