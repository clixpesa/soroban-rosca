# 0014: Inclusive collection start and exit deadline; binding late joins

Date / status: 2026-11-04 / user-confirmed policy; implementation pending

Context and user requirement:
The user confirmed "yes the timing matches intent" after reviewing the
November 1 cohort example: collection from November 1, exit through November 13
inclusive, joining strictly before November 15, all at 00:00 UTC, with joins
during the final 48 hours binding after the exit opportunity closes.

Verified sources / versions / environment:
The user's confirmation, plan sections 2.4 and 2.5.1, and decisions 0012–0013.
The existing calendar stores `starts_at` and `join_cutoff`; this policy update
does not change that module or assert runtime enforcement of the new rules.
No new SDK/API, dependency, or network claim is made.

Decision:

- Collections may begin when `now >= starts_at`, where start is the circle's
  cohort date at 00:00 UTC, not its scheduled opening one month earlier.
- Set the voluntary-exit deadline to `join_cutoff - 172,800 seconds`.
  Exit remains allowed when `now <= exit_deadline`, including equality.
- Enrollment remains `opens_at <= now < join_cutoff`, subject to the other
  previously confirmed membership and authorization checks.
- A join at `exit_deadline < now < join_cutoff` is binding because voluntary
  exit has closed. Disclose this condition for late joins. At exactly the exit
  deadline, the inclusive exit rule still applies.

For a November 1 cohort, all at 00:00 UTC / 03:00 Africa/Nairobi:

| Milestone | Timestamp date |
| --- | --- |
| First permitted collection | November 1 |
| Last permitted voluntary exit, inclusive | November 13 |
| Join cutoff, excluded | November 15 |

Apply these boundaries to both cohort types using their stored dates. Other
payment/lifecycle checks remain necessary; this does not settle acceptance or
processing order exactly at a contribution deadline. A pause of new enrollment
does not revoke allowed exit/refund rights for existing enrollment. Mandatory
circle cancellation/refunds remain separate from voluntary-exit closure.

Reason and tradeoff:
Explicit inclusive and exclusive comparisons settle the precise enrollment
boundaries while preserving the confirmed calendar and the 48-hour exit buffer.
Members may still join after voluntary exit closes, with binding terms disclosed.

Effect on acceptance, privacy, custody or bounty evidence:
This records future behavior, not an implementation, collection, exit, binding
join, or refund. Current circle economics and deadline/payout dates are unchanged.
No source, deployed state, role assignment, or token balance changed in this step.

Unresolved gate / follow-up:
Claim lifecycle/revocation, remaining role controls, eligible-vacancy reserve gates,
arrears, reduced reassessed capacity, and objective completion tracking remain
separate open work. No authorization to test or broadcast was inferred.

Supersedes (if applicable): the timing and final-48-hour joining questions left
open in decisions 0012–0013. Earlier records remain historical.
