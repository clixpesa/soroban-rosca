# Onchain RoSCA/VSLAs

**A rotating savings and credit protocol on Stellar**  
RoSCA Protocol Project · Technical whitepaper · Version 1.0  
November 10, 2026

## ABSTRACT

Onchain RoSCA/VSLAs specifies a USDC-denominated rotating savings and credit
protocol implemented with Stellar smart contracts. Members select payout
positions in six-, ten-, or twelve-month circles and commit to immutable,
position-dependent contribution schedules. Earlier positions pay service fees;
later positions receive discounts funded by a contingency pool. Minimal
assessor-authorized claims constrain combined monthly commitments without
publishing the financial documents used for assessment. Three immutable
contracts separate circle policy, controlled USDC custody, and loan accounting.
Shared-deadline funding groups prevent selective settlement while a group's
liabilities remain underfunded. Deterministic rules govern partial payments,
arrears, default refunds, and noncompounding loan interest. The design makes
obligations and cash movements auditable while retaining explicit dependencies
on assessment quality, transaction submission, and actual pool liquidity.
This paper describes the confirmed specification and identifies the limits of
local and public-Testnet evidence as of its publication date. Conventional VSLA
share purchasing and proportional end-cycle share-out are outside the current
product.

## 1 INTRODUCTION

