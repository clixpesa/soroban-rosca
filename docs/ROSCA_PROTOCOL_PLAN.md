# RoSCA on Stellar: Product and Implementation Plan

**Status:** consolidated working specification for review and implementation planning  
**Development environment:** VS Code, Rust, Soroban, Stellar CLI  
**Initial asset:** Circle-issued native USDC on Stellar  
**Networks:** Stellar Testnet first; Mainnet only after review and staged rollout

## 1. Purpose and product model

Build a Soroban protocol for rotating savings and credit circles (ROSCA). Each circle has a fixed payout amount, duration, participant count, start cohort, payout schedule, and slot-based contribution schedule. Members contribute USDC on schedule; one member receives the circle payout in each round. Early payout slots pay higher fees, while later slots receive discounts funded from the contingency pool.

The contract coordinates funds and records verifiable participation. Bank and mobile-money statement review stays offchain. An authorized assessor issues a signed credit attestation that lets the contract enforce a member's current eligibility and payout limits without publishing their statements or detailed score.

## 2. Product rules

### 2.1 Circle sizes and payout amounts

| Duration | Participants | Payout rounds |
|---:|---:|---:|
| 6 months | 6 | 6 |
| 10 months | 10 | 10 |
| 12 months | 12 | 12 |

The payout amount must be divisible by 6, 10, and 12. Their least common multiple is 60, so valid amounts are multiples of **$60** from **$180 through $24,000**, inclusive: **398 payout amount choices**. The first three are $180, $240, and $300.

The base contribution for a member is payout amount divided by duration. Their actual scheduled contribution is adjusted by the slot's total fee/reward percentage, spread evenly over the circle's contribution periods. Positive percentages are fees; negative percentages are discounts/rewards.

### 2.2 Slot fee and reward schedules

Percentages apply to the payout amount over the full circle. The corresponding amount is allocated evenly over that member's contribution periods.

| Slot | 6 months | 10 months | 12 months |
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

As a schedule-level check, these produce net fee income after rewards of 25% of payout across all six members in a 6-month circle, 33% across all ten in a 10-month circle, and 33% across all twelve in a 12-month circle. They are not a promise of protocol profit: pool advances, defaults, and operating costs affect the actual balance.

### 2.3 Initial circles and successors

At launch, create nine opening circles: three payout amounts ($180, $240, and $300) for each of the three durations. Each circle is a distinct instance with its own exact start date and enrollment state.

When a circle fills, the operator may create a successor for the same amount and duration in the next available start cohort. Demand may justify multiple circles with the same amount, duration, and start cohort. The operator may also create a specific circle. Circle terms become immutable once a member joins; administrative changes should be limited to narrowly defined, auditable operations.

The earlier proposed two-month staggering is superseded by the clarified start cohorts below: circles may start on the 1st or 15th. Successors use the next available cohort rather than a fixed two-month interval.

### 2.4 Start cohorts, join cutoffs, and payouts

A circle opens **one calendar month before its cohort date, on the same day of the month**: the November 1 cohort opens October 1, and the November 15 cohort opens October 15. The user explicitly corrected the 15th-cohort opening on 2026-10-31. The 1st and 15th refer to **circle start cohorts**; recurring payouts are on the 30th or 15th, respectively. The nominal payout month stays attached to the round even when February's actual payout moves into March. See [decision 0005](decisions/0005-phase-03-calendar.md).

| Start cohort | Join cutoff | First payout | First contribution deadline |
|---|---|---|---|
| Starts on the 1st | 15th of the start month | 30th of the start month; March 1 for nominal February | Exactly 48 hours before payout (e.g. Nov 28 for Nov 30) |
| Starts on the 15th | 1st of the following month | 15th of the following month | Exactly 48 hours before payout (e.g. Dec 13 for Dec 15) |

All named dates occur at **00:00 UTC** (03:00 Africa/Nairobi). The enrollment time window is `opens_at <= now < join_cutoff`: joining stops at the start of the named cutoff date. A payout is eligible from its stored payout timestamp, subject to funding and all other lifecycle checks. Payment acceptance and processing order exactly at a contribution deadline remain a separate unresolved lifecycle rule.

