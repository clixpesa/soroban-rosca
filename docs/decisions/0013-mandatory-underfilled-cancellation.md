# 0013: Mandatory cancellation with three empty slots at cutoff

Date / status: 2026-11-04 / user-confirmed policy; implementation pending

Context and user requirement:
The user explicitly confirmed: "Yes, With three or more empty slots at cutoff
the circle must be cancelled". This resolves the discretionary versus mandatory
cancellation question left open in decision 0012. The response specifically
confirms cancellation; calendar/start/exit-boundary questions remain open.

Verified sources / versions / environment:
The user's confirmation, protocol plan section 2.5.1, and decision 0012.
No new SDK/API, dependency, network, or runtime claim is made.

Decision:
Three or more empty slots at join cutoff require cancellation, with no
operator override. Count actual member enrollment at cutoff before assigning
pool positions. A six-month circle needs at least four members, a ten-month
circle at least eight, and a twelve-month circle at least ten to be eligible
to continue under the two-vacancy pool model. Funding checks still apply.

An enrolled member or operator may finalize required cancellation at or after
cutoff. A transaction is still necessary: this is a mandatory outcome, not an
autonomous scheduled job. Delayed finalization must not let the failed circle
activate, accept further contributions, receive vacant-slot payout funding,
or execute payouts. Permit refund settlement and retain original circle history.

Cancellation releases the cancelled circle's capacity reservations through its
finalization process. Actual member-paid pre-cutoff USDC, including installment
fees, remains fully refundable under decision 0012; pool-funded sums are excluded.
Keep those refund liabilities backed until settled.

The threshold applies to empty slots at enrollment cutoff. Subsequent defaults
follow their own existing coverage/accounting model; this decision neither
retroactively cancels a continuing circle nor limits later default coverage
to two replacement positions.

Reason and tradeoff:
A fixed threshold bounds initial pool-held vacancies and removes operator
discretion to continue a circle beyond that threshold. Pending processing cannot
be used to bypass the rule or collect more member funds after failure is known.

Effect on acceptance, privacy, custody or bounty evidence:
This records future lifecycle and refund protection. No circle has been cancelled,
no capacity ledger changed, and no member funds moved. Current contract code is
unchanged; enrolled members and cancellation entry points remain unimplemented.

Unresolved gate / follow-up:
Exact exit equality, cohort-start payment boundary, final-48-hour joining consent,
eligible-vacancy reserve gates, claim lifecycle/revocation, arrears, lower reassessed
capacity, and remaining role controls are not selected by this confirmation.

Supersedes (if applicable): decision 0012's open mandatory-versus-permitted
cancellation question. That record and the other confirmed policies remain
historical; no deployment or migration is changed.