A rotating savings and credit association (RoSCA) turns repeated contributions
into a sequence of lump-sum payments. Its allocation rule determines who
receives liquidity early and who waits. Economic and algorithmic research
examines this timing problem, including the incentives created when members
have already received their payout. Those results depend on their models;
they do not establish the safety or welfare effects of this implementation.
[[1]](https://www.jstor.org/stable/2117579)
[[2]](https://arxiv.org/abs/2203.12486)

This protocol uses member-selected positions and a published pricing schedule.
Members pay in Circle-issued native USDC on Stellar, with one scheduled payout
per round. The contingency pool funds promised discounts, permitted vacant
positions, and missed contribution funding when cash is available. It records
those uses separately from service-fee income and member debt.
[[7]](https://www.circle.com/multi-chain-usdc/stellar)
[[11]](ROSCA_PROTOCOL_PLAN.md)

The protocol's principal design choices are:

- **Immutable circle economics.** Duration, payout, positions, contribution
  components, and calendar dates are fixed for each recorded circle.
- **Capacity across commitments.** Enrollment reserves a member's entire
  scheduled contribution calendar, including fees and discounts, against one
  assessed monthly capacity.
- **Separated custody and debt.** The core coordinates financial policy, the
  reserve holds controlled USDC, and the loan manager calculates debt without
  holding tokens.
- **Complete-group funding.** Payouts and assigned default refunds wait until
  their entire funding group is backed; operational delays preserve liabilities
  and original financial clocks.
- **Deterministic default accounting.** Actual member cash, principal, service
  fees, discounts, advances, refunds, penalties, and interest retain distinct
  identities through payment and recovery.

The objective is verifiable coordination of a savings-and-credit arrangement.
An onchain obligation does not ensure that a member will pay, that an assessor
will make a sound judgment, or that a top-up will arrive. No protocol rule
converts an unpaid receivable into spendable USDC.

### 1.1 Relationship to VSLAs

Village Savings and Loan Associations commonly accumulate savings through
share purchases, lend from those accumulated funds, and distribute savings and
earnings proportionally at cycle end. CARE's methodology also distinguishes a
separate social fund for emergencies from the savings-and-loan fund. Rotating
and accumulating associations therefore require different accounting and
allocation rules. [[3]](https://www.care.org/resources/vsla-training-manual/)
[[4]](https://www.care.org/our-work/economic-growth/savings-groups/vsla-101/)
[[5]](https://www.vsla.net/the-vsla-methodology/)
[[6]](https://www.sciencedirect.com/science/article/abs/pii/0305750X9400141K)

The title recognizes this broader savings-group context. The present release
implements fixed rotating payouts with contingency support and conversion of
unresolved obligations. It does not implement variable savings shares,
proportional annual share-out, independently requested productive loans,
member-voted emergency grants, or a member-voting constitution. Its contingency
pool is not an implementation of a conventional VSLA social fund. These
distinctions prevent a familiar savings-group name from implying financial or
governance features absent from the specification.

### 1.2 Scope and source hierarchy

The repository's [protocol plan](ROSCA_PROTOCOL_PLAN.md) is the governing product
specification. Its [decision records](decisions/README.md) explain confirmed
choices; [status](status.md) and [evidence](evidence/README.md) establish what has
actually been implemented or exercised. Older phase descriptions are historical.
This paper consolidates those sources without changing product rules. External
research supplies background, and Stellar documentation explains platform
mechanisms. Neither substitutes for the project's financial specification.
[[11]](ROSCA_PROTOCOL_PLAN.md) [[12]](status.md)

The paper follows the academic presentation of the Uniswap v4 whitepaper:
an abstract, numbered technical sections, explicit mechanisms, figures, and
numbered references. Its protocol content and illustrations are original to
this project; the format reference implies no affiliation or endorsement.
[[10]](https://app.uniswap.org/whitepaper-v4.pdf)

## 2 CIRCLE MODEL AND ECONOMICS

### 2.1 Circle parameters

A circle has a duration *n*, *n* payout positions, and *n* monthly rounds. Each
position receives the same fixed payout *P*, subject to its entitlement and the
funding rules. Supported durations are six, ten, and twelve months. Vacancies
and defaults do not shrink the circle or reprice other members' schedules.
[[11]](ROSCA_PROTOCOL_PLAN.md)

| Duration | Positions | Payout rounds |
|---:|---:|---:|
| 6 months | 6 | 6 |
| 10 months | 10 | 10 |
| 12 months | 12 | 12 |

Standard payout amounts are multiples of 60 USDC from 180 through 24,000 USDC,
inclusive: 398 choices. The intended opening catalog contains nine
configurations: 180, 240, and 300 USDC for each duration. These are product
templates, not a claim that nine ordinary circles are currently live.
The operator may create additional circles and demand-driven successors;
different circle identities may share an amount, duration, and cohort.
An identical creation retry returns the original record, while conflicting
reuse of its request identity fails. Terms are stored immutably at creation.

### 2.2 Position pricing

Let *r* be the position's signed, full-circle rate. Positive rates are service
fees; negative rates are pool-funded discounts. The rates apply to the payout
amount over the whole circle, rather than being charged afresh each month.
[[11]](ROSCA_PROTOCOL_PLAN.md)

| Position | 6 months | 10 months | 12 months |
|---:|---:|---:|---:|
| 1 | 14% | 15% | 16% |
| 2 | 10% | 12% | 14% |
| 3 | 7% | 9% | 11% |
| 4 | 0% | 6% | 7% |
| 5 | −2% | 3% | 4% |
| 6 | −4% | 0% | 1% |
| 7 | — | 0% | 0% |
| 8 | — | −2% | 0% |
| 9 | — | −4% | −2% |
| 10 | — | −6% | −4% |
| 11 | — | — | −6% |
| 12 | — | — | −8% |

In exact arithmetic, the full-circle components are:

```text
Base payout funding:             B = P
Service fee:                    F = P × max(r, 0)
Promised discount:              W = P × max(−r, 0)
Member's scheduled cash:        M = B + F − W        (1)
```

Each component is allocated independently across the contribution periods.
The member's contribution-principal component is *B − W*; fees do not reduce
that principal. A discount reduces the member's pay-in and is supplied by the
pool toward payout funding. It is not an additional token payment to the member
and never becomes borrower principal.

With every position occupied and every scheduled amount collected, aggregate
fees less discounts equal 25% of one payout for a six-month circle and 33% for
the ten- and twelve-month circles. These are schedule identities before
defaults, pool funding, and operating costs. They are neither member investment
yields nor predictions of pool profit.

### 2.3 Atomic-unit allocation

One USDC is represented by 10,000,000 atomic units. Amounts use integer
arithmetic without floating point or cents-only rounding. For a nonnegative
component total *X* allocated across *n* periods, period *i*, counted from one,
receives:

```text
q = floor(X / n);  s = X mod n
allocation(i) = q + 1 if i ≤ s, otherwise q          (2)
```

Apply this to base, service-fee, and discount totals separately, then calculate
each installment as allocated base plus fee minus discount. This gives
deterministic earliest-period remainders and exact component reconciliation.
The current standard payout grid and rates divide evenly, but the rule remains
explicit. Charge accrual uses cumulative fractional carry, described in
Section 7, rather than discarding a fraction on every call.
[[13]](decisions/0021-payment-allocation-charge-boundaries.md)

### 2.4 Worked six-month schedule

For a 180-USDC circle, the base installment is 30 USDC. The following amounts
assume ordinary on-time participation and preserve all published rates:

| Position | Full-circle member cash | Each installment | Pool discount per period |
|---:|---:|---:|---:|
| 1 | 205.20 | 34.20 | 0 |
| 2 | 198.00 | 33.00 | 0 |
| 3 | 192.60 | 32.10 | 0 |
| 4 | 180.00 | 30.00 | 0 |
| 5 | 176.40 | 29.40 | 0.60 |
| 6 | 172.80 | 28.80 | 1.20 |

Position 1's 34.20 installment consists of 30 contribution principal and 4.20
service fee. Position 6 contributes 28.80, with the pool supplying 1.20 toward
that period's 30 of base payout funding. Across all six positions, scheduled
cash totals 1,125 USDC for 1,080 USDC of payouts. The 45-USDC difference matches
25% of the 180-USDC payout, subject to the full-collection assumptions above.

## 3 CALENDAR, ENROLLMENT, AND CAPACITY

### 3.1 Explicit UTC schedules

Circles use cohorts on the 1st or 15th. Opening occurs one calendar month before
the cohort, preserving its day. Every named date is at 00:00 UTC, equivalent
to 03:00 in Africa/Nairobi. Recurring dates are stored explicitly as Unix-second
timestamps alongside their nominal year and month.
[[11]](ROSCA_PROTOCOL_PLAN.md)

| Cohort | Join cutoff | First payout |
|---|---|---|
| 1st | 15th of start month | 30th of start month |
| 15th | 1st of next month | 15th of next month |

Each contribution deadline is exactly 172,800 seconds before its payout.
The 1st cohort continues to pay on the 30th in 31-day months. A nominal February
30th becomes March 1, with a deadline of February 27 ordinarily or February 28
in a leap year. The following nominal March round pays March 30. February's
capacity reservation remains in February despite the actual March 1 payout.
The [2027 calendar](calendar/2027.md) provides concrete examples.

For example, a November 1, 2026 circle opens October 1, closes joining
November 15, has its first contribution deadline November 28, and first payout
November 30. A November 15 circle opens October 15, closes joining December 1,
and has its first deadline December 13 and payout December 15.

### 3.2 Boundary rules and exits

Joining is permitted from opening inclusive until cutoff exclusive. Contributions
may begin at the cohort timestamp inclusive, including the overlap with open
enrollment. A contribution at its deadline is on time; a miss exists strictly
afterward. A voluntary enrollment exit is allowed through `cutoff − 172800`
inclusive. Joining after that exit deadline but before cutoff is binding, and
the member must be told so before authorization.
[[11]](ROSCA_PROTOCOL_PLAN.md)

Allowed exits and mandatory cancellation refund actual refundable member-paid
cash, including collected installment service fees. Discounts, advances, and
other pool-funded amounts are excluded. These enrollment refunds remain fully
backed and protected; they are not the reserve-dependent default refunds
described in Section 8. Settlement is member-authorized to the recorded
recipient, with persistent receipts that survive position reuse and prevent
duplicate payment. Allowed exits and cancellation release their corresponding
capacity reservations without deleting history.

### 3.3 Minimum enrollment and pool-owned positions

At cutoff, evaluate actual enrolled members before assigning vacancies to the
pool. Zero, one, or two empty positions permit activation. Three or more require
cancellation, with no operator override. An enrolled member or the operator may
finalize that cancellation. Delayed processing cannot allow a failed circle to
activate, accept further contributions, or pay out. This cutoff threshold does
not apply to later defaults.
[[11]](ROSCA_PROTOCOL_PLAN.md)

The operator may finalize an eligible circle at or after cutoff without a
reserve buffer or full-lifetime prefunding. The activation snapshot fixes its
members and pool-owned vacancies. A vacancy retains the original position and
rounds: the pool supplies its base contributions and receives its payout as an
internal pool recovery. There is no fictional member, borrower, service-fee
self-payment, or completion credit. Promised discounts to actual members remain
separate funding requirements. Activation establishes the roster; it does not
establish cash readiness for any payout.

### 3.4 Minimal assessment claims

An authorized assessor reviews bank and/or mobile-money information offchain
and submits a compact claim onchain through native account authorization.
This release does not require members to carry portable signed certificates.
The claim records eligibility, sustainable total monthly contribution capacity,
issuance and expiry, policy/version identity, issuer provenance, and limited
audit metadata. Raw statements, identity documents, transaction histories, and
detailed assessment reasons are excluded.
[[11]](ROSCA_PROTOCOL_PLAN.md)

Assessments permit new joins for at most 90 days from issuance and require a
new authorized assessment to renew. Expiry blocks new enrollment without
changing existing commitments. An assessor's removal prevents further issuance
but preserves claims issued while authorized until expiry unless individually
revoked. The administrator, or the issuing assessor while still authorized,
may revoke an individual assessment. A replacement permanently supersedes the
previous current version; expiration or revocation never falls back to an
older claim.

Public eligibility and capacity claims still reveal financial information
linked to an account. Minimizing their fields reduces disclosure; it does not
make the arrangement confidential or anonymous.

### 3.5 Combined nominal-month capacity

Let *C* be the current assessed monthly contribution capacity. For each
remaining nominal month *m*, let *R(m)* be existing reservations and *A(m)*
the proposed enrollment's scheduled member cash. Admission requires:

```text
R(m) + A(m) ≤ C  for every affected month m          (3)
```

A join also fails if existing reservations already exceed *C* in any remaining
scheduled month, even outside the proposed circle's months. Arrears block new
joins as well. Admission also requires a current eligible, unrevoked assessment,
an available position, no second active position in the same circle, no guardian
enrollment pause, and no disqualifying unresolved managed debt. Reserve the
complete calendar on joining, including service fees
and discounts. Paying early does not release that month's reserved capacity
or move the obligation to the payment month. Elapsed nominal-month totals may
be pruned; unpaid obligations remain independently enforceable.
[[11]](ROSCA_PROTOCOL_PLAN.md)

For example, a 60-USDC monthly capacity cannot support overlapping schedules
of 40 and 30 USDC. Paying the 40 early does not make room for the 30 in the same
scheduled month. Assessors set capacity rather than separate payout caps by
duration; affordability is derived from the proposed position's actual schedule.
Existing obligations remain payable after reassessment. Position 1 additionally
requires two fully paid circles; position 2 has no completion-count restriction.
Late payment does not prevent eventual completion if all required obligations
are cleared, although subsequent assessment may reduce capacity.

## 4 THREE-CONTRACT ARCHITECTURE

### 4.1 Responsibilities and trust boundaries

The fresh-deployment architecture consists of three immutable contracts bound
to one another at construction. It separates financial responsibilities while
keeping original obligations and cash reconciliation under the core's policy.
[[15]](decisions/0037-loan-manager-contract.md)

| Contract | Responsibility | Authority boundary |
|---|---|---|
| `rosca` | Circles, roles, assessments, obligations, groups, default snapshots | Authorizes member and operational actions |
| `reserve` | All controlled USDC custody and cash-ledger commits | Accepts financial instructions only from its bound core |
| `loans` | Canonical loans, interest, debt indexes, repayment allocations | Only bound core may originate, process, or repay |

![Figure 1. Core-mediated policy, custody, and loan accounting.](whitepaper/architecture.svg)

*Figure 1: Members and authorized operational roles act through the core.
The reserve holds controlled USDC. The loan manager holds no tokens and makes
no callbacks into the core or reserve.*

For a managed repayment, the core authorizes the member and requests a
deterministic allocation from the loan manager. It applies that result to
original obligations, distinguishes actual advance recovery from cash needed
for unfunded original contributions, and instructs the reserve to receive USDC.
These operations share one atomic invocation: failure must roll back loan state,
receipts, original postings, and token movement together. Stellar's invocation
authorization supplies the platform mechanism; the protocol supplies the role,
binding, amount, and accounting checks.
[[8]](https://docs.rs/soroban-sdk/28.0.0/soroban_sdk/auth/index.html)
[[15]](decisions/0037-loan-manager-contract.md)

### 4.2 Asset binding and release identity

The initial asset is Circle-issued native USDC on Stellar through the Stellar
Asset Contract (SAC), which exposes a Stellar asset to smart-contract token
interfaces. The reviewed configuration binds network passphrase, issuer/asset,
derived SAC identity, and seven-decimal precision. The compiled release is
Testnet-only; Mainnet and other networks are rejected. Testnet assets and
contract identities must never be reused as Mainnet configuration.
[[7]](https://www.circle.com/multi-chain-usdc/stellar)
[[9]](https://developers.stellar.org/docs/tokens/stellar-asset-contract)
[[11]](ROSCA_PROTOCOL_PLAN.md)

Derive the future core identity from the public deployer and reviewed salt.
Deploy the reserve and loan manager bound to that identity before constructing
the core against both. Maintain all three WASM hashes, compact ABI/schema
sidecars, constructor parameters, and network/asset configuration as one release
inventory. Deployment uses fresh state; no storage migration or upgrade path is
provided. Source edits after a release do not silently change previously hashed
or deployed artifacts. [[15]](decisions/0037-loan-manager-contract.md)

The contracts directly use pinned `soroban-sdk` 28.0.0. OpenZeppelin Stellar
crate options are pinned at workspace level, but the production contract
manifests do not currently link those modules. This paper therefore makes no
claim that an OpenZeppelin vault, access-control module, or fee forwarder is
part of the deployed implementation.

### 4.3 Receipts, bounded work, and storage lifetime

Financial retries use persistent request/operation identities. An exact
authenticated retry returns its recorded result without another transfer;
conflicting reuse fails. Circle identities, original period attribution,
recipient identities, group assignments, and loan receipts preserve the meaning
of the operation beyond its first call.

Large lifecycle work is bounded and may require several transactions. A partial
discovery or processing pass cannot waive a final completeness or funding guard.
Oversized loan allocations fail before cash is received and can be split into
smaller exact operations without a rounding advantage.
[[15]](decisions/0037-loan-manager-contract.md)

Stellar contract data has a time to live. Persistent and instance entries can
be archived and require restoration; temporary entries can be permanently
deleted. The protocol must maintain or restore accounting and receipt state,
rather than interpret inaccessible history as permission to initialize a fresh
balance or repeat a payment. Live archival/restoration remains an evidence gap
for this release. [[16]](https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/state-archival)

## 5 CASH ACCOUNTING AND CONTINGENCY FUNDING

### 5.1 Cash is distinct from receivables

The accounting kernel records the following exact cash identity:

```text
Controlled cash = payout cash + pool cash
                + reward-reserved cash
                + refund-reserved cash               (4)
Actual reserve USDC balance ≥ controlled cash
```

Every bucket is nonnegative. Advance receivables and unpaid service-fee
receivables are noncash assets; penalties, daily charges, and loan balances are
tracked separately. Cumulative fee-collection and reward-funding counters are
historical totals, not additional cash. Unsolicited token transfers are not
automatically credited to the pool or recognized as revenue. A recorded cash
backing deficit blocks financial transitions rather than being hidden by a new
accounting credit. [[17]](../contracts/rosca/src/accounting.rs)

Ordinary member principal funds its original payout obligations. Collected
service fees flow to the pool once their cash is available for that purpose.
Before enrollment funds become nonrefundable, the entire refundable member
payment, including fees, remains encumbered. Activation releases only active
members' escrow; exited or cancelled enrollments retain protected refund cash.
Pending discounts are recorded without pretending the pool has funded them.
[[11]](ROSCA_PROTOCOL_PLAN.md)

### 5.2 Discounts, vacancies, and advances

These three pool uses have different economic meanings:

- A **discount subsidy** supplies promised payout funding the member never owes.
- A **pool-owned vacancy** supplies an empty position's base funding and returns
  that position's payout to the pool, without a borrower.
- A **contribution advance** supplies funding for an unpaid member obligation
  and records the actual recoverable amount once.

For a missed 34.20-USDC installment containing 30 principal and 4.20 fee, a
30-USDC pool transfer can fund its contribution component. The 4.20 remains
an unpaid fee receivable; pool coverage does not collect the fee. A later member
payment recovers the actual advance and settles the retained fee. It cannot
fund the same payout twice. A discounted installment's subsidy remains outside
the member's debt and refund credit.
[[11]](ROSCA_PROTOCOL_PLAN.md)

### 5.3 Aggregate deadline funding groups

Circles sharing a contribution deadline enter an aggregate funding process.
After the deadline, processing determines required payout cash, unpaid member
funding, discounts, vacancies, and assigned matured default refunds. It counts
each requirement once and deducts only cash genuinely available for that group.
Protected enrollment refunds, unrelated commitments, and receivables cannot
fill the gap. Processing emits the aggregate shortfall so offchain monitoring
can request a top-up. [[13]](decisions/0021-payment-allocation-charge-boundaries.md)

A group must finish discovery and become fully funded before outgoing
settlement. Every payout and queued default refund assigned to it ranks equally
under this guard. Equal ranking means an underfunded group cannot selectively
pay a preferred circle or claimant; it does not require all transfers to fit
inside one transaction. Bounded settlements must preserve the backing of
remaining group liabilities.

The 48 hours between deadline and payout is an operational funding window,
not guaranteed liquidity. If funding is insufficient at payout time, retain
liabilities, emit an overdue alert, and allow an authorized retry once funded.
Keep original nominal payout dates alongside actual settlement times.
Neither activation nor administrator intervention permits a reduced payout,
an underfunded settlement, or use of protected enrollment refund cash.

### 5.4 Standalone default-refund groups

When no subsequent ordinary payout group is available, a standalone group
captures all currently eligible, unassigned, matured default refunds in a
deterministic fixed snapshot. Membership freezes before settlement. Later
claims enter a later group; an older blocked group's assigned claims remain
with it. [[14]](decisions/0024-standalone-refund-only-funding-groups.md)

Compute and report the total requirement immediately, excluding protected cash
and existing commitments. Settlement waits for full group funding, with no new
circle, artificial payout date, or extra 48-hour waiting period. A claim retains
its fixed day-90 amount and settles once. This route does not turn already-backed
enrollment refunds into pool-dependent liabilities.

## 6 CONTRIBUTIONS, ARREARS, AND CURE

### 6.1 Payment allocation before conversion

Members may make partial or full payments. Deadlines are inclusive: `now ≤
deadline` is on time, with lateness strictly afterward. A late payment must
first account for scheduled misses already crossed; keeper delay cannot erase
charges. Within an enrollment, a future-period payment cannot bypass unresolved
earlier arrears. Arrears elsewhere block a new join but do not block an otherwise
permitted payment toward an existing commitment.
[[13]](decisions/0021-payment-allocation-charge-boundaries.md)

Before loan conversion, apply cash to oldest overdue installments first. Split
a partial installment proportionally between its contribution and embedded
service-fee components, preserving cumulative atomic totals. Half of a
34.20-USDC installment credits 15 principal and 2.10 fee. After overdue
installments, settle assessed penalties and accrued daily fees in economic
oldest-due order. Cleared contribution balances alone do not cure an episode
while required charges remain.

### 6.2 First and second missed deadlines

The first missed deadline starts an arrears episode anchored to that scheduled
deadline. The first and second missed deadlines each assess 3% of all then-unpaid
overdue scheduled installment balances, including embedded service fees and
excluding previous penalties, daily fees, and interest. Each episode permits
at most two such assessments. The second base can include both overdue
installments; it is not limited to the newly missed one.
[[13]](decisions/0021-payment-allocation-charge-boundaries.md)

Two consecutive missed installment deadlines with unpaid balances trigger
suspension, including when partial payments were made. After suspension the
pool is responsible for supporting remaining circle funding, subject to actual
cash and the full-group gate. Suspension and advances preserve existing
payment paths. They do not grant an outgoing-payment freeze or waive fees
before formal default.

### 6.3 Capped simple daily fee

At the second miss, freeze the installment-arrears base *A₂*. Let *t₂* be that
round's payout time. While the episode remains uncured, the daily charge is
based on completed 86,400-second periods from *t₂*, capped at thirty:

```text
d(t) = min(30, max(0, floor((t − t₂) / 86400)))
Daily charge through t = 0.01 × A₂ × d(t)            (5)
```

Atomic-unit cumulative rounding applies. No charge accrues for a merely
started day. Partial payment does not increase or reset the frozen base and
does not stop accrual; full cure stops it. The cap is 30% of the frozen arrears
base, separate from the two late penalties and any eventual loan interest.
For *A₂* = 68.40 USDC, each completed chargeable day adds 0.684 USDC, up to
20.52 USDC. [[11]](ROSCA_PROTOCOL_PLAN.md)

### 6.4 Cure and financial clocks

Full cure clears all overdue installments and required accrued charges for
that enrollment's episode. It resets that episode's clock and suspension;
it does not override an expired or revoked assessment, other arrears, independent
eligibility restrictions, or capacity limits. Charges are not spread across
future installments as a substitute for full cure.

Let *t₀* be the earliest uncured missed scheduled deadline. The formal-default
boundary is:

```text
tD = t₀ + 90 × 86400                                (6)
```

Partial payments and delayed processing do not move *tD*. Full cure exactly at
*tD* wins before conversion, so default materialization is permitted only when
`now > tD`. Its snapshot uses the scheduled boundary after honoring eligible
cure payments. The second monthly miss is normally about one month after the
first, rather than at day 60. For a November 28, 2026 first miss, December 28
is the second deadline, December 30 its payout, and February 26, 2027 day 90.
[[13]](decisions/0021-payment-allocation-charge-boundaries.md)

## 7 LOANS AND DETERMINISTIC REPAYMENT

### 7.1 Default principal and retained charges

An unresolved episode converts under the day-90 policy. Contribution principal,
retained service fees, penalties, daily fees, and incurred loan interest stay
separate. For a post-payout default, recognize the entire remaining scheduled
member contribution principal, net of promised discounts, at day 90. Deduct
contribution principal already paid; do not deduct collected fees from that
principal or add a second copy of prior advances.
[[13]](decisions/0021-payment-allocation-charge-boundaries.md)

For example, a 180-USDC fee-bearing position with 30 principal and 4.20 fee
already paid has 150 contribution principal remaining. Later pool coverage of
30 of that same principal leaves the recognized principal at 150 before
repayment, rather than increasing it to 180. For discounted positions, use
the member's remaining discounted contribution schedule. Pre-payout replacement
uses the separate refund/offset rules in Section 8 and does not create an
automatic whole-circle borrower loan for a pool-owned position.

### 7.2 Future unpaid service-fee waiver

Formal default forgoes unpaid service fees whose original due timestamps are
strictly after *tD*, for both pre-payout and post-payout cases. Fees already due
at or before that boundary remain owed, subject to any refund offset. Processing
delay does not change the cutoff, and exact-boundary full cure prevents that
episode's default waiver. [[18]](decisions/0022-foregone-service-fees-after-default.md)

A future unpaid installment comprising 30 contribution and 4.20 fee therefore
requires only 30 of payout funding after the waiver. The foregone 4.20 is
neither debt nor pool self-payment, fee income, interest principal, or a funding
shortfall. Waiving unpaid future fees does not refund previously collected fees,
alter discounts, release capacity reservations, or change other members'
economics. Waived fees are excluded from completion obligations without being
counted as member payments.

### 7.3 Started-period simple interest

Loans use fixed 30-day periods from *tD*. A started period incurs 4% simple
interest on its period-start contribution principal. The first base is the
day-90 principal snapshot; subsequent bases are remaining principal at their
scheduled starts. Prior interest and other charges never enter principal.
[[15]](decisions/0037-loan-manager-contract.md)

```text
Period k starts at tD + k × 30 × 86400
Interest for a started period k = 0.04 × Lk          (7)
Lk = contribution principal at that period's start
```

The first charge applies to an unresolved converted episode after the inclusive
cure boundary. Delaying processing does not shift period starts or avoid
already-started charges. Repaying principal during a period preserves that
period's incurred charge and reduces the next period's base. With 100 USDC
at a period start, the charge is 4; repaying 80 midway through retains that 4
and makes the following period's charge 0.80 if 20 remains then. This is
noncompounding started-period pricing, rather than daily pro-rata interest.

### 7.4 Repayment order and backing

After conversion, apply repayment first to remaining contribution principal,
crediting original contribution obligations oldest first. Then settle all
retained service fees, penalties, daily fees, and incurred interest in economic
oldest-due order across categories. This is not a fixed category ranking.
Stable ties use recorded category, episode, and ordinal ordering; administrators
cannot choose a preferred allocation. [[19]](decisions/0023-charge-loan-repayment-allocation.md)
[[15]](decisions/0037-loan-manager-contract.md)

For 150 principal, 6 incurred interest, and 14 other retained charges, a
50-USDC payment leaves 100 principal and 20 charges. It does not reduce the
already-incurred 6. A later 4% period starting with 100 principal adds 4.
Principal clearance alone cannot establish completion or restored eligibility
while required charges remain.

The core reconciles these allocations against original circle records. Recovery
of a real pool advance credits that advance once. Cash repaying an original
contribution not yet pool-funded remains committed to that original funding
need. Recognizing debt, repaying debt, and funding a payout are distinct events;
one payment cannot both free pool cash and independently fund the same obligation
a second time.

### 7.5 Fractional charge carry

The 3% penalties, 1% daily fees, and 4% interest retain fractional atomic-unit
remainders. Each cumulative charge category rounds down separately to whole
atomic units, with the remainder retained for later calculation. The amount
newly recognized is the change in that rounded cumulative entitlement.
Calling processing more frequently, or splitting payments without changing
their economic timing, must not alter charges solely through rounding.
Carry preserves charge identities and cannot combine unrelated members'
fractions or authorize compounding. Economic payment timing can still change
a later interest base as explicitly specified.
[[13]](decisions/0021-payment-allocation-charge-boundaries.md)

## 8 DEFAULT REFUNDS AND ENTITLEMENTS

### 8.1 Default before payout

For a member defaulting before receiving the position payout, the pool replaces
the member's remaining contribution obligation and receives that position's
payout. Fix the member's refund at day 90 using actual cash credited to scheduled
contribution principal and service fees, including paid embedded fees. Cash
already applied to penalties or daily charges does not become a new refundable
installment credit. Deduct only unpaid service fees already due and unpaid
penalties/daily fees once. Exclude discounts and pool advances from the cash
credit, and exclude future undued fees from deductions.
[[13]](decisions/0021-payment-allocation-charge-boundaries.md)

```text
C = actual installment cash credited by day 90
O = unpaid due service fees + penalties + daily fees
Refund = max(0, C − O)                              (8)
```

Each offset extinguishes the corresponding retained charge once. Charges
exceeding available credit remain debt under the loan policy, separately from
contribution principal. Fees already collected are included in *C* and are not
deducted again. The slot replacement is not an additional refund credit.
Pool replacement and extinguishment of original obligations do not earn the
replaced member a completed-circle credit.

For instance, the recorded six-month, 180-USDC February 2028 scenario has a
position-5 member pay 29.40 once, then miss the remaining installments.
Its 2.646 penalty offset and 17.64 capped daily-charge offset leave a
9.114-USDC refund. These figures follow that scenario's payment history and
dates; they are not a universal default quotation.
[[20]](evidence/0040-vacancy-default-lifecycle-audits.md)

A positive refund remains a liability if pool cash is insufficient. It joins
the appropriate fully funded group under Section 5, without recalculation for
settlement delay. Original scheduled dates, group assignment, fixed amount,
and eventual payment receipt remain auditable.

### 8.2 Default after payout

A member who has already received the payout has no pre-payout default refund
or payout to redirect. The pool supports remaining funding while the member's
whole remaining contribution principal and retained charges follow Section 7.
Later cash coverage adds neither duplicate principal nor another interest
clock for an already-recognized obligation.

In the recorded position-2 adverse scenario, the member paid 60 contribution
principal and 6 fees before default. Remaining principal was 120; retained
service fees were 9, with 3 future unpaid fees waived. Penalties of 2.97,
daily charges of 19.80, and first-period interest of 4.80 produced 36.57 of
charges. A 156.57-USDC repayment cleared principal and required charges, recovered
the recorded advances once, and allowed completion. Again, this is evidence
for one specified scenario. [[20]](evidence/0040-vacancy-default-lifecycle-audits.md)

### 8.3 Restoration and no duplicate benefits

Exact-day-90 full cure is supported. Policy permits considering restoration
only while the relevant payout entitlement remains unexecuted and without
duplicating a settled refund or pool recovery. A circle still running is not
proof that a particular position's payout remains unexecuted.

Formal-default entitlement restoration is not implemented in this release.
This paper does not promise that repaying a converted debt automatically
restores a replaced payout position. Any future implementation must reconcile
existing payout/refund receipts and preserve one settlement of each entitlement.
[[12]](status.md) [[20]](evidence/0040-vacancy-default-lifecycle-audits.md)

## 9 AUTHORITY AND OPERATIONS

### 9.1 Three distinct role accounts

Four logical roles use three distinct accounts, all distinct from the contract:
[[11]](ROSCA_PROTOCOL_PLAN.md)

| Account | Authority |
|---|---|
| Administrator/operator | Circle operations, authorized top-ups and lifecycle processing, role management |
| Assessor | Minimal authorized assessment issuance and permitted issuer revocation |
| Guardian | Pause and resume new enrollment |

Administrator handover transfers both combined roles only after incoming
acceptance. The current administrator may cancel or replace a pending proposal;
proposals have no automatic expiry. The administrator may immediately replace
the single assessor or guardian while preserving account separation. Guardian
rotation preserves the enrollment-pause state. Native account authorization is
used without a separate contract-level multisignature requirement.

The guardian's pause leaves existing payments, repayments, top-ups, and allowed
exits/refunds available. No role can directly withdraw reserve funds, change
existing circle pricing, select an arbitrary payout recipient, or upgrade the
contracts. Treasury withdrawals, additional outgoing-payment emergency powers,
and relayer/USDC transaction-fee collection are unavailable. Role compromise
still threatens the actions that role legitimately controls, including assessment
quality and timely lifecycle processing.

### 9.2 External processing and monitoring

Contracts require submitted transactions; they do not wake up at a deadline.
The operating design uses an external scheduled keeper with authorized
administrator/operator fallback. Automation and manual processing must enforce
identical timing, authorization, funding, recipient, and retry guards. Wider
caller permissions are not inferred from the existence of a keeper design.
No scheduler is installed in the current public rehearsal.
[[11]](ROSCA_PROTOCOL_PLAN.md) [[12]](status.md)

Monitoring should reconstruct circle dates, nominal-month reservations,
payment components, arrears episodes, group discovery/funding, protected cash,
advance recovery, default snapshots, loan interest, receipts, and role changes
from events plus authoritative state. Index all three contracts: loan-manager
events no longer originate at the core. Alerts identify aggregate shortfalls
and overdue processing; they do not supply funds. Record scheduled and actual
settlement times separately. The repository's [operations guide](OPERATIONS.md)
describes the current preparation and journal workflow.

XLM network costs are distinct from USDC circle obligations. Members still
need appropriate accounts, authorization, and asset/trustline readiness.
Transaction sponsorship and bounded USDC fee forwarding are potential future
integrations, not enabled features or implicit additions to position pricing.

## 10 SECURITY PROPERTIES AND LIMITS

### 10.1 Required invariants

The following properties define the intended financial boundary, rather than
constituting a formal proof of every execution:

1. **Cash conservation.** Controlled cash reconciles to nonnegative buckets
   backed by actual reserve USDC; noncash receivables never fund a transfer.
2. **Immutable obligations.** Assessment changes, role actions, processing
   delays, and defaults preserve other members' agreed amounts and dates.
3. **Unique entitlements.** Each position, refund, payment identity, and group
   assignment settles according to its recorded identity without duplication.
4. **Complete-group backing.** All assigned payouts and default refunds wait
   for full group funding, excluding protected cash and other commitments.
5. **Single principal recognition.** Coverage, conversion, and repayment refer
   to original obligations once; discounts never become borrower debt.
6. **Bounded noncompounding charges.** Penalty count, daily-fee base/cap, loan
   period starts, and fractional carry remain deterministic under retries.
7. **Unshifted boundaries.** Inclusive payment/cure rights and scheduled
   financial clocks survive delayed transaction submission.
8. **Persistent history.** Payment receipts and archived financial state cannot
   be discarded to recreate balances, reset versions, or repeat settlements.
[[11]](ROSCA_PROTOCOL_PLAN.md)

### 10.2 Residual risks

**Liquidity and credit risk.** A permissible zero-buffer activation can be
followed by insufficient pool cash. Correlated defaults or unavailable top-ups
can delay an entire group. Service-fee schedules do not prove pool solvency,
and loan receivables do not guarantee recovery.

**Assessment and authority risk.** An assessor can submit poor or dishonest
capacity claims. Administrator control includes role replacement and
operational discretion within permitted functions. These trust assumptions
remain despite immutable financial formulas and auditable transactions.

**Asset and access risk.** USDC use depends on its issuer, token behavior,
account authorization, and access to on/off ramps. Smart-contract accounting
does not independently guarantee the asset's value or local availability.
[[7]](https://www.circle.com/multi-chain-usdc/stellar)
[[9]](https://developers.stellar.org/docs/tokens/stellar-asset-contract)

**Execution and storage risk.** Keeper outages, fee/resource constraints,
recipient token restrictions, and archived state can delay settlement.
Immutability limits operational repair options; a new implementation would
need an explicit migration and obligation-reconciliation design. Local timestamp
jumps cannot demonstrate months of real network operation.

**Privacy and product understanding.** Public payments and minimal assessments
can expose participation and capacity. Dollar denomination also changes the
experience of members earning or spending local currency. The published pricing
and default charges need clear disclosure; this paper does not establish
affordability, regulatory classification, or consumer outcomes in any jurisdiction.

No token-governance system, market-yield strategy, external collateral auction,
or automatic bank/mobile-money collection is part of the present protocol.

## 11 IMPLEMENTATION AND EVIDENCE

### 11.1 Source and local execution

As of November 10, 2026, phases 07–15 implement and locally exercise the
financial lifecycle and the three-contract architecture. The latest recorded
standard-release WASM matrix covers 21 isolated scenarios: eighteen ordinary
cases spanning the nine launch amount/duration combinations and both cohorts,
plus three vacancy/default cases for a six-month, 180-USDC February 2028 cohort.
The matrix reports 1,773 installment payments, 186 settlements, 186 payout
retries, and 5,167 activities. Settlements comprise 184 external member payouts
and two internal pool recoveries. [[20]](evidence/0040-vacancy-default-lifecycle-audits.md)

These executions use mock USDC, mocked authorization, timestamp jumps, and a
fixed ledger sequence in fresh SDK states. They provide recorded reconciliation
and retry evidence for those cases. They do not establish real-signature
authorization, live archival recovery, exhaustive default combinations,
independent security-audit approval, or production solvency. The repository
also records 47 passing native regression cases. A later unused-helper cleanup
ran its own recorded regressions without rebuilding release WASMs, so artifact
evidence remains tied to the earlier pinned bytes.
[[20]](evidence/0040-vacancy-default-lifecycle-audits.md)
[[22]](evidence/0041-unused-code-cleanup.md)

### 11.2 Isolated public-Testnet rehearsal

An explicitly approved, default-off `testnet-rehearsal` build permits exactly an
18-USDC payout for a six-month circle. This is an isolated faucet-budget
exception, not a change to the standard 180–24,000 grid. Five fresh members
occupy positions 2–6; position 1 remains vacant for assignment to the pool at
activation. Their lifetime scheduled cash
is 19.80, 19.26, 18.00, 17.64, and 17.28 USDC respectively. Normal rates,
atomic precision, financial guards, and real calendar dates remain in effect.
Its release inventory and deployed contract identities are separate from the standard
release. [[21]](evidence/0038-isolated-testnet-rehearsal.md)

The November 8 immediate run records 59 confirmed signed transactions, including
six deployment transactions. Five members prepaid thirty installments; payment
retries and a disposable 0.1-USDC enrollment exit/refund/retry case completed.
November 10 read-only reconciliation records 111.98 USDC in reserve custody:
20 pool cash and 91.98 protected refundable enrollment cash. Member wallets hold
the remaining 8.02 of 120 faucet USDC; core, loans, and operator hold zero.
[[21]](evidence/0038-isolated-testnet-rehearsal.md)

Activation is scheduled for November 15, the first contribution deadline for
November 28, and first payout for November 30, 2026, all at 00:00 UTC. Those
future actions are not claimed as completed in this paper. No scheduler is
installed, and public dates cannot be accelerated to reproduce the local matrix.

### 11.3 Remaining release work

Phase 16 remains incomplete. Material gaps include future public lifecycle
execution, live archival/restoration, formal-default entitlement restoration,
and broader lifetime-resource evidence. The plan also calls for independent
security review, operational readiness, and jurisdiction-specific review before
any staged Mainnet release. Mainnet writes, direct reserve withdrawals,
upgrades, additional outgoing-payment pause powers, and transaction-fee
sponsorship remain disabled or unavailable. [[11]](ROSCA_PROTOCOL_PLAN.md)
[[12]](status.md)

This documentation task does not rerun contract tests, rebuild release
artifacts, simulate transactions, or broadcast any transaction. All numerical
execution claims above refer to the linked, previously recorded evidence.

## 12 CONCLUSION

Onchain RoSCA/VSLAs expresses fixed rotating savings commitments as immutable
schedules, capacity reservations, cash-backed group settlements, and traceable
default obligations. Its core, reserve, and loan manager separate policy,
custody, and debt calculations while preserving reconciliation against original
circle obligations. Deterministic allocation and persistent receipts make the
handling of payments, advances, refunds, and charges inspectable. Successful
operation still depends on credible assessments, available USDC, maintained
state, and timely authorized processing. The current Testnet and local evidence
support continued evaluation within their stated limits.

## REFERENCES

External sources were consulted on November 10, 2026. Academic background
informs terminology and mechanism context; it is not validation of this
implementation. Publication metadata and abstracts were used where publisher
full text was unavailable. Repository references are relative to this document.

[1] Timothy Besley, Stephen Coate, and Glenn Loury. 1993.
[The Economics of Rotating Savings and Credit Associations](https://www.jstor.org/stable/2117579).
*American Economic Review* 83(4), 792–810.

[2] Rediet Abebe, Adam Eck, Christian Ikeokwu, and Samuel Taggart. 2022.
[An Algorithmic Introduction to Savings Circles](https://arxiv.org/abs/2203.12486).
*Proceedings of the AAAI Conference on Artificial Intelligence* 36(5), 4744–4751.
DOI: 10.1609/aaai.v36i5.20400.

[3] CARE. 2026.
[Village Savings and Loan Associations Training Manual](https://www.care.org/resources/vsla-training-manual/).
Revised December 2025; published January 16, 2026.
[Manual PDF](https://www.care.org/wp-content/uploads/2026/01/CARE-VSLA-Manual.pdf),
especially printed pages 42–43 and 93.

[4] CARE.
[FAQs on Village Savings and Loan Associations (VSLAs)](https://www.care.org/our-work/economic-growth/savings-groups/vsla-101/).
Savings, lending, governance, share-out, and social-fund background.

[5] VSL Associates.
[The VSLA methodology](https://www.vsla.net/the-vsla-methodology/).
Accumulating savings, member lending, and end-cycle distribution.

[6] F. J. A. Bouman. 1995.
[Rotating and accumulating savings and credit associations: A development perspective](https://www.sciencedirect.com/science/article/abs/pii/0305750X9400141K).
*World Development* 23(3), 371–384. DOI: 10.1016/0305-750X(94)00141-K.

[7] Circle.
[USDC on Stellar](https://www.circle.com/multi-chain-usdc/stellar).
Official native-asset and separate Testnet/Mainnet references.

[8] Stellar Development Foundation.
[Soroban SDK 28.0.0: authorization](https://docs.rs/soroban-sdk/28.0.0/soroban_sdk/auth/index.html).
Pinned API reference. Current SDK documentation was also researched through
Context7's `/stellar/rs-soroban-sdk` source; the repository's reviewed dependency
pin remains authoritative for this implementation.

[9] Stellar Development Foundation.
[Stellar Asset Contract](https://developers.stellar.org/docs/tokens/stellar-asset-contract).
Asset bridging, token interface, and authorization semantics.

[10] Hayden Adams et al. 2024.
[Uniswap v4 Core](https://app.uniswap.org/whitepaper-v4.pdf).
Presentation reference for academic structure only.

[11] RoSCA Protocol Project.
[Product and Implementation Plan](ROSCA_PROTOCOL_PLAN.md).
Governing product specification, especially Sections 2–6 and the confirmed
deployment architecture in Section 8.

[12] RoSCA Protocol Project.
[Implementation status](status.md) and [operations guide](OPERATIONS.md).
Use the current-position summary; historical phase entries retain their dates.

[13] RoSCA Protocol Project. 2026.
[Decision 0021: Payment allocation and charge boundaries](decisions/0021-payment-allocation-charge-boundaries.md).
Read with [decision 0020](decisions/0020-deadline-funding-default-policy.md).

[14] RoSCA Protocol Project. 2026.
[Decision 0024: Standalone refund-only funding groups](decisions/0024-standalone-refund-only-funding-groups.md).

[15] RoSCA Protocol Project. 2026.
[Decision 0037: Immutable core-bound loan management](decisions/0037-loan-manager-contract.md).
Read with [decision 0035](decisions/0035-phase-15-compact-release.md) and the
[three-contract release evidence](evidence/0036-three-contract-release-preparation.md).

[16] Stellar Development Foundation.
[State archival](https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/state-archival).
Storage lifetime and restoration mechanisms.

[17] RoSCA Protocol Project.
[Accounting kernel](../contracts/rosca/src/accounting.rs),
[reserve contract](../contracts/reserve/src/lib.rs), and
[loan manager](../contracts/loans/src/lib.rs).
Source-level responsibility and cash-bucket definitions.

[18] RoSCA Protocol Project. 2026.
[Decision 0022: Foregone service fees after default](decisions/0022-foregone-service-fees-after-default.md).

[19] RoSCA Protocol Project. 2026.
[Decision 0023: Charge and loan repayment allocation](decisions/0023-charge-loan-repayment-allocation.md).

[20] RoSCA Protocol Project. 2026.
[Evidence 0040: Vacancy and default lifecycle scenarios](evidence/0040-vacancy-default-lifecycle-audits.md).
Read with [evidence 0039](evidence/0039-local-lifecycle-audit.md) and its stated
mock-token, authorization, clock, and archival limitations.

[21] RoSCA Protocol Project. 2026.
[Evidence 0038: Isolated Testnet rehearsal](evidence/0038-isolated-testnet-rehearsal.md).
Read with [decision 0040](decisions/0040-isolated-testnet-rehearsal.md).

[22] RoSCA Protocol Project. 2026.
[Evidence 0041: Unused-code cleanup](evidence/0041-unused-code-cleanup.md).
Distinguishes subsequent source cleanup from previously hashed release artifacts.

## APPENDIX A: TERMINOLOGY

| Term | Meaning in this paper |
|---|---|
| Circle | One immutable rotating contribution and payout schedule |
| Position / slot | Member-selected place in the payout order |
| Contribution principal | Scheduled member contribution, net of promised discount, excluding service fees |
| Nominal month | Calendar month assigned to an original round, independent of actual payout or payment time |
| Pool / contingency pool | Controlled cash used for subsidies, vacancies, and advances under fixed rules |
| Advance | Actual pool funding for an unpaid member contribution, recoverable once |
| Enrollment refund | Protected actual member cash returned after an allowed exit or cancellation |
| Default refund | Day-90 pre-payout net cash claim, subject to its funding group's backing |
| Arrears episode | Uncured sequence anchored to an earliest missed scheduled deadline |
| Managed loan | Converted obligation calculated by `loans` and paid through core/reserve |
| Keeper | External transaction-submission process; not an autonomous onchain clock |
| Atomic unit | One ten-millionth of one USDC |

## APPENDIX B: READING AND REPRODUCTION

The editable source is this Markdown file. The adjacent HTML and PDF are derived
reading editions with a two-column print layout. The
[rendering notes](whitepaper/README.md) describe generation and source-link
behavior. For implementation work, consult the protocol plan, individual
decisions, current status, operations guide, and exact release inventory rather
than treating this dated paper as an ABI or deployment manifest.