Thereafter, the 1st cohort pays on the **30th even in 31-day months**, and the 15th cohort pays on the 15th each month. When a nominal February round would use the 30th, schedule its actual payout on **March 1** and subtract exactly **172,800 seconds** for its contribution deadline: **February 27 in ordinary years and February 28 in leap years**. This corrects the earlier fixed February 27 example. Continue later rounds by nominal month: February's March 1 payout is followed by March's March 30 payout. Store every actual deadline and payout as an explicit Unix-second timestamp; the chain does not run scheduled jobs itself.

| Example cohort | Scheduled opening | Join cutoff | First contribution deadline | First payout |
|---|---|---|---|---|
| November 1, 2026 | October 1, 2026 | November 15, 2026 | November 28, 2026 | November 30, 2026 |
| November 15, 2026 | October 15, 2026 | December 1, 2026 | December 13, 2026 | December 15, 2026 |
| February 1, 2028 | January 1, 2028 | February 15, 2028 | February 28, 2028 | March 1, 2028 |

From scheduled opening to cutoff, the 1st cohort has 42–45 days for enrollment and the 15th cohort has 45–48 days. For the November examples above those windows are 45 and 47 days. Both cohorts follow the same calendar-month opening rule; month lengths and cutoff dates mean the day counts differ. The cutoff is 14–15 days before first payout. An operator-created circle recorded after its scheduled opening has only the remaining time before cutoff; the record must retain its actual creation time separately. Phase 03 allows creation before cutoff and fixes terms at creation, with no edit or cancellation entry point; see [decision 0006](decisions/0006-phase-03-circle-records.md).

### 2.5 Enrollment and first-time members

- A member selects an open slot in an existing circle and must satisfy the current credit attestation and circle-specific contribution capacity.
- Slot 1 is unavailable to a first-time member until the member has completed at least two circles.
- Slot 2 has no completed-circle restriction; all other eligibility and capacity checks still apply. This rule was confirmed on 2026-10-31; see [decision 0002](decisions/0002-slot-1-experience.md).
- A circle counts as completed for this purpose when the member has fully paid their obligations. Timely payment is not required for completion, but late payment can reduce the member's future payout limit.
- The contract must enforce unique membership, slot availability, cutoff, eligibility, payout limit, and any suspension before accepting enrollment.
- The join cutoff and first contribution schedule above are confirmed.

### 2.6 USDC precision and payment of network fees

Use Circle's native USDC asset on Stellar only for the first release. Token address/issuer configuration must be network-specific and verified at deployment. Future local stablecoins should be added through explicit supported-asset configuration, not by accepting arbitrary tokens.

Use integer arithmetic in USDC's smallest units (Stellar USDC has 7 decimal places). No cent-level rounding is applied. For a nonnegative total allocated across periods, use the integer quotient in every period and add one atomic unit to each of the earliest periods until the remainder is exhausted. Allocate base contribution, fee, and reward independently, then calculate each member installment as base plus fee minus reward. This allocation rule was confirmed on 2026-10-31. It preserves each component total exactly; the current payout grid and fixed rates already divide evenly across the supported durations. Apply the same allocation rule to an already-determined charge total distributed across remaining installments. Interest accrual and its day-count/rounding convention remain separate unresolved parameters. Avoid floating-point arithmetic.

Users pay RoSCA service fees and obligations in USDC. Network transaction fees are a separate concern: integrate a relayer/fee-forwarder flow that can sponsor XLM network costs and collect an authorized, bounded USDC transaction fee if enabled. Clearly disclose that charge. Sponsored network fees do not remove the need for an account/wallet, valid authorization, or any required USDC trustline/token authorization.

## 3. Credit attestation and member risk

### 3.1 Offchain assessment, onchain claim

The assessor reviews bank and/or mobile-money statements offchain, estimates the contribution amount the person can sustain consistently, and signs a compact attestation. Do not store statements, transaction history, identity documents, or detailed reasons onchain.

An attestation should contain:

