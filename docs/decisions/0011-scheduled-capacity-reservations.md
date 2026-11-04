# 0011: Reserve scheduled monthly capacity even after early payment

Date / status: 2026-11-04 / user-confirmed policy; implementation pending

Context and user requirement:
After an explanation of scheduled-capacity versus unpaid-balance checks, the
user replied: "proceed with A". Choice A reserves the full contribution schedule
on enrollment and keeps early-paid installments counted in their scheduled
months when considering further joins.

Verified sources / versions / environment:
The user's response, the preceding question/explanation, and protocol plan
section 2.5 with decisions 0008–0010. This is a product-policy record; no new
SDK/API, dependency, network, or runtime behavior is claimed.

Decision:
Reserve the member's full scheduled contribution calendar when accepting a
join. Use each round's nominal year/month. Early payment marks the installment
paid but does not remove its original scheduled contribution from that month's
capacity calculation, including a future month paid in advance. Do not move
the reservation into the actual payment month or replenish capacity merely
because the remaining unpaid amount is zero. Evaluate every affected month
of a proposed new circle, including other circles' paid scheduled installments.

For a member with $60 monthly capacity, a final $30 November installment paid
on November 5 still leaves only $30 for a proposed circle starting in November.
A new $40/month circle fails November's $70 combined scheduled total. If the
old circle has no December installment, a December start avoids that overlap,
subject to all other checks. Paying one month never establishes affordability
for later months with overlapping schedules.

Payment/completion and capacity consumption are separate: settling obligations
does not have to wait for a reservation month to pass, and recording payment
does not by itself free that scheduled month's capacity for another join.

Reason and tradeoff:
The attestation measures sustainable monthly contribution capacity. Counting
only remaining debt would let early payment reduce the measured monthly total
without changing assessed capacity. The selected rule can be conservative for
members who prepay, but preserves the scheduled-month assessment model.

Effect on acceptance, privacy, custody or bounty evidence:
This changes future enrollment eligibility checks, not financial terms, amounts
owed, payout rights, or actual token balances. A capacity reservation is not a
cash escrow, debt, or token transfer. Completion remains based on fully paid
obligations; objective completion accounting is still unimplemented.

Unresolved gate / follow-up:
Voluntary exit/slot changes, unfilled-circle activation/cancellation, any release
of cancelled reservations, pre-activation payments/refunds, arrears, and lower
reassessed capacity still need decisions. Do not infer those policies from A.
Claim lifecycle/revocation and remaining role controls also remain open.

Supersedes (if applicable): resolves the early-payment and initial full-schedule
reservation questions left open in decisions 0008–0010. Those records remain
historical. No contract code, deployment, or migration changes in this step.
