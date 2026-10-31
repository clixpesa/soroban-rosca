# 0005: Explicit UTC calendar and cohort-relative opening

Date / status: 2026-10-31 / user-confirmed product rules; Phase 03 implementation

Context and user requirement:
The user requested Phase 03, starting with calendar resolution. The plan left
times, cutoff equality, the 30th/month-end interpretation, leap-year deadlines,
and the opening convention ambiguous. After discussion of enrollment windows,
the user explicitly directed that the November 15 cohort open October 15 and
confirmed the same calendar rule for both cohorts, rather than equal day counts.

Verified sources / versions / environment:

- Protocol plan section 2.4 and the user's calendar selections in this session.
- Context7 resolved `/stellar/rs-soroban-sdk`; ledger timestamp documentation
  establishes Unix seconds excluding leap seconds. Checked against the retained
  [SDK 28.0.0 ledger source](https://github.com/stellar/rs-soroban-sdk/blob/v28.0.0/soroban-sdk/src/ledger.rs).
- Gregorian date calculations are project business logic, with no added date
  dependency. WASM/source validation is recorded separately in evidence 0003.

Decision:

- Every named date is at 00:00 UTC, displayed as 03:00 Africa/Nairobi.
- Opening is one calendar month before the cohort date on the same day:
  November 1 opens October 1; November 15 opens October 15.
- Enrollment's time condition is `opens_at <= now < join_cutoff`.
  The cutoff is the start of the named cutoff date, not its end.
- A 1st cohort closes joining on its month's 15th and pays on the 30th,
  including in 31-day months. A nominal February round pays March 1.
- A 15th cohort closes joining on the following month's 1st and first pays on
  that month's 15th.
- Contribution deadlines are exactly 172,800 seconds before payout. For the
  February rollover, this is February 27 normally and February 28 in leap years.
- Round recurrence advances nominal months, not actual rolled dates.
  February's March 1 payout is followed by March's March 30 payout.
- Payout time eligibility begins at its explicit timestamp. Future payout
  execution must still enforce funding and all other lifecycle rules.

Reason and tradeoff:
The shared calendar-month opening rule gives comparable enrollment windows;
it does not promise identical day counts. Scheduled opening to cutoff is
42–45 days for the 1st cohort and 45–48 for the 15th. In November 2026 those
windows are 45 and 47 days. The final opening rule supersedes the initially
selected preceding-nominal-payout-month interpretation before release.
Keeping nominal round identity prevents February rollover from shifting later
payouts. Integer Gregorian arithmetic avoids floating point and dependencies.

Effect on acceptance, privacy, custody or bounty evidence:
The pure `calendar` view previews dates without creating members, funding, or
token obligations. Stored circles keep the explicit results. Supported dates
are Gregorian 1970–9999; any input whose derived opening or last payout is
outside that range fails. No sensitive member information or signing material
is involved. Source inspection and compilation do not establish runtime
calendar correctness or release readiness.

Unresolved gate / follow-up:
Contribution acceptance at exact deadline, cure/suspension order, keeper
permissions, penalty recurrence, and default/interest anchors remain unresolved.
No enrollment or payout entry point is implemented in Phase 03. Tests still
require an explicit request, and broadcasts require specific authorization.

Supersedes (if applicable): the calendar gate in Phase 02; the plan's ambiguous
month-end wording, fixed February 27 example, and opening interpretation.