- member Stellar account (or an appropriately privacy-preserving account reference);
- eligibility status: eligible, ineligible, or suspended;
- maximum sustainable contribution per payment period;
- maximum payout by duration, or enough limits for the contract to derive the maximum from contribution capacity and the chosen slot's scheduled fee/discount;
- evidence categories reviewed (bank statement, mobile-money statement, or both), not the underlying records;
- assessment-policy version and optional opaque audit reference;
- issued-at and expiry timestamps;
- issuer identity/role and verifiable signature;
- version/nonce and revocation or replacement mechanism.

The contract validates the signer against an assessor role, expiry, nonce/version, and status before a join or payout-limit-sensitive action. Keep previous attestations or their hashes/event references for auditability. A new attestation applies to future joins; it must not silently rewrite existing circle terms.

### 3.2 Participation history and limit review

Record objective participation events onchain: contributions, payment timestamps, missed deadlines, penalties, pool advances, cure/repayment, completion, payout, suspension, and outstanding debt. After each completed circle, an authorized risk service/assessor reviews both the original offchain evidence (as permitted) and onchain history, then issues a revised signed attestation that may raise or lower the limit.

Keep suspension distinct from a reduced limit. A late payment can lower future capacity without automatically banning the member. An unresolved default can set the member to suspended until the outstanding conditions are met. Provide a reason code category or audit reference without publishing sensitive details.

## 4. Funds, contingency pool, and accounting

Use explicit accounting buckets/ledgers for:

1. member contributions held for circle payouts;
2. service fees credited to the contingency pool;
3. discount/reward subsidies from the contingency pool toward payout funding (reducing member pay-in, with no separate reward payment);
4. pool advances made for missed member contributions;
5. penalties and daily fees owed;
6. member refunds/credits;
7. post-default loan principal and interest;
8. any protocol amount eligible for withdrawal under a separately defined policy.

Do not treat the contract's token balance as a single unallocated pot. Maintain liabilities and reserve availability per token and reconcile every transfer against ledger changes. Collected circle fees flow to the contingency pool first. The pool can start with zero reserve; fees accumulate there and an operator may top it up. Define a governance-controlled withdrawal policy that cannot withdraw funds backing member payouts, rewards, refunds, or outstanding advances.

## 5. Contribution, payout, and late/default lifecycle

### 5.1 Regular payment and payout

- Each member owes their slot-adjusted installment by two days before the relevant payout.
- A payment is recorded against the correct circle, member, and installment, with idempotent handling to prevent double credit.
- On payout date, pay the designated slot holder the circle payout, subject to the circle's required balance and default/replacement rules.
- If payment collection or reserve coverage is insufficient, do not make an underfunded payout. Emit an actionable shortfall event/report for the keeper/operator and allow topping up before payout.

Soroban contracts do not wake themselves at a deadline. A member, keeper, or operator transaction must call the due-processing entry point. At each deadline, calculate missing contributions across all circles sharing that deadline, calculate the aggregate USDC reserve shortfall, and emit an event including the date, affected circle references, and total top-up needed. The event is a request/alert, not an automatic offchain transfer.

### 5.2 First miss and cure window

- When an installment is missed, the contingency pool may advance that installment so the circle can stay current. The member still owes the full slot-adjusted installment, including its service fee (confirmed on 2026-10-31). Separate the payout-funding advance receivable from the unpaid service-fee receivable; recognize collected fee cash only on actual receipt. For a $180 six-month slot-1 installment, $30 moves from pool cash to payout funds and $4.20 remains an unpaid fee; the member owes $34.20 before late charges. For a discounted slot, the pool also funds the scheduled reward subsidy; that subsidy is not extra member debt. Pool coverage neither collects a fee nor funds the payout twice.
- A 3% late penalty is applied to **total arrears** at the relevant missed-payment deadline, not only to the newly late installment. Specify in code that the 3% base is unpaid installment principal and does not compound prior fees or penalties unless the policy is changed later.
- At the next contribution deadline, the member is expected to clear two successive installments (the missed installment plus the current one), together with applicable charges.
- If the member cures before suspension/default conversion, distribute the applicable penalties and daily fee across the member's remaining installments. Calculate the adjusted installments in atomic units and reconcile the exact total; do not create an interest-bearing loan for a cured case.

### 5.3 Second miss, suspension, daily fee, and ongoing advances

If the member has not cleared the two installments by the next deadline, they may be suspended. The contingency pool covers the member's future contributions through the circle end so the other members' schedule is not disrupted.

- The 1% daily fee is simple and applies to the total arrears frozen at the **second missed deadline**. Example: if the arrears at that point are $68.40, the fee accrues on $68.40, not on the growing pool-advance total.
- The daily fee starts **after the missed payout date**, stops when the member pays, and is capped at 30 days. Later installments advanced by the pool are added to the amount owed/principal; they do not increase the frozen daily-fee base.
- Emit events for suspension, frozen arrears base, daily-fee start/end/accrual, each pool advance, and amount due.

### 5.4 90-day conversion to loan

At 90 days after the relevant default timeline begins, any unresolved amount converts to an outstanding loan with 4% **simple monthly** interest. The principal is the covered/missed installments plus applicable late penalties and daily fees, plus recurring contributions advanced by the pool, as defined above. Interest is non-compounding. Store the conversion timestamp and use a deterministic day-count/month-accrual convention for partial months; this convention must be explicit in the code and user terms.

The exact 90-day anchor and the partial-month convention should be fixed in the implementation specification before coding. The examples discussed assume month 1 is the first late month, month 2 is the second missed deadline/suspension, and conversion occurs at day 90. Avoid charging daily fees beyond their 30-day cap or double-counting pool advances in the loan principal.

### 5.5 Default before or after payout

**Member defaults before receiving their payout:**

- The pool replaces the member's contribution obligation through circle end so other members are paid as scheduled.
- Redirect the defaulting member's future slot payout to the contingency pool, which now carries the slot's funding risk.
- Determine the member's account credit from actual member-paid USDC contributions, less only applicable fees, penalties, and daily fees. Exclude pool-funded discounts/rewards and advances from member credit; a discount only reduces the installment the member pays. Refund any positive balance to the member from the pool; do not take the entire credit merely because the pool assumes the slot. This actual-payment-only rule was confirmed on 2026-10-31 and supersedes the earlier inclusion of earned pool-funded discounts (see [decision 0004](decisions/0004-actual-payment-refund-credit.md)).
- Track the replaced slot, pool-funded installments, and redirected payout separately to avoid counting the payout as both a member asset and a pool recovery.

**Member defaults after receiving their payout:**

- The pool covers remaining installments so the circle is not affected.
- There is no payout to redirect and no pre-payout credit refund; covered installments and applicable charges remain the member's debt.
- Apply the daily fee and 90-day loan conversion rules above. If the debt remains unpaid after conversion, track repayments against principal and simple interest transparently.

### 5.6 Discounts, rewards, and arrears examples

For negative slot percentages, the contingency pool covers the difference between the base contribution and the discounted pay-in. Record the pool-funded discount for each period separately from the actual USDC paid by the member. The member pays only the discounted installment and receives no separate reward payment. For a pre-payout default refund, credit only actual member-paid USDC contributions before subtracting applicable charges; do not include the pool-funded subsidy. For example, after one fully paid $28.80 installment in slot 6 of a $180 six-month circle, the refund credit starts at $28.80 before applicable charges, not $30. Pool coverage of an unpaid installment creates no member-paid refund credit.

Example for a $180 six-month circle: base installment is $30. Slot 5 has a 2% total discount ($3.60 over six periods), so its installment is $29.40 and the pool funds $0.60 per period. Slot 6's 4% discount gives a $28.80 installment, with $1.20 per period from the pool. Any indivisible atomic-unit remainder follows the deterministic schedule rule in section 2.6.

## 6. Contract architecture

Keep the first release small and auditable. A possible split is:

- **Circle manager:** creation, immutable circle parameters, slots, enrollment, start dates, and round state.
- **USDC/payment accounting:** token transfers, installment records, fee/reward allocation, and member credits.
- **Contingency and default ledger:** pool balance/liabilities, advances, penalties, suspensions, refunds, and loans.
- **Credit attestation verifier:** authorized assessor keys, signed attestation validation, nonce/version, expiry, and revocation.
- **Administration:** role assignment, pause controls, configuration updates, and narrowly scoped emergency recovery.
- **Optional fee-forwarder integration:** transaction gas sponsorship and bounded USDC network-fee collection, separated from circle economics.

These can begin as one contract if that materially reduces cross-contract risk and complexity; preserve module boundaries in code and storage. Do not split into multiple deployed contracts without a clear trust/accounting benefit.

Use role-based permissions for operator, assessor, guardian/pauser, treasury, and upgrade authority. Apply OpenZeppelin Stellar utilities where appropriate, such as access control, pausing, and fee abstraction. Pin exact crate versions and review the library's maturity/security status at implementation time. Prefer immutable deployment for core financial rules; if upgrades are required, use a documented migration process, timelock/multisig governance, user-visible upgrade events, and tests against old storage versions.

## 7. Contract operations and events

Expose clear entry points for:

- initialize asset, roles, policy configuration, and initial circles;
- create a circle and successor;
- submit/replace/revoke a credit attestation;
- join a circle/claim a slot;
- contribute and record payment;
- process a deadline and request aggregate reserve top-up;
- top up contingency reserve;
- execute payout;
- cure arrears, distribute cure costs, suspend/restore member;
- cover installments, redirect a defaulted payout, calculate/refund pre-payout credit;
- convert debt to a loan, accrue simple interest, and accept repayment;
- pause/resume sensitive entry points and update authorized roles/configuration.

Emit indexed events for circle creation/fill, membership, attestation changes (without sensitive contents), payments, missed deadlines, penalty assessments, reserve shortfalls, top-ups, pool advances, payouts, suspensions, cures, refunds, default conversions, loan repayments, role changes, and upgrades. Events should make it possible for an indexer and operator dashboard to reconstruct operational status.

## 8. VS Code development workflow

1. Install Rust toolchain, Stellar CLI, and the Soroban WASM target using the current official Stellar instructions. Install VS Code Rust Analyzer and TOML support.
2. Scaffold a Rust Soroban project with the Stellar CLI; organize contract, integration tests, scripts, deployment configuration, and operator documentation in version control.
3. Pin Rust, Stellar SDK/CLI, OpenZeppelin Stellar Contracts, and relayer versions. Keep Testnet and Mainnet configuration separate and keep secret keys out of source control.
4. Develop core accounting and state transitions first. Build local/native contract tests and WASM artifacts. Use local network/sandbox testing before Testnet.
5. Add event indexing, keeper/deadline processing, and a minimal operator workflow for reserve alerts and top-ups.
6. Deploy to Testnet with Circle's official Testnet USDC configuration, verify the derived token/SAC contract, test wallet authorization/trustline flows, and run the complete circle lifecycle with test assets.
7. Run the same release candidate with Mainnet parameters and a read-only deployment rehearsal. Independently verify WASM hash, constructor/init args, asset contract, and role addresses before Mainnet deployment.

## 9. Testnet and Mainnet release plan

### Testnet

- Use Stellar Testnet and the official Circle USDC Testnet asset; derive/verify the Soroban token contract address for the network rather than copying a contract ID between networks.
- Create separate Testnet deployer, operator, assessor, treasury, and relayer identities. Use test credentials only.
- Seed all nine launch circles and exercise each duration, slot schedule, cutoff, payout date, February rollover, refund, reward, cure, suspension, pool advance, and loan path.
- Confirm unauthorized callers cannot create circles, change roles, submit attestations, withdraw protected funds, or alter locked terms.
- Verify transaction sponsorship and USDC fee-forwarding limits independently from RoSCA fees.
- Run a full simulated circle for every duration, plus edge cases for partial USDC atomic units and insufficient contingency balance. Test that underfunded payout is rejected and the aggregate top-up alert includes all due circles.

### Mainnet readiness and deployment

- Use only Circle's official Stellar Mainnet USDC asset configuration, checked immediately before deployment. Treat the issuer/asset and derived contract address as deployment configuration that must be reviewed, not hard-coded assumptions copied from Testnet.
- Select a production RPC provider or operate suitable infrastructure; do not depend on public Testnet settings or unverified public endpoints.
- Obtain independent security review of contracts, accounting invariants, signatures, role controls, failure/recovery paths, and relayer integration. Complete legal/compliance review for the operating jurisdictions and the savings/credit product.
- Set production multisig/role separation, key custody, monitoring, incident response, pause/unpause process, reserve reporting, and user support procedures.
- Deploy a limited pilot with explicit circle caps and sufficient operational reserve/top-up capacity. Verify contract IDs and configuration on a block explorer and through an independent script. Only then expand circle creation and limits.
- Publish source, build instructions, deployed WASM hash, asset configuration, admin roles, and user-facing terms. Keep a tested incident and migration plan.

## 10. Security and accounting invariants

The implementation must preserve these invariants:

1. A circle cannot pay out more than its funded balance plus an explicitly authorized contingency advance.
2. Each slot has exactly one member or a clearly recorded pool replacement; each payout is executed at most once.
3. Member payments, discounts, fees, penalties, pool advances, refunds, and loan balances reconcile in atomic USDC units.
4. A member cannot join beyond the current signed payout/contribution limit, occupy multiple slots in one circle, or join after cutoff.
5. A member cannot claim slot 1 until two circles have been fully paid. Slot 2 has no completed-circle restriction; all other enrollment checks still apply.
6. A revised credit attestation cannot rewrite an existing circle's terms.
7. The daily fee base is frozen at arrears at second missed deadline, is simple, starts after the missed payout date, stops on payment, and never exceeds 30 days.
8. The 90-day conversion includes each covered installment and applicable charge once; the 4% monthly interest is simple and never compounds.
9. Pre-payout default refunds positive actual-member-payment credit after charges, excluding pool-funded discounts and advances; post-payout default is recorded as debt and has no pre-payout refund.
10. Protected payout, reward, refund, and debt-recovery liabilities cannot be withdrawn as protocol surplus.

## 11. Decisions to finalize before implementation

These are implementation parameters, not reasons to delay setup:

- calendar rules are resolved in section 2.4; contribution-payment equality and deadline processing order remain unresolved;
- exact day-90 anchor and partial-month method for 4% simple monthly interest;
- interest accrual rounding (installment, fee, reward, and distributed-charge allocation now use earliest-period atomic remainders as confirmed in section 2.6);
- whether the 3% arrears penalty is assessed once per missed deadline or can recur each deadline while arrears remain (current interpretation: each applicable late deadline, on then-total unpaid installment principal, without fee-on-fee compounding);
- exact cure/suspension transition ordering when payment arrives on the deadline;
- contingency reserve withdrawal floor and protocol-surplus distribution rules;
- attestation signature format, issuer key rotation/revocation, expiry duration, and whether payout limits are stored directly by duration or derived from contribution capacity;
- permissionless vs keeper/operator deadline and payout calls, and any keeper incentive;
- exact relayer/fee-forwarder configuration, transaction-fee cap, and how users authorize USDC network fees.

Record decisions in versioned protocol parameters and user-facing terms before deployment. Changes to circle economics should only apply to circles created after the change.

## 12. Official references

- [OpenZeppelin Stellar Contracts](https://docs.openzeppelin.com/stellar-contracts)
- [OpenZeppelin Stellar Fee Abstraction](https://docs.openzeppelin.com/stellar-contracts/fee-abstraction)
- [OpenZeppelin Stellar Access Control](https://docs.openzeppelin.com/stellar-contracts/access/access-control)
- [OpenZeppelin Stellar Pausable](https://docs.openzeppelin.com/stellar-contracts/utils/pausable)
- [Stellar CLI installation](https://developers.stellar.org/docs/tools/cli/install-cli)
- [Stellar contract lifecycle](https://developers.stellar.org/docs/learn/fundamentals/contract-development/contract-lifecycle)
- [Stellar contract deployment guide](https://developers.stellar.org/docs/tools/cli/cookbook/upload-deploy)
- [Circle USDC on Stellar](https://www.circle.com/multi-chain-usdc/stellar)

Check these official references again when setting up the repository because CLI commands, library versions, network parameters, and asset contract addresses can change.
